//! System tray icons without Explorer's taskbar.
//!
//! `Shell_NotifyIcon` finds the tray with `FindWindow("Shell_TrayWnd")` and sends it a
//! WM_COPYDATA. We register a topmost window of that class so apps talk to us first, keep our
//! own copy of their icons, and forward every message to Explorer's real tray so it stays in
//! sync (and nothing is lost if lumbak quits or crashes). Same trick as RetroBar/ManagedShell.

use crate::apps::{bitmap_bgra, png_url};
use crate::taskbar::explorer_tray;
use serde::Serialize;
use std::sync::{Mutex, OnceLock};
use std::{thread, time::Duration};
use tauri::{AppHandle, Emitter};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{DeleteObject, HGDIOBJ};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, CreateWindowExW, GetShellWindow, FindWindowW, GetForegroundWindow, IsWindowVisible,
    SetForegroundWindow, GetWindowLongPtrW, GWL_EXSTYLE, DefWindowProcW, DestroyWindow, GetCursorPos,
    GetIconInfo, GetWindowThreadProcessId, HICON, HWND_BOTTOM, HWND_BROADCAST, HWND_NOTOPMOST, HWND_TOPMOST, ICONINFO,
    IsWindow, PostMessageW, RegisterClassExW, RegisterWindowMessageW, SMTO_ABORTIFHUNG,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SendMessageTimeoutW, SetWindowPos,
    WM_CONTEXTMENU, WM_COPYDATA, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN,
    WM_RBUTTONUP, WM_USER, WNDCLASSEXW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{GUID, w};

// Shell_NotifyIcon wire format. Handles are 32-bit here even on 64-bit Windows.
const NIM_ADD: u32 = 0;
const NIM_MODIFY: u32 = 1;
const NIM_DELETE: u32 = 2;
const NIM_SETVERSION: u32 = 4;
const NIF_MESSAGE: u32 = 0x1;
const NIF_ICON: u32 = 0x2;
const NIF_TIP: u32 = 0x4;
const NIF_STATE: u32 = 0x8;
const NIF_GUID: u32 = 0x20;
const NIS_HIDDEN: u32 = 0x1;
const NIN_SELECT: u32 = WM_USER;

#[repr(C)]
#[derive(Clone, Copy)]
struct NotifyIconData32 {
    cb_size: u32,
    hwnd: u32,
    uid: u32,
    flags: u32,
    callback: u32,
    hicon: u32,
    tip: [u16; 128],
    state: u32,
    state_mask: u32,
    info: [u16; 256],
    version: u32,
    info_title: [u16; 64],
    info_flags: u32,
    guid: GUID,
    balloon_icon: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ShellTrayData {
    signature: i32,
    message: u32,
    nid: NotifyIconData32,
}

struct Icon {
    hwnd: isize,
    uid: u32,
    guid: Option<GUID>,
    callback: u32,
    hicon: isize,
    tip: String,
    version: u32,
    hidden: bool,
    png: Option<String>,
}

impl Icon {
    fn key(&self) -> String {
        match self.guid {
            Some(g) => format!("{g:?}"),
            None => format!("{}:{}", self.hwnd, self.uid),
        }
    }
    /// Same icon across restarts (hwnds change): for remembering pinned icons.
    fn id(&self) -> String {
        match self.guid {
            Some(g) => format!("{g:?}"),
            None => {
                let exe = crate::apps::exe_path(HWND(self.hwnd as _)).unwrap_or_default();
                format!("{exe}:{}", self.uid)
            }
        }
    }
}

static ICONS: Mutex<Vec<Icon>> = Mutex::new(Vec::new());
static APP: OnceLock<AppHandle> = OnceLock::new();
static OURS: Mutex<isize> = Mutex::new(0);

/// Sign-extend a 32-bit handle from the wire format.
fn handle(v: u32) -> isize {
    v as i32 as isize
}

fn update(msg: u32, nid: &NotifyIconData32) -> bool {
    let guid = (nid.flags & NIF_GUID != 0 && nid.guid != GUID::zeroed()).then_some(nid.guid);
    let (hwnd, uid) = (handle(nid.hwnd), nid.uid);
    let mut icons = ICONS.lock().unwrap();
    let pos = icons.iter().position(|i| match guid {
        Some(g) => i.guid == Some(g),
        None => i.guid.is_none() && i.hwnd == hwnd && i.uid == uid,
    });

    match msg {
        NIM_DELETE => {
            if let Some(p) = pos {
                icons.remove(p);
            }
        }
        NIM_ADD | NIM_MODIFY | NIM_SETVERSION => {
            let i = match pos {
                Some(p) => &mut icons[p],
                None if msg == NIM_ADD => {
                    icons.push(Icon { hwnd, uid, guid, callback: 0, hicon: 0, tip: String::new(), version: 0, hidden: false, png: None });
                    icons.last_mut().unwrap()
                }
                None => return false,
            };
            if msg == NIM_SETVERSION {
                i.version = nid.version;
            }
            if nid.flags & NIF_MESSAGE != 0 {
                i.callback = nid.callback;
            }
            if nid.flags & NIF_ICON != 0 && handle(nid.hicon) != i.hicon {
                i.hicon = handle(nid.hicon);
                i.png = icon_png(HICON(i.hicon as _));
            }
            if nid.flags & NIF_TIP != 0 {
                let n = nid.tip.iter().position(|&c| c == 0).unwrap_or(nid.tip.len());
                i.tip = String::from_utf16_lossy(&nid.tip[..n]);
            }
            if nid.flags & NIF_STATE != 0 && nid.state_mask & NIS_HIDDEN != 0 {
                i.hidden = nid.state & NIS_HIDDEN != 0;
            }
        }
        _ => return false,
    }
    true
}

unsafe extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_COPYDATA {
        let cds = unsafe { &*(lp.0 as *const COPYDATASTRUCT) };
        // dwData 1 = Shell_NotifyIcon. Others (0 = SHAppBarMessage, 3 = icon position…)
        // are only Explorer's business; it gets all of them below.
        if cds.dwData == 1 && cds.cbData as usize >= 8 + 24 {
            let mut data: ShellTrayData = unsafe { std::mem::zeroed() };
            let n = (cds.cbData as usize).min(size_of::<ShellTrayData>());
            unsafe { std::ptr::copy_nonoverlapping(cds.lpData as *const u8, &mut data as *mut _ as *mut u8, n) };
            if update(data.message, &data.nid)
                && let Some(app) = APP.get()
            {
                _ = app.emit("tray", ());
            }
        }
        if let Some(explorer) = explorer_tray() {
            let mut result = 0usize;
            unsafe {
                SendMessageTimeoutW(explorer, msg, wp, lp, SMTO_ABORTIFHUNG, 2000, Some(&mut result));
            }
            return LRESULT(result as isize);
        }
        return LRESULT(1);
    }
    unsafe { DefWindowProcW(h, msg, wp, lp) }
}

