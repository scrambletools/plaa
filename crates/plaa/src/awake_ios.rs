//! Keeps an iPhone's or iPad's screen on while video plays. Sound needs no
//! hold: iOS lets an app that plays go on with the screen off.

use dispatch2::DispatchQueue;
use objc2::MainThreadMarker;
use objc2_ui_kit::UIApplication;

use crate::awake::Awake;

/// The screen, kept on until dropped.
pub struct Hold;

pub fn hold(kind: Awake) -> Option<Hold> {
    (kind == Awake::Screen).then(|| {
        stay_on(true);
        Hold
    })
}

impl Drop for Hold {
    fn drop(&mut self) {
        stay_on(false);
    }
}

/// Set on the main queue, as UIKit asks, in the order asked for.
fn stay_on(on: bool) {
    DispatchQueue::main().exec_async(move || {
        if let Some(main) = MainThreadMarker::new() {
            UIApplication::sharedApplication(main).setIdleTimerDisabled(on);
        }
    });
}
