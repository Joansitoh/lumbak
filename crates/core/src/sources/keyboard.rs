//! The input language indicator Windows 11 keeps in its taskbar ("ESP", "ENG"): the keyboard
//! layout of the window in front, and the click that moves to the next one. Windows tells the shell
//! when it changes (HSHELL_LANGUAGE, taskband.rs); nothing polls.
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::Globalization::{GetLocaleInfoW, LOCALE_SISO639LANGNAME2, LOCALE_SLOCALIZEDDISPLAYNAME};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, GetKeyboardLayoutList};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId, PostMessageW, WM_INPUTLANGCHANGEREQUEST};

/// The layout in front.
#[derive(Clone, PartialEq, Debug)]
pub struct Layout {
    /// What the indicator reads: "ESP", "ENG", "FRA".
    pub code: String,
    /// Its language as Windows names it in the user's own: "Español (España)".
    pub name: String,
}

/// The layout of the window in front; None with a single one installed (Windows then shows no
/// indicator either).
pub fn now() -> Option<Layout> {
    if unsafe { GetKeyboardLayoutList(None) } < 2 {
        return None;
    }
    let fg = unsafe { GetForegroundWindow() };
    let thread = if fg.is_invalid() { 0 } else { unsafe { GetWindowThreadProcessId(fg, None) } };
    // The low word of an HKL is its language (LANGID, which is also its LCID with the default sort).
    let lang = (unsafe { GetKeyboardLayout(thread) }.0 as usize & 0xffff) as u32;
    Some(Layout { code: abbreviation(&locale(lang, LOCALE_SISO639LANGNAME2)), name: locale(lang, LOCALE_SLOCALIZEDDISPLAYNAME) })
}

/// Alt+Shift's move to the next layout, for the window in front (each window keeps its own).
pub fn next() {
    let fg = unsafe { GetForegroundWindow() };
    if !fg.is_invalid() {
        // INPUTLANGCHANGE_FORWARD (2) to HKL_NEXT (1).
        unsafe { _ = PostMessageW(Some(fg), WM_INPUTLANGCHANGEREQUEST, WPARAM(2), LPARAM(1)) };
    }
}

fn locale(lang: u32, what: u32) -> String {
    let mut buf = [0u16; 96];
    let n = unsafe { GetLocaleInfoW(lang, what, Some(&mut buf)) };
    String::from_utf16_lossy(&buf[..(n.max(1) as usize - 1).min(buf.len())])
}

/// Windows' three letters: the language's ISO 639-2 code in capitals, but for Spanish, which it
/// writes "ESP" ("spa" is the code).
fn abbreviation(iso: &str) -> String {
    match iso.to_ascii_uppercase().as_str() {
        "SPA" => "ESP".into(),
        other => other.into(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn three_letters() {
        assert_eq!((super::abbreviation("spa"), super::abbreviation("eng"), super::abbreviation("fra")), ("ESP".into(), "ENG".into(), "FRA".into()));
    }
}
