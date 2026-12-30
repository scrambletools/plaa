//! The Microsoft Store's package, when plaa runs from it.

use std::path::PathBuf;
use std::sync::LazyLock;

use windows::ApplicationModel::Package;
use windows::Storage::ApplicationData;

static FAMILY_NAME: LazyLock<Option<String>> = LazyLock::new(|| {
    let name = Package::Current().ok()?.Id().ok()?.FamilyName().ok()?;
    Some(name.to_string())
});

pub fn family_name() -> Option<&'static str> {
    FAMILY_NAME.as_deref()
}

/// The package's real cache folder: Windows itself can't see files a package writes under `%LOCALAPPDATA%`.
pub fn cache_dir() -> Option<PathBuf> {
    family_name()?;
    let folder = ApplicationData::Current().ok()?.LocalCacheFolder().ok()?;
    Some(folder.Path().ok()?.to_string_lossy().into())
}
