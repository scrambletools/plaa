#[cfg(target_os = "android")]
pub use crate::android::{Hold, hold};
#[cfg(target_os = "ios")]
pub use crate::awake_ios::*;
#[cfg(not(mobile))]
pub use desktop::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Awake {
    Screen,
    Computer,
}

#[cfg(not(mobile))]
mod desktop {
    use super::Awake;

    pub use keepawake::KeepAwake as Hold;

    /// The computer's idle hold also stops idle daemons such as hypridle, without a screen saver service.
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
