use dispatch2::DispatchQueue;
use objc2::MainThreadMarker;
use objc2_ui_kit::UIApplication;

use crate::awake::Awake;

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

fn stay_on(on: bool) {
    DispatchQueue::main().exec_async(move || {
        if let Some(main) = MainThreadMarker::new() {
            UIApplication::sharedApplication(main).setIdleTimerDisabled(on);
        }
    });
}
