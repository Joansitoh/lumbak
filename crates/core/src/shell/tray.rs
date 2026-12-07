//! System tray icons without Explorer's taskbar.
//!
//! `Shell_NotifyIcon` finds the tray with `FindWindow("Shell_TrayWnd")` and sends it a
//! WM_COPYDATA. We register a topmost window of that class so apps talk to us first, keep our
//! own copy of their icons, and forward every message to Explorer's real tray so it stays in
//! sync (and nothing is lost if lumbak quits or crashes). Same trick as RetroBar/ManagedShell.

use crate::shell::apps::bitmap_bgra;
use crate::shell::taskbar::explorer_tray;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Arc, Mutex};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{DeleteObject, GetMonitorInfoW, HGDIOBJ, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, CreateWindowExW, GetShellWindow, FindWindowW, GetForegroundWindow, IsWindowVisible,
    SetForegroundWindow, GetWindowLongPtrW, GWL_EXSTYLE, DefWindowProcW, DestroyWindow, GetCursorPos,
    GetIconInfo, GetWindowThreadProcessId, HICON, HWND_BOTTOM, HWND_BROADCAST, HWND_NOTOPMOST, HWND_TOPMOST, ICONINFO,
    IsWindow, PostMessageW, RegisterClassExW, RegisterWindowMessageW, SMTO_ABORTIFHUNG,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WS_CHILD, WS_VISIBLE, SendMessageTimeoutW, SetWindowPos,
    WM_CONTEXTMENU, WM_COPYDATA, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN,
    WM_RBUTTONUP, WM_USER, WNDCLASSEXW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, EVENT_OBJECT_REORDER, WINEVENT_OUTOFCONTEXT, HWND_MESSAGE, SetParent,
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

/// What `Shell_NotifyIconGetRect` sends (WM_COPYDATA, dwData 3): which icon, and what it wants
/// back as the result's low / high words: 1 its top left, 2 its width and height. shell32 asks 2
/// first (0 = no such icon) and adds it to 1 for the rect's right / bottom (seen in its code).
#[repr(C)]
#[derive(Clone, Copy)]
struct IconIdentifier {
    magic: u32,
    message: u32,
    cb_size: u32,
    padding: u32,
    hwnd: u32,
    uid: u32,
    guid: GUID,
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
    /// Straight RGBA, as decoded from the HICON.
    rgba: Option<Rgba>,
    /// Where the dock showed it when it was last clicked (screen px): what `Shell_NotifyIconGetRect` answers.
    rect: Option<RECT>,
}

#[derive(Clone)]
pub struct Rgba {
    pub w: u32,
    pub h: u32,
    pub px: Arc<Vec<u8>>,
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
                let exe = crate::shell::apps::exe_path(HWND(self.hwnd as _)).unwrap_or_default();
                format!("{}:{}", crate::shell::apps::canonical_app(&exe), self.uid)
            }
        }
    }
}

