#![allow(unsafe_code)]

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use block2::RcBlock;
use dispatch2::DispatchQueue;
use iced::futures::channel::oneshot;
use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, extern_class, msg_send};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSArray, NSDictionary, NSString, NSURL};
use objc2_photos_ui::{
    PHPickerConfiguration, PHPickerConfigurationAssetRepresentationMode, PHPickerFilter,
    PHPickerResult, PHPickerViewControllerDelegate,
};
use objc2_ui_kit::{
    UIAlertAction, UIAlertActionStyle, UIAlertController, UIAlertControllerStyle, UIApplication,
    UIDocumentPickerDelegate, UIDocumentPickerViewController, UIPopoverArrowDirection, UIResponder,
    UIViewController,
};
use objc2_uniform_type_identifiers::{UTType, UTTypeFolder, UTTypeItem, UTTypeMovie};

use plaa_store::paths::canonical;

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

extern_class!(
    /// objc2-photos-ui has it for the Mac only.
    #[unsafe(super(UIViewController, UIResponder, NSObject))]
    #[name = "PHPickerViewController"]
    struct LibraryPicker;
);

type Copy = oneshot::Receiver<PathBuf>;

struct LibraryIvars {
    answer: RefCell<Option<oneshot::Sender<Vec<Copy>>>>,
}

define_class!(
    // SAFETY: NSObject asks nothing of its subclasses, and this has no Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PlaaPickedFromLibrary"]
    #[ivars = LibraryIvars]
    struct PickedFromLibrary;

    // SAFETY: the protocol asks nothing more.
    unsafe impl NSObjectProtocol for PickedFromLibrary {}

    // SAFETY: its one method is below, as the crate declares it for the Mac only.
    unsafe impl PHPickerViewControllerDelegate for PickedFromLibrary {}

    // SAFETY: the method has the signature the protocol gives it.
    impl PickedFromLibrary {
        #[unsafe(method(picker:didFinishPicking:))]
        fn picked(&self, picker: &LibraryPicker, results: &NSArray<PHPickerResult>) {
            picker.dismissViewControllerAnimated_completion(true, None);
            if let Some(answer) = self.ivars().answer.borrow_mut().take() {
                let _ = answer.send(results.iter().map(|result| copy(&result)).collect());
            }
        }
    }
);

impl PickedFromLibrary {
    fn new(answer: oneshot::Sender<Vec<Copy>>, main: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(main).set_ivars(LibraryIvars {
            answer: RefCell::new(Some(answer)),
        });
        // SAFETY: NSObject's own init.
        unsafe { msg_send![super(this), init] }
    }
}

thread_local! {
    static PICKED_FROM_LIBRARY: RefCell<Option<Retained<PickedFromLibrary>>> =
        const { RefCell::new(None) };
}

/// iOS deletes its file once the block returns, so plaa takes it first.
fn copy(result: &PHPickerResult) -> Copy {
    let (done, copied) = oneshot::channel();
    let done = Mutex::new(Some(done));
    let block = RcBlock::new(move |url: *mut NSURL, _error| {
        // SAFETY: iOS gives a URL that lives through the call, or null.
        let path = unsafe { url.as_ref() }.and_then(NSURL::path);
        let Some(path) = path.and_then(|path| keep(Path::new(&path.to_string()))) else {
            return;
        };
        if let Some(done) = done.lock().ok().and_then(|mut done| done.take()) {
            let _ = done.send(path);
        }
    });
    // SAFETY: the block holds only what may be sent, and the type is the system's own.
    unsafe {
        result
            .itemProvider()
            .loadFileRepresentationForTypeIdentifier_completionHandler(
                &UTTypeMovie.identifier(),
                &block,
            );
    }
    copied
}

fn copies() -> PathBuf {
    std::env::temp_dir().join("library")
}

pub fn forget_copies() {
    let _ = std::fs::remove_dir_all(copies());
}

