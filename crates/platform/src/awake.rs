//! Whether anybody can see the screen: it is on, and the session isn't locked. For what only runs to be
//! looked at.
use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed};
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, POWERBROADCAST_SETTING, PowerSettingRegisterNotification};
use windows::Win32::System::RemoteDesktop::{NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DEVICE_NOTIFY_CALLBACK, DefWindowProcW, HWND_MESSAGE, RegisterClassW, WM_WTSSESSION_CHANGE, WNDCLASSW, WTS_SESSION_LOCK, WTS_SESSION_UNLOCK,
};
use windows::core::{GUID, Result, w};

static LOCKED: AtomicBool = AtomicBool::new(false);
static DARK: AtomicBool = AtomicBool::new(false);
static CHANGED: OnceLock<fn()> = OnceLock::new();
/// The window that hears of the lock, and whether Windows said that it will tell it.
static WINDOW: AtomicIsize = AtomicIsize::new(0);
static HEARS: AtomicBool = AtomicBool::new(false);

/// Somebody can be looking. True until [`watch`] hears otherwise.
pub fn now() -> bool {
    !LOCKED.load(Relaxed) && !DARK.load(Relaxed)
}

/// Windows is locked, whatever the screen does.
pub fn locked() -> bool {
    LOCKED.load(Relaxed)
}

/// Windows tells of its lock. While it doesn't (as it starts it may not be ready to) it is asked again here, so [`locked`] can be
/// trusted from a yes on.
pub fn hears_locks() -> bool {
    HEARS.load(Relaxed) || {
        let window = WINDOW.load(Relaxed);
        let hears = window != 0 && unsafe { WTSRegisterSessionNotification(HWND(window as _), NOTIFY_FOR_THIS_SESSION) }.is_ok();
        HEARS.fetch_or(hears, Relaxed) || hears
    }
}

/// Call `changed` when [`now`] may say another thing. It may run on a thread of Windows' and must only post a
/// message. Call this on a thread that has a message loop for as long as the program lives: Windows tells of
/// the lock through a window, which is made here and never shows. An error: one of the two isn't told, and
/// counts as not happening.
pub fn watch(changed: fn()) -> Result<()> {
    _ = CHANGED.set(changed);
    let (screen, lock) = (watch_screen(), watch_lock());
    screen.and(lock)
}

fn set(what: &AtomicBool, to: bool) {
    if what.swap(to, Relaxed) != to
        && let Some(changed) = CHANGED.get()
    {
        changed();
    }
}

/// The monitors go off, or come back. Windows also says how they are now, on registering.
fn watch_screen() -> Result<()> {
    unsafe extern "system" fn told(_: *const c_void, _: u32, setting: *const c_void) -> u32 {
        // (Not aligned to be read whole. 0: off, 1: on, 2: dimmed.)
        if let Some(s) = unsafe { setting.cast::<POWERBROADCAST_SETTING>().as_ref() } {
            set(&DARK, s.Data[0] == 0);
        }
        0
    }
    const CONSOLE_DISPLAY_STATE: GUID = GUID::from_u128(0x6fe69556_704a_47a0_8f24_c28d936fda47);
    let to = Box::leak(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS { Callback: Some(told), Context: std::ptr::null_mut() }));
    let mut registration = std::ptr::null_mut();
    unsafe { PowerSettingRegisterNotification(&CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_CALLBACK, HANDLE(to as *mut _ as _), &mut registration) }.ok()
}

unsafe extern "system" fn hears(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match (msg, w.0 as u32) {
        (WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK) => set(&LOCKED, true),
        (WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK) => set(&LOCKED, false),
        _ => return unsafe { DefWindowProcW(h, msg, w, l) },
    }
    LRESULT(0)
}

fn watch_lock() -> Result<()> {
    unsafe {
        let (module, class) = (GetModuleHandleW(None)?, w!("lumbak2-awake"));
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(hears), hInstance: module.into(), lpszClassName: class, ..Default::default() });
        let h = CreateWindowExW(Default::default(), class, None, Default::default(), 0, 0, 0, 0, Some(HWND_MESSAGE), None, Some(module.into()), None)?;
        WINDOW.store(h.0 as isize, Relaxed);
    }
    if hears_locks() { Ok(()) } else { Err(windows::core::Error::from_thread()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU32;
    use windows::Win32::UI::WindowsAndMessaging::SendMessageW;

    /// The window made here is told of a lock and an unlock, as Windows would (nothing is locked).
    #[test]
    fn a_locked_session_is_not_looked_at() {
        static TOLD: AtomicU32 = AtomicU32::new(0);
        _ = CHANGED.set(|| _ = TOLD.fetch_add(1, Relaxed));
        assert!(!hears_locks(), "with no window nobody is told");
        watch_lock().unwrap();
        assert!(hears_locks());
        let h = unsafe { windows::Win32::UI::WindowsAndMessaging::FindWindowExW(Some(HWND_MESSAGE), None, w!("lumbak2-awake"), None) }.unwrap();
        let tell = |what: u32| unsafe { _ = SendMessageW(h, WM_WTSSESSION_CHANGE, Some(WPARAM(what as usize)), Some(LPARAM(0))) };
        assert!(now());
        tell(WTS_SESSION_LOCK);
        tell(WTS_SESSION_LOCK);
        assert!(!now());
        tell(WTS_SESSION_UNLOCK);
        assert!(now());
        assert_eq!(TOLD.load(Relaxed), 2, "told of changes only");
    }
}