static ICONS: Mutex<Vec<Icon>> = Mutex::new(Vec::new());
static OURS: Mutex<isize> = Mutex::new(0);
/// Our `TrayNotifyWnd` (child of our Shell_TrayWnd): apps find the tray's rect through it.
static NOTIFY: AtomicIsize = AtomicIsize::new(0);
static HOOK: AtomicIsize = AtomicIsize::new(0);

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
        NIM_DELETE => match pos {
            Some(p) => {
                icons.remove(p);
            }
            None => return false,
        },
        NIM_ADD | NIM_MODIFY | NIM_SETVERSION => {
            let i = match pos {
                Some(p) => &mut icons[p],
                // A modify with its picture for one we never saw added counts as the add: its
                // NIM_ADD can miss us (sent while `bypass` had our window out of the way, or while
                // the dock was busy past Shell_NotifyIcon's timeout), and apps like qBittorrent (Qt)
                // then only ever modify it (its tooltip, every few seconds): it never showed.
                None if msg == NIM_ADD || (msg == NIM_MODIFY && nid.flags & NIF_ICON != 0 && nid.hicon != 0) => {
                    icons.push(Icon { hwnd, uid, guid, callback: 0, hicon: 0, tip: String::new(), version: 0, hidden: false, rgba: None, rect: None });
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
            if nid.flags & NIF_ICON != 0 {
                // Read every time, not only for a new handle: an app that destroys its icon and
                // makes the next one can get the same handle back (the old picture stayed). The
                // same pixels keep the old ones: nothing to redraw.
                i.hicon = handle(nid.hicon);
                match icon_rgba(HICON(i.hicon as _)) {
                    Some(new) if i.rgba.as_ref().is_some_and(|o| o.w == new.w && o.h == new.h && o.px == new.px) => {}
                    Some(new) => i.rgba = Some(new),
                    // Unreadable (gone by the time we read it, or none): the last picture stays
                    // rather than the icon vanishing from the dock; `visible` tries again while
                    // it has none.
                    None => {}
                }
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
        // dwData 3 = Shell_NotifyIconGetRect: apps (FortiClient, Electron's tray...) place their
        // menu by it. Explorer would answer with where its own hidden taskbar has the icon, far
        // from the dock: answer with where the dock showed it.
        if cds.dwData == 3 && cds.cbData as usize >= size_of::<IconIdentifier>() {
            let id = unsafe { std::ptr::read_unaligned(cds.lpData as *const IconIdentifier) };
            if let Some(r) = icon_rect(&id) {
                // Not the bottom right corner for 2: FortiClient opened its menu at the icon's
                // `right`, which then came out twice as far from the screen's left: at its edge.
                let (x, y) = if id.message == 2 { (r.right - r.left, r.bottom - r.top) } else { (r.left, r.top) };
                return LRESULT(((x as u16 as u32) | ((y as u16 as u32) << 16)) as i32 as isize);
            }
        }
        // dwData 1 = Shell_NotifyIcon. The rest (0 = SHAppBarMessage, 3 for an icon we never
        // showed…) is only Explorer's business; it gets all of them below.
        // What the app is told for an icon message we keep (None: Explorer's answer).
        let mut ours = None;
        if cds.dwData == 1 && cds.cbData as usize >= 8 + 24 {
            let mut data: ShellTrayData = unsafe { std::mem::zeroed() };
            let n = (cds.cbData as usize).min(size_of::<ShellTrayData>());
            unsafe { std::ptr::copy_nonoverlapping(cds.lpData as *const u8, &mut data as *mut _ as *mut u8, n) };
            let applied = update(data.message, &data.nid);
            if applied {
                crate::bus::emit(crate::bus::Event::Tray);
            }
            if matches!(data.message, NIM_ADD | NIM_MODIFY | NIM_DELETE | NIM_SETVERSION) {
                ours = Some(applied);
            }
        }
        if let Some(explorer) = explorer_tray() {
            let mut result = 0usize;
            unsafe {
                SendMessageTimeoutW(explorer, msg, wp, lp, SMTO_ABORTIFHUNG, 2000, Some(&mut result));
            }
            // The icons are ours: the app hears whether we took it, not Explorer's answer. Its
            // hidden tray can refuse every icon for a whole session (seen on Windows 11: every
            // NIM_ADD failed, even shell32's own); apps that check then add theirs again and again
            // (FortiClient made a new window and re-added its plain icon every second, so the dock
            // lost its "connected" picture and a click found a window already gone; GlobalProtect
            // retried every 5 s).
            return LRESULT(if ours == Some(true) { 1 } else { result as isize });
        }
        return LRESULT(ours.map_or(1, isize::from));
    }
    unsafe { DefWindowProcW(h, msg, wp, lp) }
}

/// The rect the dock last showed the icon at, for `Shell_NotifyIconGetRect`.
fn icon_rect(id: &IconIdentifier) -> Option<RECT> {
    let guid = (id.guid != GUID::zeroed()).then_some(id.guid);
    let icons = ICONS.lock().ok()?;
    let i = icons.iter().find(|i| match guid {
        Some(g) => i.guid == Some(g),
        None => i.guid.is_none() && i.hwnd == handle(id.hwnd) && i.uid == id.uid,
    })?;
    i.rect
}

/// Create our tray window and ask every app to (re)register its icons. Main thread only
/// (a thread with a message loop: our window lives on it).
pub fn start() {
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
        // Apps that place their menu by the taskbar / tray (FindWindow Shell_TrayWnd, then its
        // TrayNotifyWnd, GetWindowRect) got an empty rect from us: menu in a screen corner.
        let child = WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(wndproc), hInstance: inst.into(), lpszClassName: w!("TrayNotifyWnd"), ..Default::default() };
        RegisterClassExW(&child);
        if let Ok(c) = CreateWindowExW(Default::default(), w!("TrayNotifyWnd"), w!(""), WS_CHILD | WS_VISIBLE, 0, 0, 0, 0, Some(h), None, Some(inst.into()), None) {
            NOTIFY.store(c.0 as isize, Ordering::Relaxed);
        }
        crate::shell::taskband::start(h);
        let created = RegisterWindowMessageW(w!("TaskbarCreated"));
        _ = PostMessageW(Some(HWND_BROADCAST), created, WPARAM(0), LPARAM(0));
    }

    // Explorer re-topmosts its own Shell_TrayWnd now and then; stay in front of it so FindWindow
    // keeps finding ours. Z-order changes fire EVENT_OBJECT_REORDER: no poll. Delivered through
    // this thread's message loop.
    // ponytail: any REORDER (also an app's list view) costs one FindWindow; filter by hwnd if it shows.
    unsafe extern "system" fn on_reorder(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {
        raise();
    }
    let hook = unsafe { SetWinEventHook(EVENT_OBJECT_REORDER, EVENT_OBJECT_REORDER, None, Some(on_reorder), 0, 0, WINEVENT_OUTOFCONTEXT) };
    HOOK.store(hook.0 as isize, Ordering::Relaxed);
}

/// Put our tray window back in front of Explorer's if something got above it (also after Explorer
/// restarts). Nothing to do while `bypass` has it out of the way.
pub fn raise() {
    let Ok(ours) = OURS.try_lock() else { return };
    if *ours == 0 {
        return;
    }
    let h = HWND(*ours as _);
    unsafe {
        if FindWindowW(w!("Shell_TrayWnd"), None).is_ok_and(|f| f == h) {
            return;
        }
        _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

/// Run `f` with our tray window out of FindWindow's way. SHAppBarMessage also goes to the first
/// "Shell_TrayWnd" it finds, and through our forwarder Explorer mishandles appbar size/edge
/// changes (the reserved strip stops updating). Holding OURS pauses `raise`.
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
    let hook = HOOK.swap(0, Ordering::Relaxed);
    if hook != 0 {
        unsafe { _ = UnhookWinEvent(HWINEVENTHOOK(hook as _)) };
    }
    let h = std::mem::take(&mut *OURS.lock().unwrap());
    if h != 0 {
        crate::shell::taskband::stop(HWND(h as _)); // before the window goes (its property with it)
        unsafe {
            // From the thread that owns it. From any other (a panic elsewhere) DestroyWindow fails:
            // then make it unfindable (message-only windows are invisible to FindWindow) so the
            // apps that re-register below get Explorer's tray, not a dying one.
            if DestroyWindow(HWND(h as _)).is_err() {
                _ = SetParent(HWND(h as _), Some(HWND_MESSAGE));
            }
        }
        crate::shell::taskband::nudge(); // apps re-init their taskbar calls with Explorer's tray
        rebroadcast();
    }
}

/// Tell every app to register its icons again (with whoever owns the tray now). Also for a
/// frontend that crashed without `stop` (`--restore-taskbar`).
pub fn rebroadcast() {
    unsafe {
        let created = RegisterWindowMessageW(w!("TaskbarCreated"));
        _ = PostMessageW(Some(HWND_BROADCAST), created, WPARAM(0), LPARAM(0));
    }
}

pub(crate) fn icon_rgba(icon: HICON) -> Option<Rgba> {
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
        Some(Rgba { w, h, px: Arc::new(px) })
    }
}

/// Live, visible icons: drops the ones whose app died without NIM_DELETE.
fn visible(icons: &mut Vec<Icon>) -> impl Iterator<Item = &mut Icon> {
    icons.retain(|i| unsafe { IsWindow(Some(HWND(i.hwnd as _))).as_bool() });
    // One whose picture couldn't be read when it came: read again (cheap, and only for those).
    for i in icons.iter_mut().filter(|i| i.rgba.is_none() && i.hicon != 0) {
        i.rgba = icon_rgba(HICON(i.hicon as _));
    }
    icons.iter_mut().filter(|i| !i.hidden && i.rgba.is_some())
}

/// A visible icon as raw pixels.
pub struct RawItem {
    pub key: String,
    pub id: String,
    pub tip: String,
    pub icon: Rgba,
}

pub fn tray_raw() -> Vec<RawItem> {
    let mut icons = ICONS.lock().unwrap();
    visible(&mut icons).filter_map(|i| Some(RawItem { key: i.key(), id: i.id(), tip: i.tip.clone(), icon: i.rgba.clone()? })).collect()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Click {
    Left,
    Right,
    /// The second press of a double click.
    Double,
}

/// Forward a click to the app that owns the icon, the way Explorer would. `at`: the icon's box on
/// screen (physical px), which apps that ask `Shell_NotifyIconGetRect` get (None: around the pointer).
pub fn tray_click(key: &str, button: Click, at: Option<RECT>) {
    let mut pt = POINT::default();
    unsafe { _ = GetCursorPos(&mut pt) };
    // Copied out, the lock let go: the app may ask for the rect (our window, on the main thread) meanwhile.
    let (hwnd, version, uid, callback) = {
        let mut icons = ICONS.lock().unwrap();
        let Some(i) = icons.iter_mut().find(|i| i.key() == key) else { return };
        i.rect = Some(at.unwrap_or(RECT { left: pt.x - 12, top: pt.y - 12, right: pt.x + 12, bottom: pt.y + 12 }));
        (HWND(i.hwnd as _), i.version, i.uid, i.callback)
    };
    unsafe {
        // Let the app bring its own window/menu to the front.
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        _ = AllowSetForegroundWindow(pid);
    }
    place_near(pt);
    // The dock never takes focus, so the allowance above is void (only the foreground process
    // may grant it). Without the foreground, an app's tray menu can't close when you click
    // elsewhere.
    force_foreground(hwnd);
    let xy = (pt.x as u16 as usize) | ((pt.y as u16 as usize) << 16);
    let send = |msg: u32| {
        let (w, l) = if version >= 4 {
            (xy, (msg as usize & 0xffff) | ((uid as usize & 0xffff) << 16))
        } else if msg == WM_CONTEXTMENU {
            // Old icons too: Epic (version 0) opens its menu on this, at the point in wParam
            // (with the uid there it opened at the screen's top left). Tried by hand.
            (xy, msg as usize)
        } else {
            (uid as usize, msg as usize)
        };
        unsafe { _ = PostMessageW(Some(hwnd), callback, WPARAM(w), LPARAM(l as isize)) };
    };
    match button {
        Click::Right => {
            send(WM_RBUTTONDOWN);
            send(WM_RBUTTONUP);
            send(WM_CONTEXTMENU);
        }
        // Same as a real double click on the taskbar: the second press arrives as DBLCLK.
        Click::Double => {
            send(WM_LBUTTONDBLCLK);
            send(WM_LBUTTONUP);
        }
        Click::Left => {
            send(WM_LBUTTONDOWN);
            send(WM_LBUTTONUP);
            if version >= 4 {
                send(NIN_SELECT);
            }
        }
    }
}

/// Give our Shell_TrayWnd a believable rect for a click at `pt`: a strip across that monitor
/// as tall as a taskbar, around the pointer, and its TrayNotifyWnd as the icon under it.
fn place_near(pt: POINT) {
    let (h, c) = (*OURS.lock().unwrap(), NOTIFY.load(Ordering::Relaxed));
    if h == 0 {
        return;
    }
    unsafe {
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST), &mut mi).as_bool() {
            return;
        }
        let m = mi.rcMonitor;
        let top = (pt.y - 24).clamp(m.top, (m.bottom - 48).max(m.top));
        let _ = SetWindowPos(HWND(h as _), None, m.left, top, m.right - m.left, 48, SWP_NOZORDER | SWP_NOACTIVATE);
        if c != 0 {
            let _ = SetWindowPos(HWND(c as _), None, (pt.x - 12 - m.left).max(0), pt.y - 12 - top, 24, 24, SWP_NOZORDER | SWP_NOACTIVATE);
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
pub fn dismiss_menu() {
    if menu_open() {
        force_foreground(unsafe { GetShellWindow() });
    }
}

/// Is a tray icon's context menu still up? Either a classic popup menu (#32768) or a menu the
/// app draws itself (Steam's comes from another process, steamwebhelper): a topmost, non-app
/// window in front. Picking an item or clicking elsewhere moves the foreground away from it.
pub fn menu_open() -> bool {
    unsafe {
        if FindWindowW(w!("#32768"), None).is_ok_and(|h| IsWindowVisible(h).as_bool()) {
            return true;
        }
        let fg = GetForegroundWindow();
        let ex = GetWindowLongPtrW(fg, GWL_EXSTYLE) as u32;
        ex & WS_EX_TOPMOST.0 != 0 && !crate::shell::apps::is_app_window(fg)
    }
}