/// Create our tray window and ask every app to (re)register its icons. Main thread only.
pub fn start(app: AppHandle) {
    _ = APP.set(app);
    unsafe {
        let inst = GetModuleHandleW(None).unwrap_or_default();
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: inst.into(),
            lpszClassName: w!("Shell_TrayWnd"),
            ..Default::default()
        };
        RegisterClassExW(&class);
        let Ok(h) = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            w!("Shell_TrayWnd"),
            w!(""),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(inst.into()),
            None,
        ) else {
            return;
        };
        *OURS.lock().unwrap() = h.0 as isize;
        let created = RegisterWindowMessageW(w!("TaskbarCreated"));
        _ = PostMessageW(Some(HWND_BROADCAST), created, WPARAM(0), LPARAM(0));
    }

    // Explorer keeps re-topmosting its own Shell_TrayWnd; stay in front of it so
    // FindWindow keeps finding ours.
    // ponytail: 1 s poll, fine since Explorer only does this on its own state changes.
    thread::spawn(|| {
        loop {
            let h = *OURS.lock().unwrap();
            if h == 0 {
                return;
            }
            unsafe {
                _ = SetWindowPos(HWND(h as _), Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
            thread::sleep(Duration::from_secs(1));
        }
    });
}

/// Run `f` with our tray window out of FindWindow's way. SHAppBarMessage also goes to the first
/// "Shell_TrayWnd" it finds, and through our forwarder Explorer mishandles appbar size/edge
/// changes (the reserved strip stops updating). Holding OURS pauses the re-topmost thread.
pub fn bypass<T>(f: impl FnOnce() -> T) -> T {
    let ours = OURS.lock().unwrap();
    if *ours == 0 {
        return f();
    }
    let h = HWND(*ours as _);
    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    unsafe {
        _ = SetWindowPos(h, Some(HWND_NOTOPMOST), 0, 0, 0, 0, flags);
        _ = SetWindowPos(h, Some(HWND_BOTTOM), 0, 0, 0, 0, flags);
    }
    let out = f();
    unsafe { _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, flags) };
    out
}

/// Hand the tray back to Explorer: drop our window and have apps re-register with it.
pub fn stop() {
    let h = std::mem::take(&mut *OURS.lock().unwrap());
    if h != 0 {
        unsafe {
            _ = DestroyWindow(HWND(h as _));
            let created = RegisterWindowMessageW(w!("TaskbarCreated"));
            _ = PostMessageW(Some(HWND_BROADCAST), created, WPARAM(0), LPARAM(0));
        }
    }
}

