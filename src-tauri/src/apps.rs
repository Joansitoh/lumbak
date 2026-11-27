//! Open windows, app icons, and the clicks that act on them.

use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use std::{collections::HashMap, sync::{Condvar, Mutex}, thread, time::Duration};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits, GetMonitorInfoW, GetObjectW, HBITMAP, HGDIOBJ, MONITOR_DEFAULTTONEAREST,
    HMONITOR, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VK_LWIN, keybd_event};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
    ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE, EVENT_OBJECT_NAMECHANGE,
    EVENT_OBJECT_UNCLOAKED, EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MOVESIZEEND, OBJID_WINDOW,
    EVENT_SYSTEM_FOREGROUND, EnumWindows, GW_OWNER, WINEVENT_OUTOFCONTEXT, GWL_EXSTYLE, GetClassNameW, GetForegroundWindow, GetWindow,
    GetWindowLongPtrW, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
    IsWindowVisible, PostMessageW, SW_HIDE, SW_MINIMIZE, SW_SHOWNOACTIVATE, SW_SHOWNORMAL,
    ShowWindow, SwitchToThisWindow, WM_CLOSE, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, HSTRING, PWSTR, w};

#[derive(Serialize)]
pub struct Win {
    hwnd: isize,
    title: String,
    /// What groups windows and launches the app: `shell:AppsFolder\<AUMID>` or the exe path.
    app: String,
    minimized: bool,
    /// Top-left of the monitor the window is on (physical px), to match a dock's monitor.
    monitor: (i32, i32),
}

#[derive(Serialize)]
pub struct Snapshot {
    windows: Vec<Win>,
    active: isize,
}

/// Same rules the real taskbar uses to decide a window gets a button.
pub(crate) fn is_app_window(h: HWND) -> bool {
    unsafe {
        if !IsWindowVisible(h).as_bool() || GetWindow(h, GW_OWNER).is_ok_and(|o| !o.is_invalid()) {
            return false;
        }
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        // Never list the dock itself (the only no-activate window we own); Settings does get an icon.
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        if pid == GetCurrentProcessId() && (ex & WS_EX_NOACTIVATE.0 != 0 || text(h) == "lumbak menu") {
            return false;
        }
        if ex & WS_EX_TOOLWINDOW.0 != 0 && ex & WS_EX_APPWINDOW.0 == 0 {
            return false;
        }
        // Cloaked = suspended Store apps and windows on other virtual desktops.
        let mut cloaked = 0u32;
        let ok = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as _, 4).is_ok();
        !(ok && cloaked != 0)
    }
}

fn text(h: HWND) -> String {
    let mut buf = [0u16; 512];
    let n = unsafe { GetWindowTextW(h, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..n])
}

fn class(h: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(h, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..n])
}

pub(crate) fn exe_path(h: HWND) -> Option<String> {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let r = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        _ = CloseHandle(p);
        r.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

/// Store apps (and Win32 apps that set one) carry an AppUserModelID on the window.
fn aumid(h: HWND) -> Option<String> {
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(h).ok()?;
        let s = store.GetValue(&PKEY_AppUserModel_ID).ok()?.to_string();
        (!s.is_empty()).then_some(s)
    }
}

fn app_key(h: HWND) -> Option<String> {
    aumid(h).map(|id| format!("shell:AppsFolder\\{id}")).or_else(|| exe_path(h))
}

#[tauri::command]
pub fn list_windows() -> Snapshot {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
        let out = unsafe { &mut *(out.0 as *mut Vec<HWND>) };
        if is_app_window(h) {
            out.push(h);
        }
        true.into()
    }
    let mut hwnds: Vec<HWND> = Vec::new();
    unsafe { _ = EnumWindows(Some(each), LPARAM(&mut hwnds as *mut _ as isize)) };

    let windows = hwnds
        .into_iter()
        .filter_map(|h| {
            let title = text(h);
            (!title.is_empty()).then_some(())?;
            Some(Win {
                hwnd: h.0 as isize,
                app: app_key(h)?,
                title,
                minimized: unsafe { IsIconic(h).as_bool() },
                monitor: monitor_origin(h),
            })
        })
        .collect();
    Snapshot { windows, active: unsafe { GetForegroundWindow().0 as isize } }
}

