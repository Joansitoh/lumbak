//! What Windows 11 remembers of each icon it has ever shown: whether the user wants it on the taskbar.

use crate::wins;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Com::{CLSIDFromString, CoTaskMemFree};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW,
};
use windows::Win32::UI::Shell::{KF_FLAG_DEFAULT, SHGetKnownFolderPath};
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

/// The icons Windows shows on its own taskbar and not in its hidden ones, by `Item::id`. Nothing on Windows 10, which
/// keeps this elsewhere and in no form it tells of.
pub fn promoted() -> Vec<String> {
    let (mut all, mut key) = (Vec::new(), HKEY::default());
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, w!(r"Control Panel\NotifyIconSettings"), None, KEY_READ, &mut key) != ERROR_SUCCESS {
            return all;
        }
        for i in 0.. {
            // (Each is a number in decimal.)
            let (mut name, mut len) = ([0u16; 64], 64);
            if RegEnumKeyExW(key, i, Some(PWSTR(name.as_mut_ptr())), &mut len, None, None, None, None) != ERROR_SUCCESS {
                break;
            }
            let name = PCWSTR(name.as_ptr());
            if number(key, name, w!("IsPromoted")) != Some(1) {
                continue;
            }
            if let Some(guid) = text(key, name, w!("IconGuid")) {
                all.push(guid.trim_matches(['{', '}']).to_string());
            } else if let (Some(path), Some(uid)) = (text(key, name, w!("ExecutablePath")), number(key, name, w!("UID"))) {
                all.push(format!("{}:{uid}", wins::canonical_app(&whole(&path))));
            }
        }
        _ = RegCloseKey(key);
    }
    all
}

fn number(key: HKEY, of: PCWSTR, value: PCWSTR) -> Option<u32> {
    let (mut n, mut len) = (0u32, 4);
    unsafe { RegGetValueW(key, of, value, RRF_RT_REG_DWORD, None, Some((&raw mut n).cast()), Some(&mut len)) }.is_ok().then_some(n)
}

fn text(key: HKEY, of: PCWSTR, value: PCWSTR) -> Option<String> {
    let mut units = [0u16; 1024];
    let mut len = size_of_val(&units) as u32;
    unsafe { RegGetValueW(key, of, value, RRF_RT_REG_SZ, None, Some(units.as_mut_ptr().cast()), Some(&mut len)) }.ok().ok()?;
    Some(String::from_utf16_lossy(&units[..units.iter().position(|&u| u == 0)?]))
}

/// The path of a program as Windows writes it there: under one of its known folders (`{6D80...}\App\app.exe`), the
/// folder goes by its GUID.
fn whole(path: &str) -> String {
    let folder = || {
        let (guid, rest) = path.split_once('\\').filter(|(g, _)| g.starts_with('{'))?;
        unsafe {
            let at = SHGetKnownFolderPath(&CLSIDFromString(&HSTRING::from(guid)).ok()?, KF_FLAG_DEFAULT, None).ok()?;
            let folder = at.to_string();
            CoTaskMemFree(Some(at.0.cast()));
            Some(format!(r"{}\{rest}", folder.ok()?))
        }
    };
    folder().unwrap_or_else(|| path.to_string())
}

#[cfg(test)]
mod tests {
    use super::whole;

    #[test]
    fn a_known_folder_is_written_out() {
        let programs = std::env::var("ProgramW6432").unwrap();
        assert_eq!(whole(r"{6D809377-6AF0-444B-8957-A3773F02200E}\App\app.exe"), format!(r"{programs}\App\app.exe"));
        // One Windows doesn't know, and one that is whole already.
        assert_eq!(whole(r"{00000000-0000-0000-0000-000000000001}\a.exe"), r"{00000000-0000-0000-0000-000000000001}\a.exe");
        assert_eq!(whole(r"C:\App\app.exe"), r"C:\App\app.exe");
    }
}
