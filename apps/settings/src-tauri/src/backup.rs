//! Whole-config snapshots: settings.json + state.json (pins, icon order, tray, Start pins) in one
//! JSON value. Saved ones live in %APPDATA%\lumbak\profiles\<name>.json; export/import hand the
//! same value to the page, which writes or reads the file the user picks. API keys stay out: they
//! live in Windows' credential store (core::secrets), not in these files.
use lumbak_core::settings::{self, DockState};
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use windows::Win32::Foundation::{CloseHandle, LPARAM, WPARAM};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, QueryFullProcessImageNameW,
    WaitForSingleObject,
};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowThreadProcessId, PostMessageW, WM_CLOSE};
use windows::core::{PWSTR, w};

fn profiles() -> PathBuf {
    settings::dir().join("profiles")
}

/// A name as a file name: Windows' forbidden characters become '_'.
fn file(name: &str) -> Result<PathBuf, String> {
    let n: String = name.trim().chars().map(|c| if "<>:\"/\\|?*".contains(c) || c.is_control() { '_' } else { c }).take(60).collect();
    let n = n.trim_end_matches(['.', ' ']);
    if n.is_empty() {
        return Err("empty name".into());
    }
    Ok(profiles().join(format!("{n}.json")))
}

/// The current config.
#[tauri::command]
pub fn config_export() -> Value {
    let s = settings::parse(fs::read_to_string(settings::path()).ok().as_deref());
    json!({ "lumbak": 1, "settings": s, "state": settings::load_state() })
}

/// Replace the current config with `config` (an export or a saved one). Settings are parsed key by
/// key like a load; the dock follows them live. Its state it only reads at start: when that
/// changes, the dock is closed first (so it can't write its old state back), then restarted.
#[tauri::command]
pub fn config_import(config: Value) -> Result<(), String> {
    let s = config.get("settings").filter(|v| v.is_object()).ok_or("not a lumbak config")?;
    settings::save(&settings::parse(Some(&s.to_string()))).map_err(|e| e.to_string())?;
    let Some(st) = config.get("state").and_then(|v| serde_json::from_value::<DockState>(v.clone()).ok()) else { return Ok(()) };
    if st == settings::load_state() {
        return Ok(());
    }
    let dock = stop_dock();
    settings::save_state(&st).map_err(|e| e.to_string())?;
    if let Some(exe) = dock {
        std::process::Command::new(exe).spawn().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Close the running dock (WM_CLOSE, as Quit does) and wait for it to exit. Its exe, to start it
/// again; None when no dock runs.
fn stop_dock() -> Option<PathBuf> {
    unsafe {
        let h = FindWindowW(w!("lumbak-notify"), None).ok()?;
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let p = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok();
        let mut exe = None;
        if let Some(p) = p {
            let mut buf = [0u16; 1024];
            let mut n = buf.len() as u32;
            if QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n).is_ok() {
                exe = Some(PathBuf::from(String::from_utf16_lossy(&buf[..n as usize])));
            }
        }
        _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
        if let Some(p) = p {
            // It gives the taskbar back and releases its single-instance mutex on the way out.
            WaitForSingleObject(p, 5000);
            _ = CloseHandle(p);
        }
        Some(exe.unwrap_or_else(crate::adapter::dock_exe))
    }
}

/// Saved configs, newest first.
#[tauri::command]
pub fn profiles_list() -> Vec<String> {
    let mut v: Vec<_> = fs::read_dir(profiles())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.extension()? != "json" {
                return None;
            }
            Some((e.metadata().and_then(|m| m.modified()).ok(), p.file_stem()?.to_string_lossy().into_owned()))
        })
        .collect();
    v.sort_by(|a, b| b.0.cmp(&a.0));
    v.into_iter().map(|(_, n)| n).collect()
}

/// Save `config` (the current one when None, e.g. an imported file to keep) under `name`.
#[tauri::command]
pub fn profile_save(name: String, config: Option<Value>) -> Result<(), String> {
    let f = file(&name)?;
    fs::create_dir_all(profiles()).map_err(|e| e.to_string())?;
    let c = config.unwrap_or_else(config_export);
    fs::write(f, serde_json::to_vec_pretty(&c).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn profile_get(name: String) -> Result<Value, String> {
    let t = fs::read_to_string(file(&name)?).map_err(|e| e.to_string())?;
    serde_json::from_str(&t).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn profile_delete(name: String) -> Result<(), String> {
    fs::remove_file(file(&name)?).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_file_safe() {
        let n = |s: &str| file(s).map(|p| p.file_name().unwrap().to_string_lossy().into_owned());
        assert_eq!(n("Mi dock").unwrap(), "Mi dock.json");
        assert_eq!(n(" a/b:c? ").unwrap(), "a_b_c_.json");
        assert_eq!(n("x.. ").unwrap(), "x.json");
        assert!(n("  ").is_err() && n("..").is_err());
    }
}
