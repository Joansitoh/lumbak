//! What some of the quick settings switch: dark mode, keeping the PC awake, and the power mode. (The radios, the
//! sound's output and do not disturb have a file each.) Nothing here needs more rights than the user's own.
//!
//! What was asked for is read again after: if Windows didn't take it, it is no more said how it is, and its tile only
//! opens Windows' own page from then on.
use lumbak_core::quick::Mode;
use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::Win32::System::Power::{
    EFFECTIVE_POWER_MODE, EFFECTIVE_POWER_MODE_V1, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, GetSystemPowerStatus, PowerRegisterForEffectivePowerModeNotifications, SYSTEM_POWER_STATUS,
    SetThreadExecutionState,
};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_DWORD, RRF_RT_REG_DWORD, RegGetValueW, RegSetKeyValueW};
use windows::Win32::UI::WindowsAndMessaging::{HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE};
use windows::core::{GUID, PCSTR, PCWSTR, Result, s, w};

// ---- Dark mode

// Of the apps, and of Windows itself. Windows has no function for them: these two values are what its own page writes,
// and what apps are told to read. (v1 has switched them this way since its first version.)
const THEME: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
const LIGHT: [PCWSTR; 2] = [w!("AppsUseLightTheme"), w!("SystemUsesLightTheme")];
static NO_DARK: AtomicBool = AtomicBool::new(false);

/// Apps and Windows are both dark. None: it isn't written, or couldn't be changed.
pub fn dark() -> Option<bool> {
    if NO_DARK.load(Relaxed) {
        return None;
    }
    let light = LIGHT.map(|name| {
        let (mut value, mut size) = (1u32, size_of::<u32>() as u32);
        let read = unsafe { RegGetValueW(HKEY_CURRENT_USER, THEME, name, RRF_RT_REG_DWORD, None, Some((&raw mut value).cast()), Some(&mut size)) };
        read.is_ok().then_some(value != 0)
    });
    Some(!light[0]? && !light[1]?)
}

/// Both dark, or both light; and every window is told. That waits for those that are slow: on a worker thread.
pub fn set_dark(on: bool) {
    if dark().is_none() {
        return;
    }
    let value = u32::from(!on);
    unsafe {
        for name in LIGHT {
            _ = RegSetKeyValueW(HKEY_CURRENT_USER, THEME, name, REG_DWORD.0, Some((&raw const value).cast()), size_of::<u32>() as u32);
        }
        let what = w!("ImmersiveColorSet");
        SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(what.as_ptr() as isize), SMTO_ABORTIFHUNG, 1000, None);
    }
    if dark() != Some(on) {
        NO_DARK.store(true, Relaxed);
    }
}

// ---- Awake

static AWAKE: AtomicBool = AtomicBool::new(false);

pub fn awake() -> bool {
    AWAKE.load(Relaxed)
}

/// Neither the screen nor the PC goes to sleep by itself while this is on. It lasts as long as the thread that asks, so
/// only the loop's may.
pub fn keep_awake(on: bool) {
    let what = if on { ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED } else { ES_CONTINUOUS };
    if unsafe { SetThreadExecutionState(what) }.0 != 0 {
        AWAKE.store(on, Relaxed);
    }
}

// ---- The power mode

type Get = unsafe extern "system" fn(*mut GUID) -> u32;
type Set = unsafe extern "system" fn(*const GUID) -> u32;

/// Windows 11's two pairs of functions, plugged in and on the battery. They are looked for by name: Windows 10 has none,
/// and lumbak has to start there.
#[derive(Clone, Copy)]
struct Functions {
    plugged: Option<(Get, Set)>,
    battery: Option<(Get, Set)>,
}

fn functions() -> Functions {
    static FOUND: OnceLock<Functions> = OnceLock::new();
    *FOUND.get_or_init(|| unsafe {
        let none = Functions { plugged: None, battery: None };
        let Ok(module) = LoadLibraryExW(w!("powrprof.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) else { return none };
        let pair = |get: PCSTR, set: PCSTR| {
            let (get, set) = (GetProcAddress(module, get)?, GetProcAddress(module, set)?);
            // SAFETY: both are declared so in powrprof.h: one GUID by its address, and an error code back.
            Some((std::mem::transmute::<unsafe extern "system" fn() -> isize, Get>(get), std::mem::transmute::<unsafe extern "system" fn() -> isize, Set>(set)))
        };
        Functions {
            plugged: pair(s!("PowerGetUserConfiguredACPowerMode"), s!("PowerSetUserConfiguredACPowerMode")),
            battery: pair(s!("PowerGetUserConfiguredDCPowerMode"), s!("PowerSetUserConfiguredDCPowerMode")),
        }
    })
}

fn now() -> Option<(Get, Set)> {
    let mut status = SYSTEM_POWER_STATUS::default();
    let battery = unsafe { GetSystemPowerStatus(&mut status) }.is_ok() && status.ACLineStatus == 0;
    if battery { functions().battery } else { functions().plugged }
}

fn guid(mode: Mode) -> GUID {
    GUID::from_u128(match mode {
        Mode::Efficiency => 0x961cc777_2547_4f9d_8174_7d86181b8a7a,
        Mode::Balanced => 0,
        Mode::Performance => 0xded574b5_45a0_4f42_8737_46345c09c238,
    })
}

static NO_MODE: AtomicBool = AtomicBool::new(false);

/// The power mode the user has chosen, for how the PC is fed now. None: Windows has no such thing, or didn't take one.
pub fn mode() -> Option<Mode> {
    let (get, _) = now().filter(|_| !NO_MODE.load(Relaxed))?;
    let mut is = GUID::zeroed();
    if unsafe { get(&mut is) } != 0 {
        return None;
    }
    Mode::ALL.into_iter().find(|mode| guid(*mode) == is)
}

pub fn set_mode(to: Mode) {
    let Some((_, set)) = now() else { return };
    if unsafe { set(&guid(to)) } != 0 || mode() != Some(to) {
        NO_MODE.store(true, Relaxed);
    }
}

/// Call `changed` when the PC goes to another mode, whoever changes it. It runs on a thread of Windows' and must only
/// post a message.
// ponytail: what is told is the mode the PC works in, and while energy saver holds that, a change of the user's isn't. The
// panel reads it when it opens in any case.
pub fn watch(changed: fn()) -> Result<()> {
    static CHANGED: OnceLock<fn()> = OnceLock::new();
    static LAST: AtomicI32 = AtomicI32::new(-1);
    unsafe extern "system" fn told(mode: EFFECTIVE_POWER_MODE, _: *const c_void) {
        // (The first is how it is now, on registering.)
        if ![-1, mode.0].contains(&LAST.swap(mode.0, Relaxed))
            && let Some(changed) = CHANGED.get()
        {
            changed();
        }
    }
    _ = CHANGED.set(changed);
    let mut registration = std::ptr::null_mut();
    unsafe { PowerRegisterForEffectivePowerModeNotifications(EFFECTIVE_POWER_MODE_V1, Some(told), None, &mut registration) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only read: nothing of this PC's is switched by a test.
    #[test]
    fn what_there_is_can_be_read() {
        println!("dark {:?}, mode {:?}, plugged {}, battery {}", dark(), mode(), functions().plugged.is_some(), functions().battery.is_some());
        assert!(!awake());
        assert_eq!(dark(), dark());
    }

    #[test]
    fn it_can_be_heard() {
        assert!(watch(|| ()).is_ok());
    }
}
