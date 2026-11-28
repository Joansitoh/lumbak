//! Window previews over the dock: live DWM thumbnails drawn onto the "preview" window, and
//! Windows' own "peek" (every other window fades out, the hovered one shows full size).
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Dwm::{
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY, DWM_TNP_RECTDESTINATION, DWM_TNP_SOURCECLIENTAREAONLY,
    DWM_TNP_VISIBLE, DwmQueryThumbnailSourceSize, DwmRegisterThumbnail, DwmUnregisterThumbnail,
    DwmUpdateThumbnailProperties,
};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetWindowPlacement, IsWindowVisible, GetWindowRect, IsIconic, SW_HIDE, SWP_NOACTIVATE, SWP_SHOWWINDOW,
    HWND_TOPMOST, SetWindowPos, ShowWindow, WINDOWPLACEMENT,
};

/// Registered thumbnails (HTHUMBNAIL values), replaced on every update.
static THUMBS: Mutex<Vec<isize>> = Mutex::new(Vec::new());

fn preview_hwnd(app: &AppHandle) -> Option<HWND> {
    Some(HWND(app.get_webview_window("preview")?.hwnd().ok()?.0 as _))
}

/// Show the preview window at `rect` (x, y, w, h in physical px), or hide it (None).
#[tauri::command]
pub fn preview_place(app: AppHandle, rect: Option<[i32; 4]>) -> tauri::Result<()> {
    let Some(w) = app.get_webview_window("preview") else { return Ok(()) };
    let h = HWND(w.hwnd()?.0 as _);
    match rect {
        Some([x, y, cw, ch]) => {
            // On top of the topmost band every time: the dock (topmost too, and as tall as the
            // magnified icons) gets raised now and then, and would cover the previews and
            // swallow the pointer, so they'd close as soon as you reached them.
            crate::adapter::webview_visible(&app, h, true);
            unsafe {
                _ = SetWindowPos(h, Some(HWND_TOPMOST), x, y, cw, ch, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            }
        }
        None => {
            unsafe { _ = ShowWindow(h, SW_HIDE) };
            crate::adapter::webview_visible(&app, h, false);
        }
    }
    Ok(())
}

/// Is the pointer over the preview window (margin included)? The page's own enter/leave events
/// are unreliable on this non-activating window, so closing is decided with this instead.
#[tauri::command]
pub fn preview_cursor_inside(app: AppHandle) -> bool {
    let Some(h) = preview_hwnd(&app) else { return false };
    let (mut p, mut r) = (POINT::default(), RECT::default());
    unsafe {
        IsWindowVisible(h).as_bool() && GetCursorPos(&mut p).is_ok() && GetWindowRect(h, &mut r).is_ok() && p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom
    }
}

/// Width / height of each window (its restored size if minimized), to size the preview boxes.
#[tauri::command]
pub fn window_aspects(hwnds: Vec<isize>) -> Vec<f64> {
    hwnds
        .into_iter()
        .map(|h| unsafe {
            let h = HWND(h as _);
            let mut r = RECT::default();
            if IsIconic(h).as_bool() {
                let mut wp = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
                _ = GetWindowPlacement(h, &mut wp);
                r = wp.rcNormalPosition;
            } else {
                _ = GetWindowRect(h, &mut r);
            }
            let (w, hh) = ((r.right - r.left).max(1) as f64, (r.bottom - r.top).max(1) as f64);
            w / hh
        })
        .collect()
}

/// Draw each window's live thumbnail into its box (physical px, inside the preview window),
/// fitted to the window's aspect ratio. An empty list removes them all.
#[tauri::command]
pub fn preview_thumbs(app: AppHandle, items: Vec<(isize, [f64; 4])>) {
    let mut thumbs = THUMBS.lock().unwrap();
    for t in thumbs.drain(..) {
        unsafe { _ = DwmUnregisterThumbnail(t) };
    }
    let Some(dest) = preview_hwnd(&app) else { return };
    for (src, [x, y, bw, bh]) in items {
        let Ok(t) = (unsafe { DwmRegisterThumbnail(dest, HWND(src as _)) }) else { continue };
        thumbs.push(t);
        let size = unsafe { DwmQueryThumbnailSourceSize(t) }.unwrap_or_default();
        let (sw, sh) = (size.cx.max(1) as f64, size.cy.max(1) as f64);
        let k = (bw / sw).min(bh / sh);
        let (w, h) = (sw * k, sh * k);
        let (l, t2) = (x + (bw - w) / 2.0, y + (bh - h) / 2.0);
        let props = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE | DWM_TNP_OPACITY | DWM_TNP_SOURCECLIENTAREAONLY,
            rcDestination: RECT {
                left: l.round() as i32,
                top: t2.round() as i32,
                right: (l + w).round() as i32,
                bottom: (t2 + h).round() as i32,
            },
            opacity: 255,
            fVisible: true.into(),
            fSourceClientAreaOnly: false.into(),
            ..Default::default()
        };
        unsafe { _ = DwmUpdateThumbnailProperties(t, &props) };
    }
}

/// The peek's thumbnail (0 = none).
static PEEK: Mutex<isize> = Mutex::new(0);

/// Peek at a window (0 = stop): a click-through overlay just under the previews dims the
/// monitor and shows that window full size, where it is (like the taskbar's own peek, which is
/// undocumented and didn't work here).
#[tauri::command]
pub fn peek(app: AppHandle, hwnd: isize) -> tauri::Result<()> {
    let Some(w) = app.get_webview_window("peek") else { return Ok(()) };
    let overlay = HWND(w.hwnd()?.0 as _);
    let mut t = PEEK.lock().unwrap();
    if *t != 0 {
        unsafe { _ = DwmUnregisterThumbnail(std::mem::take(&mut *t)) };
    }
    if hwnd == 0 {
        unsafe { _ = ShowWindow(overlay, SW_HIDE) };
        crate::adapter::webview_visible(&app, overlay, false);
        return Ok(());
    }
    crate::adapter::webview_visible(&app, overlay, true);
    let src = HWND(hwnd as _);
    unsafe {
        let mut r = RECT::default();
        if IsIconic(src).as_bool() {
            let mut wp = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            _ = GetWindowPlacement(src, &mut wp);
            r = wp.rcNormalPosition;
        } else {
            _ = GetWindowRect(src, &mut r);
        }
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        _ = GetMonitorInfoW(MonitorFromWindow(src, MONITOR_DEFAULTTONEAREST), &mut mi);
        let m = mi.rcMonitor;
        let above = preview_hwnd(&app).unwrap_or_default();
        _ = SetWindowPos(overlay, Some(above), m.left, m.top, m.right - m.left, m.bottom - m.top, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        let Ok(th) = DwmRegisterThumbnail(overlay, src) else { return Ok(()) };
        *t = th;
        let props = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE | DWM_TNP_OPACITY | DWM_TNP_SOURCECLIENTAREAONLY,
            rcDestination: RECT { left: r.left - m.left, top: r.top - m.top, right: r.right - m.left, bottom: r.bottom - m.top },
            opacity: 255,
            fVisible: true.into(),
            fSourceClientAreaOnly: false.into(),
            ..Default::default()
        };
        _ = DwmUpdateThumbnailProperties(th, &props);
    }
    _ = w.emit("peek-on", ());
    Ok(())
}
