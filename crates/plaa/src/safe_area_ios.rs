//! The room iOS keeps at the edges of the screen: for the status bar, the
//! camera, the home bar and the rounded corners.

use objc2::MainThreadMarker;
use objc2_ui_kit::UIApplication;

/// The room at each edge of plaa's window now. It changes as the device
/// turns, which resizes the window, so the interface is made anew with it.
pub fn safe_area() -> iced::Padding {
    let Some(main) = MainThreadMarker::new() else {
        return iced::Padding::ZERO;
    };
    // plaa's window belongs to no scene, as winit makes it.
    #[allow(deprecated)]
    let windows = UIApplication::sharedApplication(main).windows();
    let Some(window) = windows.firstObject() else {
        return iced::Padding::ZERO;
    };
    let room = window.safeAreaInsets();
    iced::Padding {
        top: room.top as f32,
        right: room.right as f32,
        bottom: room.bottom as f32,
        left: room.left as f32,
    }
}
