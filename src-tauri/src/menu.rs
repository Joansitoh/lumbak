//! lumbak's own context menus: one transparent window, created hidden at startup (so opening a
//! menu is just a move + show), drawn by the "menu" page. The dock sends it the items, the page
//! measures them and calls `menu_place`, which puts it at the pointer inside that monitor.
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, HWND_TOPMOST, SW_HIDE, SWP_SHOWWINDOW, SetWindowPos, ShowWindow, SwitchToThisWindow,
};

pub fn create(app: &tauri::App) -> tauri::Result<()> {
    WebviewWindowBuilder::new(app, "menu", WebviewUrl::App("menu".into()))
        .title("lumbak menu")
        .inner_size(240.0, 200.0)
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()?;
    Ok(())
}

/// Where the menu opened: the pointer when it was asked for (the page needs a moment to measure,
/// and the pointer may have moved on).
static AT: Mutex<(i32, i32)> = Mutex::new((0, 0));

/// Remember the pointer; the dock calls this on right-click, right before sending the items.
#[tauri::command]
pub fn menu_anchor() {
    let mut p = POINT::default();
    if unsafe { GetCursorPos(&mut p) }.is_ok() {
        *AT.lock().unwrap() = (p.x, p.y);
    }
}

/// Size (logical px) of the rendered menu → show it at the anchor, opening upwards when `up`,
/// kept inside the monitor, and take the focus (keyboard, and losing it closes the menu).
/// `side` is extra room for submenus: on the right, or on the left (returns true) near the
/// right edge, so the menu itself stays at the pointer.
#[tauri::command]
pub fn menu_place(app: AppHandle, w: f64, h: f64, side: f64, up: bool) -> tauri::Result<bool> {
    let Some(win) = app.get_webview_window("menu") else { return Ok(false) };
    let (x, y) = *AT.lock().unwrap();
    let Some(mon) = app.monitor_from_point(x as f64, y as f64)?.or(win.primary_monitor()?) else { return Ok(false) };
    let (mp, ms, k) = (mon.position(), mon.size(), mon.scale_factor());
    let px_of = |v: f64| (v * k).round() as i32;
    let (pw, ph, ps) = (px_of(w), px_of(h), px_of(side));
    let right = mp.x + ms.width as i32;
    let px = x.clamp(mp.x, (right - pw).max(mp.x));
    let py = if up { y - ph } else { y }.clamp(mp.y, (mp.y + ms.height as i32 - ph).max(mp.y));
    let flip = ps > 0 && px + pw + ps > right;
    let hwnd = HWND(win.hwnd()?.0 as _);
    crate::adapter::webview_visible(&app, hwnd, true);
    unsafe {
        _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), if flip { px - ps } else { px }, py, pw + ps, ph, SWP_SHOWWINDOW);
        SwitchToThisWindow(hwnd, true);
    }
    Ok(flip)
}

#[tauri::command]
pub fn menu_hide(app: AppHandle) -> tauri::Result<()> {
    if let Some(win) = app.get_webview_window("menu") {
        let h = HWND(win.hwnd()?.0 as _);
        unsafe { _ = ShowWindow(h, SW_HIDE) };
        crate::adapter::webview_visible(&app, h, false);
    }
    Ok(())
}

/// Settings page to open on: (section, widget id). Taken by a freshly opened settings window;
/// an open one gets a "settings-go" event instead.
static GO: Mutex<Option<(String, Option<String>)>> = Mutex::new(None);

pub fn settings_go(app: &AppHandle, section: Option<String>, widget: Option<String>) {
    let Some(section) = section else { return };
    if app.get_webview_window("settings").is_some() {
        let _ = app.emit_to("settings", "settings-go", (section, widget));
    } else {
        *GO.lock().unwrap() = Some((section, widget));
    }
}

#[tauri::command]
pub fn settings_go_take() -> Option<(String, Option<String>)> {
    GO.lock().unwrap().take()
}
