//! The Settings process (the Tauri app, `lumbak-settings.exe`) and the dock's own icon in the
//! notification area: left click opens Settings, right click a menu with Settings / Quit.
//!
//! Finding Settings: next to this exe (installed, or the same workspace profile in dev), else
//! the workspace's `target/{release,debug}/lumbak-settings.exe`. A debug
//! (or plain `cargo build --release`) Settings exe loads the Vite dev server: run `npm run dev`
//! first, or build a standalone one with `npm run tauri build -- --no-bundle`.
//!
//! The icon goes through `Shell_NotifyIcon` in both modes. With --dev-overlay that's Explorer's
//! tray. In shell mode `FindWindow("Shell_TrayWnd")` finds our own tray window (crates/core/src/shell/tray.rs, on
//! this same thread), so the call lands synchronously in our tray model like any app's icon (and
//! is forwarded to Explorer's hidden tray, as every icon is); clicks come back through
//! `tray_click` as the legacy callback messages. Add it after the tray started, and re-add on
//! `TaskbarCreated` (the tray starting, Explorer restarting).
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, w};

const EXE: &str = "lumbak-settings.exe";

/// Open Settings (on `section`: "look" | "dock" | "start" | "widgets" | "general"). Non-blocking: launches
/// `lumbak-settings --settings [section]` and forgets it; an open Settings window just comes to
/// the front (single instance on that side).
pub fn open_settings(section: Option<&str>) {
    open_settings_at(section, None);
}

/// Same, on one widget's page (`--settings widgets <id>`).
pub fn open_settings_at(section: Option<&str>, widget: Option<&str>) {
    let Some(exe) = settings_exe() else { return };
    // We usually got the last input (the click): pass the right to take the foreground on, or
    // the window would open behind everything (the dock never activates).
    unsafe { _ = AllowSetForegroundWindow(ASFW_ANY) };
    _ = Command::new(exe).arg("--settings").args(section).args(widget).spawn();
}

/// A widget's menu opened: load Settings' quick editor hidden now (a webview takes most of a second
/// to start), so "Configure widget…" shows it at once. Unused, it's gone again after a while
/// (Settings' lib.rs `QUICK_IDLE`). Not more than once in a few seconds.
pub fn warm_quick() {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap();
    if last.is_some_and(|t| t.elapsed() < Duration::from_secs(10)) {
        return;
    }
    if let Some(exe) = settings_exe() {
        *last = Some(Instant::now());
        _ = Command::new(exe).arg("--quick-warm").spawn();
    }
}

/// Settings' quick editor of widget `id` (`--quick <id> <x> <y> <w> <h>`, physical px): a small
/// window with only its options, beside the panel the dock holds open meanwhile. False: no
/// Settings to start. Types ported to the dock's own editor (popups/quick) don't come here.
pub fn open_quick(id: &str, r: RECT) -> bool {
    let Some(exe) = settings_exe() else { return false };
    unsafe { _ = AllowSetForegroundWindow(ASFW_ANY) };
    let at = [r.left, r.top, r.right - r.left, r.bottom - r.top].map(|v| v.to_string());
    Command::new(exe).arg("--quick").arg(id).args(at).spawn().is_ok()
}

pub fn settings_exe() -> Option<PathBuf> {
    let me = std::env::current_exe().ok()?;
    let dir = me.parent()?;
    let mut tries = vec![dir.join(EXE)];
    if let Some(target) = dir.parent() {
        tries.extend(["release", "debug"].map(|p| target.join(p).join(EXE)));
    }
    tries.into_iter().find(|p| p.exists())
}

const WM_ICON: u32 = WM_APP + 1;
const ID_SETTINGS: usize = 1;
const ID_QUIT: usize = 2;

/// The icon and its (hidden, top-level: message-only windows miss broadcasts) callback window.
/// Dropped before the tray is handed back to Explorer.
pub struct NotifyIcon(HWND);

impl NotifyIcon {
    pub fn add() -> Option<Self> {
        unsafe {
            let inst = GetModuleHandleW(None).ok()?;
            let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst.into(), lpszClassName: lumbak_core::shell::dock::CLASS, ..Default::default() };
            RegisterClassW(&wc);
            let h = CreateWindowExW(WS_EX_TOOLWINDOW, lumbak_core::shell::dock::CLASS, w!("lumbak"), WS_POPUP, 0, 0, 0, 0, None, None, Some(inst.into()), None).ok()?;
            _ = Shell_NotifyIconW(NIM_ADD, &data(h));
            Some(NotifyIcon(h))
        }
    }
}

