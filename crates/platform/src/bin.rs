//! The recycle bin as Explorer shows it: it writes the picture it has now, full or empty, where it has always read it from, so nobody has to go
//! through what is in it. Only read.
use std::sync::Once;
use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_NOTIFY, REG_NOTIFY_CHANGE_LAST_SET, RRF_RT_REG_SZ, RegGetValueW, RegNotifyChangeKeyValue, RegOpenKeyExW};
use windows::core::{PCWSTR, w};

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
        std::thread::spawn(move || unsafe {
            let mut key = HKEY::default();
            if RegOpenKeyExW(HKEY_CURRENT_USER, PICTURE, None, KEY_NOTIFY, &mut key).is_ok() {
                while RegNotifyChangeKeyValue(key, false, REG_NOTIFY_CHANGE_LAST_SET, None, false).is_ok() {
                    changed();
                }
            }
        });
    });
}
