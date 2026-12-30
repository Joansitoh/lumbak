//! The clipboard's text, for what is typed in lumbak, and for what it gives to be pasted elsewhere.
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber, OpenClipboard, RegisterClipboardFormatW, SetClipboardData};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::{CF_HDROP, CF_UNICODETEXT};
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, HWND_MESSAGE};
use windows::core::{PCWSTR, Result, w};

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
            let text = read(units);
            _ = GlobalUnlock(held);
            Some(text)
        };
        let text = read();
        _ = CloseClipboard();
        text
    }
}

/// Up to the 0 that ends it.
fn read(units: &[u16]) -> String {
    let units = units.split(|unit| *unit == 0).next().unwrap_or_default();
    // (It may be a password: with room for all of it, for no piece to be left behind. No unit takes more than three bytes.)
    let mut text = String::with_capacity(units.len() * 3);
    text.extend(char::decode_utf16(units.iter().copied()).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)));
    text
}

/// That text takes the place of whatever is in it. Another program may have it open for a moment: on a worker thread.
pub fn copy(text: &str) -> Result<()> {
    put(&[(CF_UNICODETEXT.0.into(), text.encode_utf16().chain([0]).collect())])
}

/// The number the clipboard had with the last secret of ours in it.
static SECRET: AtomicU32 = AtomicU32::new(0);

/// The same with a password or a code: Windows keeps it out of its history and of the user's other PCs, and tells the programs that
/// watch the clipboard to leave it alone. (They are asked to: one that doesn't care reads it as any other.) Say the number it gives
/// to [`forget`] after a while.
pub fn copy_secret(text: &str) -> Result<u32> {
    let mut all = secret(text);
    let put = put(&all);
    lumbak_core::vault::wipe_units(&mut all[0].1);
    put?;
    let number = unsafe { GetClipboardSequenceNumber() };
    SECRET.store(number, SeqCst);
    Ok(number)
}

/// The clipboard is emptied, if what is in it is still the secret of that number.
pub fn forget(number: u32) {
    if SECRET.compare_exchange(number, 0, SeqCst, SeqCst).is_err() || number == 0 {
        return;
    }
    unsafe {
        if GetClipboardSequenceNumber() == number && opened(None).is_ok() {
            // (Somebody may have copied something just before it was ours.)
            if GetClipboardSequenceNumber() == number {
                _ = EmptyClipboard();
            }
            _ = CloseClipboard();
        }
    }
}

/// The same, whichever it is: the program is ending.
pub fn forget_all() {
    forget(SECRET.load(SeqCst));
}

fn secret(text: &str) -> Vec<(u32, Vec<u16>)> {
    // (With its room from the start: growing would leave a copy behind.)
    let mut units = Vec::with_capacity(text.encode_utf16().count() + 1);
    units.extend(text.encode_utf16().chain([0]));
    // (A DWORD each: the first is there or isn't, and the other two say no.)
    let no = |name: PCWSTR| (unsafe { RegisterClipboardFormatW(name) }, vec![0, 0]);
    vec![
        (CF_UNICODETEXT.0.into(), units),
        no(w!("ExcludeClipboardContentFromMonitorProcessing")),
        no(w!("CanIncludeInClipboardHistory")),
        no(w!("CanUploadToCloudClipboard")),
    ]
}

/// That file or folder does, as copied in Explorer: it is pasted in a folder, or into a message. As [`copy`].
pub fn copy_file(path: &str) -> Result<()> {
    put(&[(CF_HDROP.0.into(), dropped(path))])
}

/// A `DROPFILES` with that path alone, by halves: where the names start (after its 20 bytes), nowhere dropped, and wide letters. The
/// names end with one that is empty.
fn dropped(path: &str) -> Vec<u16> {
    [20, 0, 0, 0, 0, 0, 0, 0, 1, 0].into_iter().chain(path.encode_utf16()).chain([0, 0]).collect()
}

/// The clipboard, open for `owner`: another program may have it for a moment.
unsafe fn opened(owner: Option<HWND>) -> Result<()> {
    let mut open = unsafe { OpenClipboard(owner) };
    for _ in 0..10 {
        if open.is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(30));
        open = unsafe { OpenClipboard(owner) };
    }
    open
}

/// Into the clipboard, in place of all there was: each with what it is.
fn put(all: &[(u32, Vec<u16>)]) -> Result<()> {
    unsafe {
        // (What is put there needs an owner, and that is a window. One that never shows, gone at once.)
        let owner = CreateWindowExW(Default::default(), w!("STATIC"), None, Default::default(), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None)?;
        let put = opened(Some(owner)).and_then(|()| {
            // (What says that it is a secret goes first: with none of that, nor does the text.)
            let put = EmptyClipboard().and_then(|()| all.iter().rev().try_for_each(|(what, units)| give(*what, units)));
            _ = CloseClipboard();
            put
        });
        _ = DestroyWindow(owner);
        put
    }
}

/// Into the clipboard, which is open and empty.
fn give(what: u32, units: &[u16]) -> Result<()> {
    unsafe {
        let held = GlobalAlloc(GMEM_MOVEABLE, size_of_val(units))?;
        let at = GlobalLock(held).cast::<u16>();
        if !at.is_null() {
            at.copy_from_nonoverlapping(units.as_ptr(), units.len());
            _ = GlobalUnlock(held);
            if SetClipboardData(what, Some(HANDLE(held.0))).is_ok() {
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
    use windows::Win32::System::DataExchange::GetClipboardFormatNameW;
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};

    /// (Not by the clipboard, which is the user's.)
    #[test]
    fn a_secret_says_that_it_is_one() {
        let all = secret("made up");
        assert_eq!(String::from_utf16(&all[0].1).unwrap(), "made up\0");
        // (Made with all its room: what grows leaves pieces of a password behind.)
        let long = secret(&"ñ1".repeat(100));
        assert_eq!((long[0].1.len(), long[0].1.capacity()), (201, 201));
        let pasted = read(&long[0].1);
        assert!(pasted == "ñ1".repeat(100) && pasted.capacity() == 200 * 3);
        assert!(all.len() == 4 && all[1..].iter().all(|(what, no)| *what >= 0xC000 && no == &[0, 0]), "registered, and a DWORD of 0");
        // (By the names that Windows documents.)
        let names = all[1..].iter().map(|(what, _)| {
            let mut name = [0; 64];
            let long = unsafe { GetClipboardFormatNameW(*what, &mut name) };
            String::from_utf16_lossy(&name[..long as usize])
        });
        assert!(names.eq(["ExcludeClipboardContentFromMonitorProcessing", "CanIncludeInClipboardHistory", "CanUploadToCloudClipboard"]));
    }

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