impl Drop for NotifyIcon {
    fn drop(&mut self) {
        unsafe {
            _ = Shell_NotifyIconW(NIM_DELETE, &data(self.0));
            _ = DestroyWindow(self.0);
        }
    }
}

fn data(h: HWND) -> NOTIFYICONDATAW {
    let mut d = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: h,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_ICON,
        hIcon: HICON(*ICON.get_or_init(logo) as _),
        ..Default::default()
    };
    for (i, c) in "lumbak".encode_utf16().enumerate() {
        d.szTip[i] = c;
    }
    d
}

static ICON: OnceLock<isize> = OnceLock::new();

/// The lumbak logo at the small-icon size, from the app's .ico (all PNG entries): the smallest
/// entry at least that big (0 = 256 px).
fn logo() -> isize {
    const ICO: &[u8] = include_bytes!("../../settings/src-tauri/icons/icon.ico");
    let want = unsafe { GetSystemMetrics(SM_CXSMICON) }.max(16);
    let u16_at = |o: usize| u16::from_le_bytes([ICO[o], ICO[o + 1]]) as usize;
    let u32_at = |o: usize| u32::from_le_bytes([ICO[o], ICO[o + 1], ICO[o + 2], ICO[o + 3]]) as usize;
    let entries = (0..u16_at(4)).map(|i| 6 + 16 * i).map(|e| {
        let w = if ICO[e] == 0 { 256 } else { ICO[e] as i32 };
        (w, &ICO[u32_at(e + 12)..u32_at(e + 12) + u32_at(e + 8)])
    });
    let best = entries.clone().filter(|e| e.0 >= want).min_by_key(|e| e.0).or_else(|| entries.max_by_key(|e| e.0));
    let Some((_, bits)) = best else { return 0 };
    unsafe { CreateIconFromResourceEx(bits, true, 0x0003_0000, want, want, LR_DEFAULTCOLOR) }.map_or(0, |h| h.0 as isize)
}

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    static CREATED: OnceLock<u32> = OnceLock::new();
    let created = *CREATED.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) });
    match msg {
        // Legacy callback (no NIM_SETVERSION): lParam is the mouse message.
        WM_ICON => match lp.0 as u32 {
            WM_LBUTTONUP => open_settings(None),
            WM_RBUTTONUP => menu(h),
            _ => {}
        },
        m if m == created => unsafe { _ = Shell_NotifyIconW(NIM_ADD, &data(h)) },
        lumbak_core::shell::dock::WM_QUICK_CLOSED => crate::platform::push(h, crate::platform::Msg::QuickClosed),
        // "Quit lumbak" in Settings, `taskkill`: quit cleanly instead of losing just this window.
        WM_CLOSE => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
    LRESULT(0)
}

/// ponytail: a classic Win32 menu; its modal loop holds the dock's loop (no frames) while it's open.
fn menu(h: HWND) {
    unsafe {
        let Ok(m) = CreatePopupMenu() else { return };
        let t = crate::lang::tr(crate::lang::is_es(&lumbak_core::settings::get().lang));
        _ = AppendMenuW(m, MF_STRING, ID_SETTINGS, &HSTRING::from(t("Settings", "Ajustes")));
        _ = AppendMenuW(m, MF_STRING, ID_QUIT, &HSTRING::from(t("Quit lumbak", "Salir de lumbak")));
        let mut p = POINT::default();
        _ = GetCursorPos(&mut p);
        // Without the foreground the menu wouldn't close on a click elsewhere.
        _ = SetForegroundWindow(h);
        let cmd = TrackPopupMenuEx(m, (TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN).0, p.x, p.y, h, None);
        _ = PostMessageW(Some(h), WM_NULL, WPARAM(0), LPARAM(0));
        _ = DestroyMenu(m);
        match cmd.0 as usize {
            ID_SETTINGS => open_settings(None),
            ID_QUIT => PostQuitMessage(0),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn logo_loads() {
        assert_ne!(super::logo(), 0);
    }
}
