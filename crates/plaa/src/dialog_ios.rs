//! iOS's file picker, over plaa's window, and links opened in Safari.
//!
//! A file or folder picked stays where it is, in iCloud Drive or another
//! app's space, and iOS lets plaa read it until plaa quits. What plaa
//! saves goes to its own folder in Files, which needs no asking.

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
    /// Takes what is picked, or that nothing was.
    // SAFETY: NSObject asks nothing of its subclasses, and this one has no
    // Drop.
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
    /// The last picker's delegate, which the picker itself does not keep.
    static PICKED: RefCell<Option<Retained<Picked>>> = const { RefCell::new(None) };
}

/// The path of a file picked, or sent from another app, which iOS lets
/// plaa use until it quits.
pub fn open(url: &NSURL) -> Option<PathBuf> {
    // SAFETY: a URL iOS itself gave. It is false for a file plaa needs no
    // leave for, such as one in its own folder.
    unsafe { url.startAccessingSecurityScopedResource() };
    url.path().map(|path| PathBuf::from(path.to_string()))
}

/// What is in front in plaa's window, to show the picker over.
fn front(main: MainThreadMarker) -> Option<Retained<UIViewController>> {
    let app = UIApplication::sharedApplication(main);
    // plaa has one scene, and these are the windows in it.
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

/// Shows the picker for one kind of thing, and waits for the answer.
async fn pick(folder: bool, several: bool) -> Result<Vec<PathBuf>, String> {
    let (answer, answered) = oneshot::channel();
    DispatchQueue::main().exec_async(move || {
        let Some(main) = MainThreadMarker::new() else {
            return;
        };
        let Some(front) = front(main) else {
            return;
        };
        // Every file, as iOS knows no type for some that FFmpeg reads,
        // such as Matroska.
        // SAFETY: the system's own constants.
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

/// Asks the user for files to play. Cancelling yields an empty list.
pub async fn open_files() -> Result<Vec<PathBuf>, String> {
    pick(false, true).await
}

/// Where to save a file called `name`: in `folder`, else in plaa's own
/// folder in Files, beside any file of that name already there.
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

/// `name` in `folder`, numbered where it is taken.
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

/// Asks for a folder. Cancelling yields `None`.
pub async fn choose_folder(
    _title: String,
    _current: Option<PathBuf>,
) -> Result<Option<PathBuf>, String> {
    Ok(pick(true, false).await?.into_iter().next())
}

/// Opens `uri`, such as a link in the assistant's answer, in Safari or the
/// app iOS has for it.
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