fn monitor_origin(h: HWND) -> (i32, i32) {
    unsafe {
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        _ = GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut mi);
        (mi.rcMonitor.left, mi.rcMonitor.top)
    }
}

/// Bring a window to the front (restoring it if minimized).
#[tauri::command]
pub fn activate(hwnd: isize) {
    // Unlike SetForegroundWindow this isn't blocked for a non-foreground caller.
    unsafe { SwitchToThisWindow(HWND(hwnd as _), true) };
}

/// Click on the dock button of the app in front: minimize it.
#[tauri::command]
pub fn minimize(hwnd: isize) {
    unsafe { _ = ShowWindow(HWND(hwnd as _), SW_MINIMIZE) };
}

#[tauri::command]
pub fn close_window(hwnd: isize) {
    unsafe { _ = PostMessageW(Some(HWND(hwnd as _)), WM_CLOSE, WPARAM(0), LPARAM(0)) };
}

#[tauri::command]
pub fn launch(app: String) {
    unsafe {
        ShellExecuteW(None, w!("open"), &HSTRING::from(app), None, None, SW_SHOWNORMAL);
    }
}

#[tauri::command]
pub fn start_menu() {
    // Pressing on the dock already closed an open Start (mouse down); the click (mouse up)
    // must not reopen it. Same toggle feel as the real Start button.
    let just_closed = START_CLOSED_AT.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_millis(500));
    if just_closed && !START_OPEN.load(Ordering::SeqCst) {
        return;
    }
    unsafe {
        keybd_event(VK_LWIN.0 as u8, 0, KEYBD_EVENT_FLAGS(0), 0);
        keybd_event(VK_LWIN.0 as u8, 0, KEYEVENTF_KEYUP, 0);
    }
}

/// Clock click: Windows' own calendar + notifications flyout (Win+N).
/// ponytail: Explorer opens it (and Start) on the primary monitor while its taskbars are hidden;
/// focus tricks and messages to the secondary taskbar don't change that (tested on Windows 11).
#[tauri::command]
pub fn calendar() {
    let n = 0x4E; // 'N'
    unsafe {
        keybd_event(VK_LWIN.0 as u8, 0, KEYBD_EVENT_FLAGS(0), 0);
        keybd_event(n, 0, KEYBD_EVENT_FLAGS(0), 0);
        keybd_event(n, 0, KEYEVENTF_KEYUP, 0);
        keybd_event(VK_LWIN.0 as u8, 0, KEYEVENTF_KEYUP, 0);
    }
}

static START_OPEN: AtomicBool = AtomicBool::new(false);
static START_CLOSED_AT: Mutex<Option<Instant>> = Mutex::new(None);

/// Pause/resume the webview of the window `hwnd` (its renderer, timers and rAF). Hiding the HWND
/// alone doesn't: WebView2 keeps rendering. Call with true before showing and false after hiding.
pub fn webview_visible(app: &tauri::AppHandle, hwnd: HWND, visible: bool) {
    use tauri::Manager;
    for w in app.webview_windows().values() {
        if w.hwnd().is_ok_and(|h| h.0 as isize == hwnd.0 as isize) {
            _ = w.with_webview(move |p| unsafe {
                use webview2_com::Microsoft::Web::WebView2::Win32::{
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL, ICoreWebView2_19,
                };
                use windows::core::Interface;
                let c = p.controller();
                // Hidden: let WebView2 trim the renderer's memory; back to normal before showing.
                // Errors (runtime too old for ICoreWebView2_19) are ignored.
                let level = if visible { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW };
                let set = || c.CoreWebView2()?.cast::<ICoreWebView2_19>()?.SetMemoryUsageTargetLevel(level);
                if visible {
                    _ = set();
                }
                _ = c.SetIsVisible(visible);
                if !visible {
                    _ = set();
                }
            });
        }
    }
}

