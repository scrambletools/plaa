//! On a Mac, plaa started in the background as the person logged in
//! while it took calls, before foon did, from a launch agent of the
//! person's own in `~/Library/LaunchAgents`. plaa now takes that agent
//! away, and goes at once when it is started by it.

use std::path::{Path, PathBuf};

/// The option the agent started plaa with.
pub const BACKGROUND: &str = "--background";

/// The agent's label, after the app's identifier, so that plaa and
/// plaa-dev each had their own.
fn label(bundle: Option<&str>) -> String {
    format!("{}.calls", bundle.unwrap_or("run.plaa"))
}

/// The identifier of the app plaa runs as, where it runs from a bundle.
fn bundle() -> Option<String> {
    use objc2_foundation::NSBundle;
    NSBundle::mainBundle()
        .bundleIdentifier()
        .map(|id| id.to_string())
}

/// Where the agent was.
fn path(bundle: Option<&str>) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        Path::new(&home)
            .join("Library/LaunchAgents")
            .join(format!("{}.plist", label(bundle))),
    )
}

/// Takes the agent away, where there is one, so plaa no longer starts at
/// login.
pub fn remove() {
    let Some(path) = path(bundle().as_deref()) else {
        return;
    };
    if path.exists()
        && let Err(error) = std::fs::remove_file(&path)
    {
        eprintln!("plaa: could not stop starting at login: {error}");
    }
}
