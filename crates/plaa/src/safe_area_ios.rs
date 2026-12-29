#![allow(unsafe_code)]

use std::cell::Cell;

use objc2::rc::Retained;
use objc2::{MainThreadMarker, msg_send};
use objc2_ui_kit::{
    UIApplication, UIDevice, UIInterfaceOrientationMask, UIStatusBarStyle, UIUserInterfaceIdiom,
    UIWindow,
};

fn window(main: MainThreadMarker) -> Option<Retained<UIWindow>> {
    #[allow(deprecated)]
    let windows = UIApplication::sharedApplication(main).windows();
    windows
        .iter()
        .find(|window| window.class().name().to_bytes() == b"WinitUIWindow")
}

pub fn safe_area() -> iced::Padding {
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
    static NOW: Cell<Option<Screen>> = const { Cell::new(None) };
}

pub fn dress_screen(screen: Screen) {
    if NOW.get() == Some(screen) {
        return;
    }
    let Some(controller) = MainThreadMarker::new()
        .and_then(window)
        .and_then(|window| window.rootViewController())
    else {
        return;
    };
    NOW.set(Some(screen));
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
        let _: () = msg_send![&*controller, setPrefersStatusBarHidden: screen.full];
        let _: () = msg_send![&*controller, setPrefersHomeIndicatorAutoHidden: screen.full];
        let _: () = msg_send![&*controller, setPreferredStatusBarStyle: style];
        let _: () = msg_send![&*controller, setSupportedInterfaceOrientations: ways];
    }
    controller.setNeedsStatusBarAppearanceUpdate();
    controller.setNeedsUpdateOfHomeIndicatorAutoHidden();
    controller.setNeedsUpdateOfSupportedInterfaceOrientations();
}