static APP: std::sync::OnceLock<tauri::AppHandle> = std::sync::OnceLock::new();

/// Track when Start (or its search) gains/loses the foreground, and tell the docks at once
/// which window is in front (their poll is too slow for the active-app line and for clicks).
/// Call on the main thread.
pub fn watch_start(app: tauri::AppHandle) {
    _ = APP.set(app);
    unsafe extern "system" fn on_foreground(_: HWINEVENTHOOK, _: u32, h: HWND, _: i32, _: i32, _: u32, _: u32) {
        if let Some(app) = APP.get() {
            use tauri::Emitter;
            _ = app.emit("foreground", h.0 as isize);
        }
        let open = exe_path(h).is_some_and(|p| {
            let p = p.to_ascii_lowercase();
            p.ends_with("\\startmenuexperiencehost.exe") || p.ends_with("\\searchhost.exe")
        });
        if START_OPEN.swap(open, Ordering::SeqCst) && !open {
            *START_CLOSED_AT.lock().unwrap() = Some(Instant::now());
        }
        wake();
    }
    /// Windows appearing, closing, retitling, (un)minimizing, moving between monitors or desktops.
    unsafe extern "system" fn on_change(_: HWINEVENTHOOK, _: u32, _: HWND, id_object: i32, id_child: i32, _: u32, _: u32) {
        if id_object == OBJID_WINDOW.0 && id_child == CHILDID_SELF as i32 {
            wake();
        }
    }
    unsafe {
        SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(on_foreground), 0, 0, WINEVENT_OUTOFCONTEXT);
        for (lo, hi) in [
            (EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MOVESIZEEND),
            (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
            (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE),
            (EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_NAMECHANGE),
            (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
        ] {
            // Not WINEVENT_SKIPOWNPROCESS: Settings has a dock icon too.
            SetWinEventHook(lo, hi, None, Some(on_change), 0, 0, WINEVENT_OUTOFCONTEXT);
        }
    }
}

static ICONS: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);

/// 64 px icon of an exe/lnk/AppsFolder item as a PNG data URL. Cached for the session.
#[tauri::command]
pub fn app_icon(app: String) -> Option<String> {
    let mut cache = ICONS.lock().unwrap();
    let cache = cache.get_or_insert_with(HashMap::new);
    cache.entry(app.clone()).or_insert_with(|| icon_png(&app)).clone()
}

fn icon_png(app: &str) -> Option<String> {
    unsafe {
        _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(app), None).ok()?;
        let bmp = f.GetImage(SIZE { cx: 64, cy: 64 }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK).ok()?;
        let pixels = bitmap_bgra(bmp);
        _ = DeleteObject(HGDIOBJ(bmp.0));
        let (w, h, mut px) = pixels?;

        // BGRA premultiplied -> RGBA straight. No alpha at all means an opaque bitmap.
        let opaque = px.chunks(4).all(|p| p[3] == 0);
        for p in px.chunks_mut(4) {
            p.swap(0, 2);
            let a = p[3] as u32;
            if opaque {
                p[3] = 255;
            } else if a > 0 && a < 255 {
                for c in &mut p[..3] {
                    *c = ((*c as u32 * 255) / a).min(255) as u8;
                }
            }
        }
        png_url(w, h, &px)
    }
}

/// Raw 32-bit top-down BGRA pixels of a bitmap. Doesn't free it.
pub(crate) fn bitmap_bgra(bmp: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    unsafe {
        let mut info = BITMAP::default();
        GetObjectW(HGDIOBJ(bmp.0), size_of::<BITMAP>() as i32, Some(&mut info as *mut _ as _));
        let (w, h) = (info.bmWidth, info.bmHeight.abs());
        if w <= 0 || h <= 0 {
            return None;
        }
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // top-down rows
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut px = vec![0u8; (w * h * 4) as usize];
        let dc = CreateCompatibleDC(None);
        let rows = GetDIBits(dc, bmp, 0, h as u32, Some(px.as_mut_ptr() as _), &mut bmi, DIB_RGB_COLORS);
        _ = DeleteDC(dc);
        (rows != 0).then_some((w as u32, h as u32, px))
    }
}

