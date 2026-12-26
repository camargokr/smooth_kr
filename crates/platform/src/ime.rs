//! The language of the keyboard in the window in front, and Korean typing mode.

use crate::util::{hwnd, id};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Input::Ime::ImmGetDefaultIMEWnd;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, GetKeyboardLayoutList};
use windows::Win32::UI::WindowsAndMessaging::*;

const GET_CONVERSION: usize = 0x001;
const SET_CONVERSION: usize = 0x002;
/// Set in the conversion mode while Hangul is typed.
const NATIVE: usize = 0x1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keyboard {
    pub window: isize,
    /// Three letters, like the Windows taskbar shows.
    pub code: &'static str,
    /// `Some(true)` for 한, `Some(false)` for A, `None` for other languages.
    pub hangul: Option<bool>,
    /// There is another layout to switch to.
    pub several: bool,
}

fn ask_ime(window: HWND, command: usize, value: isize) -> Option<usize> {
    unsafe {
        let ime = ImmGetDefaultIMEWnd(window);
        if ime.0.is_null() {
            return None;
        }
        let mut answer = 0usize;
        // A hung program must not take the bar with it.
        let sent = SendMessageTimeoutW(ime, WM_IME_CONTROL, WPARAM(command), LPARAM(value), SMTO_ABORTIFHUNG, 50, Some(&mut answer));
        (sent.0 != 0).then_some(answer)
    }
}

/// `None` when it cannot be told, or one of our own windows is in front.
pub fn read() -> Option<Keyboard> {
    unsafe {
        let window = GetForegroundWindow();
        let mut process = 0;
        let thread = GetWindowThreadProcessId(window, Some(&mut process));
        if thread == 0 || process == std::process::id() {
            return None;
        }
        let layout = GetKeyboardLayout(thread).0 as usize;
        if layout == 0 {
            return None;
        }
        let code = match layout & 0x3ff {
            0x04 => "CHN",
            0x07 => "DEU",
            0x09 => "ENG",
            0x0a => "ESP",
            0x0c => "FRA",
            0x11 => "JPN",
            0x12 => "KOR",
            0x16 => "POR",
            0x19 => "RUS",
            _ => "INT",
        };
        let hangul = if code == "KOR" { ask_ime(window, GET_CONVERSION, 0).map(|m| m & NATIVE != 0) } else { None };
        Some(Keyboard { window: id(window), code, hangul, several: GetKeyboardLayoutList(None) > 1 })
    }
}

/// Switch between 한 and A.
pub fn toggle_hangul(window: isize) {
    let w = hwnd(window);
    if let Some(mode) = ask_ime(w, GET_CONVERSION, 0) {
        ask_ime(w, SET_CONVERSION, (mode ^ NATIVE) as isize);
    }
}

/// Ask the window to take the next keyboard layout.
pub fn next_layout(window: isize) {
    // 2 is INPUTLANGCHANGE_FORWARD and 1 is HKL_NEXT.
    unsafe {
        let _ = PostMessageW(Some(hwnd(window)), WM_INPUTLANGCHANGEREQUEST, WPARAM(2), LPARAM(1));
    }
}
