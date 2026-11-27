//! The desktop wallpaper, which the glass shader refracts.

use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Serialize;
use std::{fs, path::PathBuf, time::UNIX_EPOCH};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETDESKWALLPAPER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};

#[derive(Serialize)]
pub struct Wallpaper {
    /// Changes whenever the wallpaper does; pass it back as `since`.
    key: String,
    data: String,
}

fn current_path() -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    unsafe {
        _ = SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            buf.len() as u32,
            Some(buf.as_mut_ptr() as _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(0);
    let p = PathBuf::from(String::from_utf16_lossy(&buf[..len]));
    if len > 0 && p.is_file() {
        return Some(p);
    }
    // Spotlight / slideshow: Windows keeps a copy of whatever is on screen here.
    let t = PathBuf::from(std::env::var("APPDATA").ok()?)
        .join(r"Microsoft\Windows\Themes\TranscodedWallpaper");
    t.is_file().then_some(t)
}

/// Returns `None` when there's no image wallpaper or it hasn't changed since `since`.
#[tauri::command]
pub fn wallpaper(since: String) -> Option<Wallpaper> {
    let path = current_path()?;
    let mtime = fs::metadata(&path).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    let key = format!("{}|{}", path.display(), mtime.as_millis());
    if key == since {
        return None;
    }
    // The webview sniffs the real image type, so the mime here doesn't matter.
    let data = format!("data:image/jpeg;base64,{}", STANDARD.encode(fs::read(&path).ok()?));
    Some(Wallpaper { key, data })
}
