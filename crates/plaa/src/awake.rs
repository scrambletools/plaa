//! Keeps the screen on while video plays, and the computer awake while
//! sound does.

#[cfg(target_os = "ios")]
pub use crate::awake_ios::*;
#[cfg(not(mobile))]
pub use desktop::*;
#[cfg(target_os = "android")]
pub use mobile::*;

/// What playback keeps awake.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Awake {
    /// The screen, as video plays.
    Screen,
    /// The computer, not the screen, as sound plays.
    Computer,
}

#[cfg(not(mobile))]
mod desktop {
    use super::Awake;

    pub use keepawake::KeepAwake as Hold;

    /// Holds the screen on for video, or the computer for sound. Where the
    /// screen saver's service is missing, as on some tiling desktops, the
    /// computer's idle hold still keeps idle daemons such as hypridle off.
    pub fn hold(kind: Awake) -> Option<Hold> {
        let hold = |display: bool| {
            keepawake::Builder::default()
                .display(display)
                .idle(true)
                .reason(match kind {
                    Awake::Screen => "Playing video",
                    Awake::Computer => "Playing sound",
                })
                .app_name("plaa")
                .app_reverse_domain(crate::app::APP_ID)
                .create()
        };
        let held = match kind {
            Awake::Screen => hold(true).or_else(|_| hold(false)),
            Awake::Computer => hold(false),
        };
        match held {
            Ok(held) => Some(held),
            Err(error) => {
                eprintln!("plaa: keeping the screen on: {error}");
                None
            }
        }
    }
}

/// Android: not written yet, so nothing is held.
#[cfg(target_os = "android")]
mod mobile {
    use super::Awake;

    pub enum Hold {}

    pub fn hold(_kind: Awake) -> Option<Hold> {
        None
    }
}
