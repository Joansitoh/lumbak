//! The recycle bin as Explorer shows it: it writes the picture it has now, full or empty, where it has always read it from, so nobody has to go
//! through what is in it. And what the user lets go on it ([`put`]): moved there by the shell, as Explorer does it.
use std::path::Path;
use std::sync::Once;
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::UI::Shell::{FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_WANTNUKEWARNING, FOFX_ADDUNDORECORD, FOFX_RECYCLEONDELETE, FileOperation, IFileOperation, IShellItem, SHCreateItemFromParsingName};
use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_NOTIFY, REG_NOTIFY_CHANGE_LAST_SET, RRF_RT_REG_SZ, RegGetValueW, RegNotifyChangeKeyValue, RegOpenKeyExW};
use windows::core::{HSTRING, PCWSTR, Result, w};

/// What the shell calls it.
pub const KEY: &str = "::{645FF040-5081-101B-9F08-00AA002F954E}";
const PICTURE: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\CLSID\{645FF040-5081-101B-9F08-00AA002F954E}\DefaultIcon");

/// The file its picture is in now, and which of that file's.
pub(crate) fn picture() -> Option<(String, i32)> {
    let (mut said, mut size) = ([0u16; 520], 1040);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, PICTURE, None, RRF_RT_REG_SZ, None, Some(said.as_mut_ptr().cast()), Some(&mut size)) }.ok().ok()?;
    let said = String::from_utf16_lossy(&said[..(size as usize / 2).saturating_sub(1)]);
    let (file, which) = said.rsplit_once(',')?;
    Some((file.trim_matches('"').to_string(), which.trim().parse().ok()?))
}

/// `changed` runs on a thread of its own each time it is another, from the first call on.
pub fn watch(changed: fn()) {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        lumbak_core::aside::spawn(move || unsafe {
            let mut key = HKEY::default();
            if RegOpenKeyExW(HKEY_CURRENT_USER, PICTURE, None, KEY_NOTIFY, &mut key).is_ok() {
                while RegNotifyChangeKeyValue(key, false, REG_NOTIFY_CHANGE_LAST_SET, None, false).is_ok() {
                    changed();
                }
            }
        });
    });
}

/// Whether that can go there: a file or a folder by its whole path, but not a drive, nor what is in a bin already.
fn takes(path: &str) -> bool {
    let at = Path::new(path);
    !path.contains(char::is_control) && at.is_absolute() && at.file_name().is_some() && !at.components().any(|part| part.as_os_str().eq_ignore_ascii_case("$Recycle.Bin"))
}

/// Those files and folders go to the bin, from which Explorer puts them back (its Ctrl+Z too). Without a question, as when they are let go on the
/// desktop's; but Windows asks before one that no bin can hold (too big, or on a server), and shows how it goes if it takes long. If one can't
/// go there, none does. Waits until it is done: for a thread of its own.
pub fn put(paths: &[String]) -> Result<()> {
    if paths.is_empty() || !paths.iter().all(|path| takes(path)) {
        return Ok(());
    }
    unsafe {
        _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let work: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
        work.SetOperationFlags(FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_WANTNUKEWARNING | FOFX_ADDUNDORECORD | FOFX_RECYCLEONDELETE)?;
        for path in paths {
            let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path), None)?;
            work.DeleteItem(&item, None)?;
        }
        work.PerformOperations()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drive_and_what_is_in_a_bin_do_not_go_to_it() {
        for yes in [r"C:\a.txt", r"C:\Some folder", r"\\server\shared\a.txt"] {
            assert!(takes(yes), "{yes}");
        }
        for no in ["", "a.txt", r"C:\", r"\\server\shared", r"C:\$RECYCLE.BIN\S-1\$R1.txt", KEY, "C:\\a\n.txt"] {
            assert!(!takes(no), "{no}");
        }
    }

    /// The real bin, with a file of the test's own: by hand, with the folder to make it in.
    #[test]
    #[ignore = "it leaves a file in the user's bin"]
    fn a_file_goes_to_the_bin() {
        let file = Path::new(&std::env::var("LUMBAK_BIN").unwrap()).join("made up by lumbak.txt");
        std::fs::write(&file, "nothing").unwrap();
        put(&[file.to_string_lossy().into_owned()]).unwrap();
        assert!(!file.exists());
    }
}
