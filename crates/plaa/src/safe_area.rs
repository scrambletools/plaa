#[cfg(not(mobile))]
pub fn safe_area() -> iced::Padding {
    iced::Padding::ZERO
}

#[cfg(target_os = "android")]
pub use crate::android::{Screen, dress_screen, safe_area};

#[cfg(target_os = "ios")]
pub use crate::safe_area_ios::{Screen, dress_screen, safe_area};
