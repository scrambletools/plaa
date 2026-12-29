#![allow(unsafe_code)]

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use dispatch2::DispatchQueue;
use iced::futures::channel::oneshot;
use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_foundation::{NSArray, NSDictionary, NSString, NSURL};
use objc2_ui_kit::{
    UIApplication, UIDocumentPickerDelegate, UIDocumentPickerViewController, UIViewController,
};
use objc2_uniform_type_identifiers::{UTType, UTTypeFolder, UTTypeItem};

type Answer = oneshot::Sender<Vec<PathBuf>>;

struct Ivars {
    answer: RefCell<Option<Answer>>,
}

define_class!(
    // SAFETY: NSObject asks nothing of its subclasses, and this has no Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PlaaPicked"]
    #[ivars = Ivars]
    struct Picked;

    // SAFETY: the protocol asks nothing more.
    unsafe impl NSObjectProtocol for Picked {}

    // SAFETY: the methods have the signatures the protocol gives them.
    unsafe impl UIDocumentPickerDelegate for Picked {
        #[unsafe(method(documentPicker:didPickDocumentsAtURLs:))]
        fn picked(&self, _picker: &UIDocumentPickerViewController, urls: &NSArray<NSURL>) {
            self.answer(urls.iter().filter_map(|url| open(&url)).collect());
        }

        #[unsafe(method(documentPickerWasCancelled:))]
        fn cancelled(&self, _picker: &UIDocumentPickerViewController) {
            self.answer(Vec::new());
        }
    }
);

impl Picked {
    fn new(answer: Answer, main: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(main).set_ivars(Ivars {
            answer: RefCell::new(Some(answer)),
        });
        // SAFETY: NSObject's own init.
        unsafe { msg_send![super(this), init] }
    }

    fn answer(&self, paths: Vec<PathBuf>) {
        if let Some(answer) = self.ivars().answer.borrow_mut().take() {
            let _ = answer.send(paths);
        }
    }
}

thread_local! {
    /// The picker itself does not keep its delegate.
    static PICKED: RefCell<Option<Retained<Picked>>> = const { RefCell::new(None) };
}

/// iOS lets plaa use the file until it quits.
pub fn open(url: &NSURL) -> Option<PathBuf> {
    // SAFETY: a URL iOS gave; false only means no leave was needed.
    unsafe { url.startAccessingSecurityScopedResource() };
    url.path().map(|path| PathBuf::from(path.to_string()))
}

fn front(main: MainThreadMarker) -> Option<Retained<UIViewController>> {
    let app = UIApplication::sharedApplication(main);
    #[allow(deprecated)]
    let windows = app.windows();
    let mut front = windows
        .iter()
        .find_map(|window| window.rootViewController())?;
    while let Some(over) = front.presentedViewController() {
        front = over;
    }
    Some(front)
}

async fn pick(folder: bool, several: bool) -> Result<Vec<PathBuf>, String> {
    let (answer, answered) = oneshot::channel();
    DispatchQueue::main().exec_async(move || {
        let Some(main) = MainThreadMarker::new() else {
            return;
        };
        let Some(front) = front(main) else {
            return;
        };
        // SAFETY: the system's own constants, for any file, as iOS has no type for some, such as Matroska.
        let kind: &UTType = unsafe { if folder { UTTypeFolder } else { UTTypeItem } };
        let picker = UIDocumentPickerViewController::initForOpeningContentTypes(
            UIDocumentPickerViewController::alloc(main),
            &NSArray::from_slice(&[kind]),
        );
        picker.setAllowsMultipleSelection(several);
        let picked = Picked::new(answer, main);
        picker.setDelegate(Some(ProtocolObject::from_ref(&*picked)));
        PICKED.with_borrow_mut(|kept| *kept = Some(picked));
        front.presentViewController_animated_completion(&picker, true, None);
    });
    answered
        .await
        .map_err(|_| "the file picker did not open".to_owned())
}

pub async fn open_files() -> Result<Vec<PathBuf>, String> {
    pick(false, true).await
}

pub async fn save_file(
    _title: String,
    name: String,
    folder: Option<PathBuf>,
) -> Result<Option<PathBuf>, String> {
    let folder = folder
        .filter(|folder| folder.is_dir())
        .unwrap_or_else(plaa_store::paths::default_video_recordings);
    Ok(Some(unused(&folder, &name)))
}

fn unused(folder: &Path, name: &str) -> PathBuf {
    let name = Path::new(name);
    let stem = name.file_stem().unwrap_or_default().to_string_lossy();
    let extension = name
        .extension()
        .map(|extension| format!(".{}", extension.to_string_lossy()))
        .unwrap_or_default();
    let mut path = folder.join(name);
    let mut number = 2;
    while path.exists() {
        path = folder.join(format!("{stem} {number}{extension}"));
        number += 1;
    }
    path
}

pub async fn choose_folder(
    _title: String,
    _current: Option<PathBuf>,
) -> Result<Option<PathBuf>, String> {
    Ok(pick(true, false).await?.into_iter().next())
}

pub async fn open_link(uri: String) -> Result<(), String> {
    DispatchQueue::main().exec_async(move || {
        let Some(main) = MainThreadMarker::new() else {
            return;
        };
        if let Some(url) = NSURL::URLWithString(&NSString::from_str(&uri)) {
            // SAFETY: no options, so none of the wrong type.
            unsafe {
                UIApplication::sharedApplication(main).openURL_options_completionHandler(
                    &url,
                    &NSDictionary::new(),
                    None,
                );
            }
        }
    });
    Ok(())
}