fn keep(from: &Path) -> Option<PathBuf> {
    // Two videos may share a name and arrive at once.
    static NAMING: Mutex<()> = Mutex::new(());
    let _naming = NAMING.lock().ok()?;
    std::fs::create_dir_all(copies()).ok()?;
    let to = unused(&copies(), &from.file_name()?.to_string_lossy());
    std::fs::rename(from, &to)
        .or_else(|_| std::fs::copy(from, &to).map(|_| ()))
        .ok()?;
    Some(to)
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
    while let Some(over) = front
        .presentedViewController()
        .filter(|over| !over.isBeingDismissed())
    {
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

#[derive(Clone, Copy)]
enum From {
    Library,
    Files,
}

async fn choose() -> Option<From> {
    let (answer, answered) = oneshot::channel();
    DispatchQueue::main().exec_async(move || {
        let Some(main) = MainThreadMarker::new() else {
            return;
        };
        let Some(front) = front(main) else {
            return;
        };
        let sheet = UIAlertController::alertControllerWithTitle_message_preferredStyle(
            None,
            None,
            UIAlertControllerStyle::ActionSheet,
            main,
        );
        let answer = std::rc::Rc::new(RefCell::new(Some(answer)));
        let add = |title: String, style, from: Option<From>| {
            let answer = answer.clone();
            let chosen = RcBlock::new(move |_| {
                if let Some(answer) = answer.borrow_mut().take() {
                    let _ = answer.send(from);
                }
            });
            sheet.addAction(&UIAlertAction::actionWithTitle_style_handler(
                Some(&NSString::from_str(&title)),
                style,
                Some(&chosen),
                main,
            ));
        };
        let plain = UIAlertActionStyle::Default;
        add(crate::fl!("open-from-library"), plain, Some(From::Library));
        add(crate::fl!("open-from-files"), plain, Some(From::Files));
        add(
            crate::fl!("common-cancel"),
            UIAlertActionStyle::Cancel,
            None,
        );
        // An iPad shows the sheet as a popover, and quits an app that gives it no place.
        if let (Some(popover), Some(view)) = (sheet.popoverPresentationController(), front.view()) {
            let bounds = view.bounds();
            popover.setSourceView(Some(&view));
            popover.setSourceRect(CGRect::new(
                CGPoint::new(bounds.size.width / 2.0, bounds.size.height / 2.0),
                CGSize::new(1.0, 1.0),
            ));
            popover.setPermittedArrowDirections(UIPopoverArrowDirection::empty());
        }
        front.presentViewController_animated_completion(&sheet, true, None);
    });
    answered.await.ok().flatten()
}

async fn pick_from_library() -> Result<Vec<PathBuf>, String> {
    let (answer, answered) = oneshot::channel();
    DispatchQueue::main().exec_async(move || {
        let Some(main) = MainThreadMarker::new() else {
            return;
        };
        let Some(front) = front(main) else {
            return;
        };
        let picked = PickedFromLibrary::new(answer, main);
        // SAFETY: the picker's own setters and init, called on the main thread.
        let picker: Retained<LibraryPicker> = unsafe {
            let wanted = PHPickerConfiguration::new();
            wanted.setFilter(Some(&PHPickerFilter::videosFilter()));
            wanted.setSelectionLimit(0);
            wanted.setPreferredAssetRepresentationMode(
                PHPickerConfigurationAssetRepresentationMode::Current,
            );
            let picker: Retained<LibraryPicker> =
                msg_send![LibraryPicker::alloc(main), initWithConfiguration: &*wanted];
            let _: () = msg_send![&picker, setDelegate: &*picked];
            picker
        };
        PICKED_FROM_LIBRARY.with_borrow_mut(|kept| *kept = Some(picked));
        front.presentViewController_animated_completion(&picker, true, None);
    });
    let copies = answered.await.unwrap_or_default();
    let several = copies.len();
    let mut paths = Vec::with_capacity(several);
    for copy in copies {
        paths.extend(copy.await.ok());
    }
    if several > 0 && paths.is_empty() {
        return Err("the photo library did not give the video".to_owned());
    }
    Ok(paths)
}

pub async fn open_files() -> Result<Vec<PathBuf>, String> {
    match choose().await {
        Some(From::Library) => pick_from_library().await,
        Some(From::Files) => pick(false, true).await,
        None => Ok(Vec::new()),
    }
}

pub async fn save_file(
    _title: String,
    name: String,
    folder: Option<PathBuf>,
) -> Result<Option<PathBuf>, String> {
    let folder = folder
        .filter(|folder| folder.is_dir() && canonical(folder) != canonical(&copies()))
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
