//! Small helpers shared by the Windows code.

use std::ptr::null_mut;
use windows_sys::Win32::Foundation::SYSTEMTIME;
use windows_sys::Win32::Foundation::{HINSTANCE, HWND};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const TITLE: &str = concat!("KittenScreenSaver ", env!("CARGO_PKG_VERSION"));

/// Converts to the NUL terminated UTF-16 that Windows expects.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub fn instance() -> HINSTANCE {
    // SAFETY: A null name asks for this program, and is always valid.
    unsafe { GetModuleHandleW(std::ptr::null()) }
}

pub fn error_box(message: &str) {
    error_box_over(null_mut(), message);
}

/// An error box that holds up the window it is about, if there is one.
pub fn error_box_over(owner: HWND, message: &str) {
    let (message, title) = (wide(message), wide(TITLE));
    // SAFETY: The strings are NUL terminated and outlive the call.
    unsafe {
        MessageBoxW(
            owner,
            message.as_ptr(),
            title.as_ptr(),
            // In front of anything, a full screen saver included.
            MB_OK | MB_ICONERROR | MB_TOPMOST | MB_SETFOREGROUND,
        );
    }
}

/// The month and the time of day where the computer is, or `hour` in place of the time.
pub fn local_clock(hour: Option<f32>) -> crate::porch::Clock {
    let mut now = SYSTEMTIME::default();
    // SAFETY: `now` is a local for the call to fill.
    unsafe { GetLocalTime(&mut now) };
    crate::porch::Clock {
        month: now.wMonth,
        hour: hour.unwrap_or(f32::from(now.wHour) + f32::from(now.wMinute) / 60.0),
    }
}