fn icon_png(icon: HICON) -> Option<String> {
    unsafe {
        let mut info = ICONINFO::default();
        GetIconInfo(icon, &mut info).ok()?;
        let color = bitmap_bgra(info.hbmColor);
        let mask = bitmap_bgra(info.hbmMask);
        _ = DeleteObject(HGDIOBJ(info.hbmColor.0));
        _ = DeleteObject(HGDIOBJ(info.hbmMask.0));
        let (w, h, mut px) = color?;
        // Old-style icons have no alpha: take transparency from the AND mask (white = see-through).
        let has_alpha = px.chunks(4).any(|p| p[3] != 0);
        for (i, p) in px.chunks_mut(4).enumerate() {
            p.swap(0, 2);
            if !has_alpha {
                let transparent = mask.as_ref().is_some_and(|(_, _, m)| m.get(i * 4).is_some_and(|&v| v != 0));
                p[3] = if transparent { 0 } else { 255 };
            }
        }
        png_url(w, h, &px)
    }
}

#[derive(Serialize)]
pub struct TrayItem {
    key: String,
    id: String,
    tip: String,
    icon: Option<String>,
}

#[tauri::command]
pub fn tray_icons() -> Vec<TrayItem> {
    let mut icons = ICONS.lock().unwrap();
    // Drop icons whose app died without NIM_DELETE.
    icons.retain(|i| unsafe { IsWindow(Some(HWND(i.hwnd as _))).as_bool() });
    icons
        .iter()
        .filter(|i| !i.hidden && i.png.is_some())
        .map(|i| TrayItem { key: i.key(), id: i.id(), tip: i.tip.clone(), icon: i.png.clone() })
        .collect()
}

/// Forward a click to the app that owns the icon, the way Explorer would.
#[tauri::command]
pub fn tray_click(key: String, button: String) {
    let icons = ICONS.lock().unwrap();
    let Some(i) = icons.iter().find(|i| i.key() == key) else { return };
    let hwnd = HWND(i.hwnd as _);
    let mut pt = POINT::default();
    unsafe {
        _ = GetCursorPos(&mut pt);
        // Let the app bring its own window/menu to the front.
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        _ = AllowSetForegroundWindow(pid);
    }
    // The dock never takes focus, so the allowance above is void (only the foreground process
    // may grant it). Without the foreground, an app's tray menu can't close when you click
    // elsewhere.
    force_foreground(hwnd);
    let send = |msg: u32| {
        let (w, l) = if i.version >= 4 {
            let xy = (pt.x as u16 as usize) | ((pt.y as u16 as usize) << 16);
            (xy, (msg as usize & 0xffff) | ((i.uid as usize & 0xffff) << 16))
        } else {
            (i.uid as usize, msg as usize)
        };
        unsafe { _ = PostMessageW(Some(hwnd), i.callback, WPARAM(w), LPARAM(l as isize)) };
    };
    match button.as_str() {
        "right" => {
            send(WM_RBUTTONDOWN);
            send(WM_RBUTTONUP);
            if i.version >= 4 {
                send(WM_CONTEXTMENU);
            }
        }
        // Same as a real double click on the taskbar: the second press arrives as DBLCLK.
        "double" => {
            send(WM_LBUTTONDBLCLK);
            send(WM_LBUTTONUP);
        }
        _ => {
            send(WM_LBUTTONDOWN);
            send(WM_LBUTTONUP);
            if i.version >= 4 {
                send(NIN_SELECT);
            }
        }
    }
}

/// SetForegroundWindow from a process that isn't in front: borrow the foreground thread's
/// input state for the call.
fn force_foreground(hwnd: HWND) {
    unsafe {
        let fg = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let me = GetCurrentThreadId();
        let attached = fg != me && AttachThreadInput(me, fg, true).as_bool();
        _ = SetForegroundWindow(hwnd);
        if attached {
            _ = AttachThreadInput(me, fg, false);
        }
    }
}

/// Close an app's open tray menu: menus close when they lose the foreground, and a click on
/// the (never-activating) dock doesn't take it from them. Hand it to the desktop instead.
#[tauri::command]
pub fn dismiss_menu() {
    if menu_open() {
        force_foreground(unsafe { GetShellWindow() });
    }
}

/// Is a tray icon's context menu still up? Either a classic popup menu (#32768) or a menu the
/// app draws itself (Steam's comes from another process, steamwebhelper): a topmost, non-app
/// window in front. Picking an item or clicking elsewhere moves the foreground away from it.
#[tauri::command]
pub fn menu_open() -> bool {
    unsafe {
        if FindWindowW(w!("#32768"), None).is_ok_and(|h| IsWindowVisible(h).as_bool()) {
            return true;
        }
        let fg = GetForegroundWindow();
        let ex = GetWindowLongPtrW(fg, GWL_EXSTYLE) as u32;
        ex & WS_EX_TOPMOST.0 != 0 && !crate::apps::is_app_window(fg)
    }
}
