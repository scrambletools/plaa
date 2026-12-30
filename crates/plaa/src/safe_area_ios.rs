#![allow(unsafe_code)]

use std::cell::Cell;
use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::{MainThreadMarker, msg_send};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSValue};
use objc2_ui_kit::{
    NSValueUIGeometryExtensions, UIApplication, UIApplicationWillResignActiveNotification,
    UIDevice, UIInterfaceOrientationMask, UIKeyboardFrameEndUserInfoKey,
    UIKeyboardWillChangeFrameNotification, UIKeyboardWillHideNotification, UIStatusBarStyle,
    UIUserInterfaceIdiom, UIWindow,
};

fn window(main: MainThreadMarker) -> Option<Retained<UIWindow>> {
    #[allow(deprecated)]
    let windows = UIApplication::sharedApplication(main).windows();
    windows
        .iter()
        .find(|window| window.class().name().to_bytes() == b"WinitUIWindow")
}

thread_local! {
    /// How much of the window's bottom the keyboard covers.
    static KEYBOARD: Cell<f32> = const { Cell::new(0.0) };
}

pub fn watch_keyboard() {
    let center = NSNotificationCenter::defaultCenter();
    let changed = RcBlock::new(|notification: NonNull<NSNotification>| {
        // SAFETY: UIKit's notification lives through the call.
        cover(covered(unsafe { notification.as_ref() }).unwrap_or(0.0));
    });
    let hidden = RcBlock::new(|_| cover(0.0));
    // SAFETY: UIKit posts both on the main thread, where the blocks use what they do.
    unsafe {
        let on = |name, block: &RcBlock<dyn Fn(NonNull<NSNotification>)>| {
            // The center keeps it for as long as plaa runs.
            let _ =
                center.addObserverForName_object_queue_usingBlock(Some(name), None, None, block);
        };
        on(UIKeyboardWillChangeFrameNotification, &changed);
        on(UIKeyboardWillHideNotification, &hidden);
    }
}

pub fn watch_leaving() {
    let leaving = RcBlock::new(|_: NonNull<NSNotification>| crate::post(crate::External::Leaving));
    // SAFETY: UIKit posts it on the main thread, and the center keeps the block.
    let _ = unsafe {
        NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(UIApplicationWillResignActiveNotification),
            None,
            None,
            &leaving,
        )
    };
}

fn covered(notification: &NSNotification) -> Option<f32> {
    let window = window(MainThreadMarker::new()?)?;
    let info = notification.userInfo()?;
    // SAFETY: the system's own key.
    let frame = info.objectForKey(unsafe { UIKeyboardFrameEndUserInfoKey })?;
    let frame = frame.downcast::<NSValue>().ok()?;
    // SAFETY: UIKit gives a rectangle under this key.
    let frame = window.convertRect_fromWindow(unsafe { frame.CGRectValue() }, None);
    let bounds = window.bounds();
    // An iPad's small floating keyboard covers no whole edge.
    let whole = frame.size.width >= bounds.size.width * 0.9;
    let over = bounds.origin.y + bounds.size.height - frame.origin.y;
    whole.then_some(over.clamp(0.0, bounds.size.height) as f32)
}

fn cover(height: f32) {
    if KEYBOARD.replace(height) == height {
        return;
    }
    // Laid out again, winit's window sends its size, and plaa draws anew.
    if let Some(view) = MainThreadMarker::new()
        .and_then(window)
        .and_then(|window| window.rootViewController())
        .and_then(|controller| controller.view())
    {
        view.setNeedsLayout();
    }
}

pub fn safe_area() -> iced::Padding {
    let mut room = screen_room();
    room.bottom = room.bottom.max(KEYBOARD.get());
    room
}

fn screen_room() -> iced::Padding {
    let Some(main) = MainThreadMarker::new() else {
        return iced::Padding::ZERO;
    };
    let Some(window) = window(main) else {
        return iced::Padding::ZERO;
    };
    let room = window.safeAreaInsets();
    let room = iced::Padding {
        top: room.top as f32,
        right: room.right as f32,
        bottom: room.bottom as f32,
        left: room.left as f32,
    };
    let size = window.bounds().size;
    if UIDevice::currentDevice(main).userInterfaceIdiom() == UIUserInterfaceIdiom::Phone {
        as_held(room, size.width > size.height)
    } else {
        room
    }
}

/// UIKit keeps giving the room for the way the iPhone was first held, so it is turned here.
fn as_held(room: iced::Padding, sideways: bool) -> iced::Padding {
    const HOME: (f32, f32) = (34.0, 21.0);
    let beside = room.left > 0.0 && room.right > 0.0;
    if sideways && !beside {
        // An iPhone with a home button keeps no room on its side.
        let camera = if room.bottom > 0.0 { room.top } else { 0.0 };
        iced::Padding {
            top: 0.0,
            right: camera,
            bottom: if room.bottom > 0.0 { HOME.1 } else { 0.0 },
            left: camera,
        }
    } else if !sideways && beside {
        iced::Padding {
            top: room.left,
            right: 0.0,
            bottom: HOME.0,
            left: 0.0,
        }
    } else {
        room
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    pub full: bool,
    pub sideways: bool,
    pub dark: bool,
}

thread_local! {
    static NOW: Cell<Option<(Screen, bool)>> = const { Cell::new(None) };
}

pub fn dress_screen(screen: Screen) {
    let Some(main) = MainThreadMarker::new() else {
        return;
    };
    let Some(window) = window(main) else {
        return;
    };
    // An iPhone on its side leaves the status bar no room.
    let size = window.bounds().size;
    let bare = size.width > size.height
        && UIDevice::currentDevice(main).userInterfaceIdiom() == UIUserInterfaceIdiom::Phone;
    if NOW.get() == Some((screen, bare)) {
        return;
    }
    let Some(controller) = window.rootViewController() else {
        return;
    };
    NOW.set(Some((screen, bare)));
    let style = if screen.dark {
        UIStatusBarStyle::LightContent
    } else {
        UIStatusBarStyle::DarkContent
    };
    let ways = if screen.sideways {
        UIInterfaceOrientationMask::Landscape
    } else {
        UIInterfaceOrientationMask::All
    };
    // SAFETY: setters of scramble-ui's copy of winit, with the types it gives them.
    unsafe {
        let _: () = msg_send![&*controller, setPrefersStatusBarHidden: screen.full || bare];
        let _: () = msg_send![&*controller, setPrefersHomeIndicatorAutoHidden: screen.full];
        let _: () = msg_send![&*controller, setPreferredStatusBarStyle: style];
        let _: () = msg_send![&*controller, setSupportedInterfaceOrientations: ways];
    }
    controller.setNeedsStatusBarAppearanceUpdate();
    controller.setNeedsUpdateOfHomeIndicatorAutoHidden();
    controller.setNeedsUpdateOfSupportedInterfaceOrientations();
}
