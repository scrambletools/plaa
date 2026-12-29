//! The room iOS keeps at the edges of the screen: for the status bar, the
//! camera, the home bar and the rounded corners.

#![allow(unsafe_code)]

use std::cell::Cell;

use objc2::rc::Retained;
use objc2::{MainThreadMarker, msg_send};
use objc2_ui_kit::{
    UIApplication, UIDevice, UIInterfaceOrientationMask, UIStatusBarStyle, UIUserInterfaceIdiom,
    UIWindow,
};

/// plaa's window. It has one scene, and these are the windows in it.
fn window(main: MainThreadMarker) -> Option<Retained<UIWindow>> {
    #[allow(deprecated)]
    let windows = UIApplication::sharedApplication(main).windows();
    windows
        .iter()
        .find(|window| window.class().name().to_bytes() == b"WinitUIWindow")
}

/// The room at each edge of plaa's window now. It changes as the device
/// turns, which resizes the window, so the interface is made anew with it.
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

/// An iPhone's room, for the way it is held. UIKit goes on giving plaa's
/// window the room of the way the iPhone was held when the window was made,
/// so where that is for the other way, it is turned: the camera's end is to
/// one side of the screen or the other, and both keep the same room.
fn as_held(room: iced::Padding, sideways: bool) -> iced::Padding {
    /// The home bar's, upright and sideways.
    const HOME: (f32, f32) = (34.0, 21.0);
    let beside = room.left > 0.0 && room.right > 0.0;
    if sideways && !beside {
        // An iPhone with a home button keeps no room at all on its side.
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

/// How the screen goes with what shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    /// Without the status bar, and with the home bar gone until a touch.
    pub full: bool,
    /// On its side, whichever way it is held.
    pub sideways: bool,
    /// What shows under the status bar is dark, so it is light.
    pub dark: bool,
}

thread_local! {
    static NOW: Cell<Option<Screen>> = const { Cell::new(None) };
}

/// Has the screen be so, where it is not already.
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
    // SAFETY: the setters of winit's own view controller, in scramble-ui's
    // copy, with the types it gives them.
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
