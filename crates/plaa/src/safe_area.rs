//! The room the system keeps at a window's edges on phones and tablets,
//! such as for the status bar, a camera in the screen or the keyboard:
//! pictures go under it, and controls keep out of it.

/// The room at each edge now, in iced's logical pixels: none on computers.
#[cfg(not(mobile))]
pub fn safe_area() -> iced::Padding {
    iced::Padding::ZERO
}

#[cfg(target_os = "android")]
pub use crate::android::{Screen, dress_screen, safe_area};

#[cfg(target_os = "ios")]
pub use crate::safe_area_ios::{Screen, dress_screen, safe_area};
