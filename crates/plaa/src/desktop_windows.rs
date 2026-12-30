//! Whether Windows gives plaa a desktop to open its window on.

#![allow(unsafe_code)]

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::StationsAndDesktops::{
    GetProcessWindowStation, GetUserObjectInformationW, UOI_FLAGS, USEROBJECTFLAGS,
};
use windows::Win32::UI::WindowsAndMessaging::WSF_VISIBLE;

/// False for services and tasks in the background, where graphics cards can't draw to a window.
pub fn is_visible() -> bool {
    let mut flags = USEROBJECTFLAGS::default();
    // SAFETY: the station needs no closing, and `flags` is as long as the call is told.
    let known = unsafe {
        GetProcessWindowStation().and_then(|station| {
            GetUserObjectInformationW(
                HANDLE(station.0),
                UOI_FLAGS,
                Some((&raw mut flags).cast()),
                size_of::<USEROBJECTFLAGS>() as u32,
                None,
            )
        })
    };
    known.is_err() || flags.dwFlags & WSF_VISIBLE as u32 != 0
}
