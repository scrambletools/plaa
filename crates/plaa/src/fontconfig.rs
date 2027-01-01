//! Where FFmpeg's drawn text, and on Android styled subtitles, find the system's fonts.
#![allow(unsafe_code)]

use std::path::Path;

const FONTS: &str = if cfg!(target_os = "ios") {
    "/System/Library/Fonts"
} else {
    "/system/fonts"
};

const SANS: &str = if cfg!(target_os = "ios") {
    "Helvetica Neue"
} else {
    "Roboto"
};

/// Writes fontconfig's settings in `folder`, and points it there. Called as plaa starts,
/// before anything else reads the environment.
pub fn install(folder: &Path) {
    let settings = format!(
        r#"<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "fonts.dtd">
<fontconfig>
<dir>{FONTS}</dir>
<cachedir>{}</cachedir>
<alias binding="same"><family>Arial</family><prefer><family>{SANS}</family></prefer></alias>
<alias binding="same"><family>Helvetica</family><prefer><family>{SANS}</family></prefer></alias>
<alias><family>sans-serif</family><prefer><family>{SANS}</family></prefer></alias>
<match target="pattern"><edit name="family" mode="append_last"><string>{SANS}</string></edit></match>
</fontconfig>
"#,
        folder.join("fontconfig").display()
    );
    let file = folder.join("fonts.conf");
    match std::fs::create_dir_all(folder).and_then(|()| std::fs::write(&file, settings)) {
        // SAFETY: plaa has only this thread yet.
        Ok(()) => unsafe { std::env::set_var("FONTCONFIG_FILE", file) },
        Err(error) => eprintln!("plaa: {}: {error}", file.display()),
    }
}
