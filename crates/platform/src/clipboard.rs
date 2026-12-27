//! The clipboard's text, for what is typed in lumbak, and for what it gives to be pasted elsewhere.
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::{CF_HDROP, CF_UNICODETEXT, CLIPBOARD_FORMAT};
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
    put(CF_UNICODETEXT, &text.encode_utf16().chain([0]).collect::<Vec<u16>>())
}

/// That file or folder does, as copied in Explorer: it is pasted in a folder, or into a message. As [`copy`].
pub fn copy_file(path: &str) -> Result<()> {
    put(CF_HDROP, &dropped(path))
}

/// A `DROPFILES` with that path alone, by halves: where the names start (after its 20 bytes), nowhere dropped, and wide letters. The
/// names end with one that is empty.
fn dropped(path: &str) -> Vec<u16> {
    [20, 0, 0, 0, 0, 0, 0, 0, 1, 0].into_iter().chain(path.encode_utf16()).chain([0, 0]).collect()
}

/// Into the clipboard, in place of all there was.
fn put(what: CLIPBOARD_FORMAT, units: &[u16]) -> Result<()> {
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
            let put = EmptyClipboard().and_then(|()| give(what, units));
            _ = CloseClipboard();
            put
        });
        _ = DestroyWindow(owner);
        put
    }
}

/// Into the clipboard, which is open and empty.
fn give(what: CLIPBOARD_FORMAT, units: &[u16]) -> Result<()> {
    unsafe {
        let held = GlobalAlloc(GMEM_MOVEABLE, size_of_val(units))?;
        let at = GlobalLock(held).cast::<u16>();
        if !at.is_null() {
            at.copy_from_nonoverlapping(units.as_ptr(), units.len());
            _ = GlobalUnlock(held);
            if SetClipboardData(what.0.into(), Some(HANDLE(held.0))).is_ok() {
                return Ok(()); // (it is Windows' from now on)
            }
        }
        let error = windows::core::Error::from_thread();
        _ = GlobalFree(Some(held));
        Err(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};

    /// As the shell reads it, and not by the clipboard, which is the user's.
    #[test]
    fn a_file_is_copied_as_explorer_does() {
        let units = dropped(r"D:\Made up\España 1.txt");
        unsafe {
            let held = GlobalAlloc(GMEM_MOVEABLE, size_of_val(&units[..])).unwrap();
            GlobalLock(held).cast::<u16>().copy_from_nonoverlapping(units.as_ptr(), units.len());
            _ = GlobalUnlock(held);
            let (drop, mut name) = (HDROP(held.0), [0; 64]);
            let (many, long) = (DragQueryFileW(drop, u32::MAX, None), DragQueryFileW(drop, 0, Some(&mut name)));
            _ = GlobalFree(Some(held));
            assert_eq!((many, String::from_utf16_lossy(&name[..long as usize])), (1, r"D:\Made up\España 1.txt".to_string()));
        }
    }
}
