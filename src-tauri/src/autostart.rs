//! "Run at Windows startup": a value under HKCU\...\Run pointing at this exe with `--autostart`.
//! Per-user, no admin. The NSIS uninstaller deletes the same value (windows/hooks.nsi).

use std::{thread, time::Duration};
use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::core::HSTRING;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "lumbak";

fn cmd_for(exe: &std::path::Path) -> String {
    format!("\"{}\" --autostart", exe.display())
}

fn set_at(key: &str, name: &str, data: &str) -> windows::core::Result<()> {
    let w: Vec<u16> = data.encode_utf16().chain([0]).collect();
    unsafe {
        RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name), REG_SZ.0, Some(w.as_ptr().cast()), (w.len() * 2) as u32).ok()
    }
}

fn get_at(key: &str, name: &str) -> Option<String> {
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    let mut bytes = 0u32;
    unsafe {
        RegGetValueW(HKEY_CURRENT_USER, &key, &name, RRF_RT_REG_SZ, None, None, Some(&mut bytes)).ok().ok()?;
        let mut buf = vec![0u16; bytes as usize / 2];
        RegGetValueW(HKEY_CURRENT_USER, &key, &name, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut bytes)).ok().ok()?;
        Some(String::from_utf16_lossy(&buf).trim_end_matches('\0').to_string())
    }
}

fn del_at(key: &str, name: &str) -> windows::core::Result<()> {
    let e = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name)) };
    if e == ERROR_FILE_NOT_FOUND { Ok(()) } else { e.ok() }
}

/// What the registry says, not a cached flag: false if the value is gone or points at another exe.
#[tauri::command]
pub fn autostart_get() -> bool {
    std::env::current_exe().is_ok_and(|e| get_at(RUN, NAME).is_some_and(|v| v == cmd_for(&e)))
}

/// Debug builds refuse: the dev exe path would be registered and vanish on the next clean.
#[tauri::command]
pub fn autostart_set(enabled: bool) -> Result<(), String> {
    if cfg!(debug_assertions) {
        return Err("only in the installed app".into());
    }
    let r = if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        set_at(RUN, NAME, &cmd_for(&exe))
    } else {
        del_at(RUN, NAME)
    };
    r.map_err(|e| e.to_string())
}

/// `--autostart` fires while the shell is still coming up: hiding a taskbar that doesn't exist yet
/// would do nothing. Wait (max 15 s) for Explorer's, without hammering it.
pub fn wait_for_shell() {
    for _ in 0..60 {
        if crate::taskbar::explorer_tray().is_some() {
            return;
        }
        thread::sleep(Duration::from_millis(250));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_is_quoted_with_flag() {
        assert_eq!(cmd_for(std::path::Path::new(r"C:\Program Files\lumbak\lumbak.exe")), r#""C:\Program Files\lumbak\lumbak.exe" --autostart"#);
    }

    #[test]
    fn registry_round_trip() {
        let key = r"Software\lumbak-test";
        let v = r#""C:\x y\lumbak.exe" --autostart"#;
        set_at(key, "t", v).unwrap();
        assert_eq!(get_at(key, "t").as_deref(), Some(v));
        del_at(key, "t").unwrap();
        assert_eq!(get_at(key, "t"), None);
        del_at(key, "t").unwrap(); // already gone: still ok
        unsafe { _ = windows::Win32::System::Registry::RegDeleteKeyW(HKEY_CURRENT_USER, &HSTRING::from(key)) };
    }
}
