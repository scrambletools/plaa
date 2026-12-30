//! Videos from the photo library, through the system's own picker.

#![allow(unsafe_code)]

use std::cell::RefCell;
use std::path::PathBuf;

use dispatch2::DispatchQueue;
use iced::futures::channel::oneshot;
use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSApplication, NSWindow};
use objc2_foundation::{NSArray, NSSize};
use objc2_photos_ui::{
    PHPickerConfiguration, PHPickerConfigurationAssetRepresentationMode, PHPickerFilter,
    PHPickerResult, PHPickerViewController, PHPickerViewControllerDelegate,
};

use crate::library_copies::{Copy, arrive, copy};

/// The picker comes up tiny unless its view is given a size.
const SIZE: NSSize = NSSize::new(820.0, 560.0);

struct Ivars {
    answer: RefCell<Option<oneshot::Sender<Vec<Copy>>>>,
}

define_class!(
    // SAFETY: NSObject asks nothing of its subclasses, and this has no Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PlaaPickedFromLibrary"]
    #[ivars = Ivars]
    struct Picked;

    // SAFETY: the protocol asks nothing more.
    unsafe impl NSObjectProtocol for Picked {}

    // SAFETY: the method has the signature the protocol gives it.
    unsafe impl PHPickerViewControllerDelegate for Picked {
        #[unsafe(method(picker:didFinishPicking:))]
        fn picked(&self, picker: &PHPickerViewController, results: &NSArray<PHPickerResult>) {
            if let Some(sheet) = picker.view().window()
                && let Some(window) = sheet.sheetParent()
            {
                window.endSheet(&sheet);
            }
            if let Some(answer) = self.ivars().answer.borrow_mut().take() {
                let _ = answer.send(results.iter().map(|result| copy(&result)).collect());
            }
        }
    }
);

impl Picked {
    fn new(answer: oneshot::Sender<Vec<Copy>>, main: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(main).set_ivars(Ivars {
            answer: RefCell::new(Some(answer)),
        });
        // SAFETY: NSObject's own init.
        unsafe { msg_send![super(this), init] }
    }
}

thread_local! {
    /// The picker itself does not keep its delegate.
    static PICKED: RefCell<Option<Retained<Picked>>> = const { RefCell::new(None) };
}

fn front(main: MainThreadMarker) -> Option<Retained<NSWindow>> {
    let app = NSApplication::sharedApplication(main);
    app.mainWindow().or_else(|| {
        app.windows()
            .iter()
            .find(|window| window.isVisible() && window.canBecomeMainWindow())
    })
}

/// Asks the user for videos of the photo library. Cancelling yields an empty list.
pub async fn open() -> Result<Vec<PathBuf>, String> {
    let (answer, answered) = oneshot::channel();
    DispatchQueue::main().exec_async(move || {
        let Some(main) = MainThreadMarker::new() else {
            return;
        };
        let Some(window) = front(main) else {
            return;
        };
        if window.attachedSheet().is_some() {
            let _ = answer.send(Vec::new());
            return;
        }
        let picked = Picked::new(answer, main);
        // SAFETY: the picker's own setters and init, called on the main thread.
        let picker = unsafe {
            let wanted = PHPickerConfiguration::new();
            wanted.setFilter(Some(&PHPickerFilter::videosFilter()));
            wanted.setSelectionLimit(0);
            wanted.setPreferredAssetRepresentationMode(
                PHPickerConfigurationAssetRepresentationMode::Current,
            );
            let picker = PHPickerViewController::initWithConfiguration(
                PHPickerViewController::alloc(main),
                &wanted,
            );
            picker.setDelegate(Some(ProtocolObject::from_ref(&*picked)));
            picker
        };
        picker.view().setFrameSize(SIZE);
        PICKED.with_borrow_mut(|kept| *kept = Some(picked));
        let sheet = NSWindow::windowWithContentViewController(&picker);
        window.beginSheet_completionHandler(&sheet, None);
    });
    let copies = answered
        .await
        .map_err(|_| "the photo library did not open".to_owned())?;
    arrive(copies).await
}
