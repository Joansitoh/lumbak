//! The clipboard's text, for what is typed in lumbak, and for what it gives to be pasted elsewhere.
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, HWND_MESSAGE};
use windows::core::{Result, w};

/// The first `most` units of the text in it, if there is any. The program that copied it may be asked for it now, and
/// take its time: on a worker thread.
pub fn text(most: usize) -> Option<String> {
    unsafe {
        OpenClipboard(None).ok()?;
        let read = || {
            let held = HGLOBAL(GetClipboardData(CF_UNICODETEXT.0.into()).ok()?.0);
            let at = GlobalLock(held).cast::<u16>();
            if at.is_null() {
                return None;
            }
            // (It should end in a 0, but whoever put it there may not have.)
            let units = std::slice::from_raw_parts(at, (GlobalSize(held) / 2).min(most));
            let text = String::from_utf16_lossy(units.split(|unit| *unit == 0).next().unwrap_or_default());
            _ = GlobalUnlock(held);
            Some(text)
        };
        let text = read();
        _ = CloseClipboard();
        text
    }
}

/// That text takes the place of whatever is in it. Another program may have it open for a moment: on a worker thread.
pub fn copy(text: &str) -> Result<()> {
    unsafe {
        // (What is put there needs an owner, and that is a window. One that never shows, gone at once.)
        let owner = CreateWindowExW(Default::default(), w!("STATIC"), None, Default::default(), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None)?;
        let mut open = OpenClipboard(Some(owner));
        for _ in 0..10 {
            if open.is_ok() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(30));
            open = OpenClipboard(Some(owner));
        }
        let put = open.and_then(|()| {
            let put = EmptyClipboard().and_then(|()| give(text));
            _ = CloseClipboard();
            put
        });
        _ = DestroyWindow(owner);
        put
    }
}

/// Into the clipboard, which is open and empty.
fn give(text: &str) -> Result<()> {
    let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        let held = GlobalAlloc(GMEM_MOVEABLE, size_of_val(&units[..]))?;
        let at = GlobalLock(held).cast::<u16>();
        if !at.is_null() {
            at.copy_from_nonoverlapping(units.as_ptr(), units.len());
            _ = GlobalUnlock(held);
            if SetClipboardData(CF_UNICODETEXT.0.into(), Some(HANDLE(held.0))).is_ok() {
                return Ok(()); // (it is Windows' from now on)
            }
        }
        let error = windows::core::Error::from_thread();
        _ = GlobalFree(Some(held));
        Err(error)
    }
}