pub(crate) fn png_url(w: u32, h: u32, rgba: &[u8]) -> Option<String> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().ok()?.write_image_data(rgba).ok()?;
    Some(format!("data:image/png;base64,{}", STANDARD.encode(out)))
}

/// Docks and whether each is hidden for a fullscreen app.
static DOCKS: Mutex<Vec<(isize, bool)>> = Mutex::new(Vec::new());
/// Set by the window-event hooks (watch_start); wakes the watcher thread.
static DIRTY: Mutex<bool> = Mutex::new(false);
static WAKE: Condvar = Condvar::new();

fn wake() {
    *DIRTY.lock().unwrap() = true;
    WAKE.notify_one();
}

/// Hide the dock while a fullscreen app (game, video) is in front on its monitor, and tell the
/// docks when the window list changed ("windows") so they don't have to poll it.
/// One thread for all docks, asleep until a window event (or the 1 s fallback, for browser F11,
/// which only moves a window: LOCATIONCHANGE fires on every mouse move, too costly to hook).
pub fn watch_fullscreen(dock: isize) {
    let mut docks = DOCKS.lock().unwrap();
    docks.push((dock, false));
    if docks.len() > 1 {
        return;
    }
    thread::spawn(|| {
        loop {
            let dirty = DIRTY.lock().unwrap();
            let (mut dirty, _) = WAKE.wait_timeout_while(dirty, Duration::from_secs(1), |d| !*d).unwrap();
            let changed = std::mem::take(&mut *dirty);
            drop(dirty);
            for (dock, hidden) in DOCKS.lock().unwrap().iter_mut() {
                let h = HWND(*dock as _);
                let full = unsafe { fullscreen_in_front(h) };
                // Wait for APP (set by watch_start) so the webview is paused too; retried next round.
                if full != *hidden && let Some(app) = APP.get() {
                    *hidden = full;
                    if !full {
                        webview_visible(app, h, true);
                    }
                    unsafe { _ = ShowWindow(h, if full { SW_HIDE } else { SW_SHOWNOACTIVATE }) };
                    if full {
                        webview_visible(app, h, false);
                    }
                }
            }
            if changed && let Some(app) = APP.get() {
                use tauri::Emitter;
                _ = app.emit("windows", ());
            }
            // Coalesce bursts: opening a window fires a dozen events, some apps retitle constantly.
            if changed {
                thread::sleep(Duration::from_millis(200));
            }
        }
    });
}

unsafe fn fullscreen_in_front(dock: HWND) -> bool {
    unsafe {
        // Topmost window on the dock's monitor, not the foreground one: focus may be on another monitor.
        struct Q { mon: HMONITOR, top: HWND }
        unsafe extern "system" fn each(h: HWND, q: LPARAM) -> BOOL {
            let q = unsafe { &mut *(q.0 as *mut Q) };
            if is_app_window(h)
                && unsafe { !IsIconic(h).as_bool() && MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) == q.mon }
                && !matches!(class(h).as_str(), "Progman" | "WorkerW")
            {
                q.top = h;
                return false.into();
            }
            true.into()
        }
        let mon = MonitorFromWindow(dock, MONITOR_DEFAULTTONEAREST);
        let mut q = Q { mon, top: HWND::default() };
        _ = EnumWindows(Some(each), LPARAM(&mut q as *mut _ as isize));
        let fg = q.top;
        if fg.is_invalid() {
            return false;
        }
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let mut r = RECT::default();
        if !GetMonitorInfoW(mon, &mut mi).as_bool() || GetWindowRect(fg, &mut r).is_err() {
            return false;
        }
        let m = mi.rcMonitor;
        r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
    }
}
