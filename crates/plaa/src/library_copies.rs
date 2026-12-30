//! plaa's own copies of the videos chosen from the photo library.

#![allow(unsafe_code)]

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use block2::RcBlock;
use iced::futures::channel::oneshot;
use objc2_foundation::NSURL;
use objc2_photos_ui::PHPickerResult;
use objc2_uniform_type_identifiers::UTTypeMovie;
use plaa_store::paths::canonical;

pub type Copy = oneshot::Receiver<PathBuf>;

/// The system deletes its file once the block returns, so plaa takes it first.
pub fn copy(result: &PHPickerResult) -> Copy {
    let (done, copied) = oneshot::channel();
    let done = Mutex::new(Some(done));
    let block = RcBlock::new(move |url: *mut NSURL, _error| {
        // SAFETY: the system gives a URL that lives through the call, or null.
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

pub async fn arrive(copies: Vec<Copy>) -> Result<Vec<PathBuf>, String> {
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

fn folder() -> PathBuf {
    std::env::temp_dir().join("run.plaa.library")
}

pub fn forget() {
    let _ = std::fs::remove_dir_all(folder());
}

/// Whether `path` is where the copies are, which plaa empties when it starts.
pub fn holds(path: &Path) -> bool {
    // macOS names its temporary folder through a link.
    canonical(path).starts_with(canonical(&folder()))
}

fn keep(from: &Path) -> Option<PathBuf> {
    // Two videos may share a name and arrive at once.
    static NAMING: Mutex<()> = Mutex::new(());
    let _naming = NAMING.lock().ok()?;
    std::fs::create_dir_all(folder()).ok()?;
    let to = unused(&folder(), &from.file_name()?.to_string_lossy());
    std::fs::rename(from, &to)
        .or_else(|_| std::fs::copy(from, &to).map(|_| ()))
        .ok()?;
    Some(to)
}

pub fn unused(folder: &Path, name: &str) -> PathBuf {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_keep_their_names_apart() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(unused(folder.path(), "a.mov"), folder.path().join("a.mov"));
        std::fs::write(folder.path().join("a.mov"), "").unwrap();
        assert_eq!(
            unused(folder.path(), "a.mov"),
            folder.path().join("a 2.mov")
        );
    }

    #[test]
    fn knows_its_own_folder() {
        std::fs::create_dir_all(folder()).unwrap();
        assert!(holds(&folder()));
        assert!(holds(&canonical(&folder())));
        assert!(!holds(Path::new("/Users/ada/Movies")));
    }
}
