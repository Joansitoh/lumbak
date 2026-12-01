//! Quick switches the dock flips: the microphone and speaker mutes, keep awake, dark mode, the
//! Wi-Fi and Bluetooth radios and the desktop icons (the bar's menu, the tray's icons and clicks,
//! the network widget's Wi-Fi button). Only switches Windows has a stable way to flip (no
//! undocumented state: night light and Do not disturb are left out on purpose; sources::notifications
//! only reads Do not disturb).
//! Reads and writes block (COM audio, WinRT radios, a broadcast): call them from a worker thread,
//! except [`dark`] and [`desktop_hidden`] (cheap reads, fine on the UI thread) and [`keep_awake`],
//! which belongs on a thread that lives as long as it should hold.
use crate::media::volume::{self, Target};
use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Power::{ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_DWORD, RRF_RT_REG_DWORD, RegGetValueW, RegSetKeyValueW};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, FindWindowW, HWND_BROADCAST, IsWindowVisible, PostMessageW, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_COMMAND, WM_SETTINGCHANGE,
};
use windows::core::w;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Toggle {
    /// The default microphone muted.
    Mic,
    /// The default output muted.
    Mute,
    /// The PC (and the screen) kept from sleeping.
    Awake,
    /// Windows and apps in dark mode.
    Dark,
    Wifi,
    Bluetooth,
    /// The desktop's icons hidden (as its "View > Show desktop icons").
    Desktop,
}

impl Toggle {
    pub const ALL: [Toggle; 7] = [Toggle::Mic, Toggle::Mute, Toggle::Awake, Toggle::Dark, Toggle::Wifi, Toggle::Bluetooth, Toggle::Desktop];

    /// Its short name ([`Toggle::from_id`] reads it back), for logs.
    pub fn id(self) -> &'static str {
        match self {
            Toggle::Mic => "mic",
            Toggle::Mute => "mute",
            Toggle::Awake => "awake",
            Toggle::Dark => "dark",
            Toggle::Wifi => "wifi",
            Toggle::Bluetooth => "bluetooth",
            Toggle::Desktop => "desktop",
        }
    }

    pub fn from_id(id: &str) -> Option<Toggle> {
        Toggle::ALL.into_iter().find(|t| t.id() == id)
    }
}

/// Each toggle's state: Some(on), None when this PC lacks it (no microphone, no Bluetooth radio)
/// or it couldn't be read. "On" is what the toggle turns on: muted for Mic / Mute, icons hidden
/// for Desktop. Awake isn't here: whoever calls [`keep_awake`] knows it.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct States {
    pub mic: Option<bool>,
    pub mute: Option<bool>,
    pub dark: Option<bool>,
    pub wifi: Option<bool>,
    pub bluetooth: Option<bool>,
    pub desktop: Option<bool>,
}

impl States {
    pub fn get(&self, t: Toggle) -> Option<bool> {
        match t {
            Toggle::Mic => self.mic,
            Toggle::Mute => self.mute,
            Toggle::Dark => self.dark,
            Toggle::Wifi => self.wifi,
            Toggle::Bluetooth => self.bluetooth,
            Toggle::Desktop => self.desktop,
            Toggle::Awake => None,
        }
    }

    /// What a successful `toggle_set` leaves, before the next read confirms it.
    pub fn set(&mut self, t: Toggle, on: bool) {
        let slot = match t {
            Toggle::Mic => &mut self.mic,
            Toggle::Mute => &mut self.mute,
            Toggle::Dark => &mut self.dark,
            Toggle::Wifi => &mut self.wifi,
            Toggle::Bluetooth => &mut self.bluetooth,
            Toggle::Desktop => &mut self.desktop,
            Toggle::Awake => return,
        };
        if slot.is_some() {
            *slot = Some(on);
        }
    }
}

/// Every state at once. Blocks (audio endpoints, the radios): a worker thread.
pub fn toggles_state() -> States {
    let sound = volume::sound_state(false);
    let (wifi, bluetooth) = radios();
    States { mic: sound.as_ref().and_then(|s| s.mic_muted), mute: sound.as_ref().map(|s| s.muted), dark: dark(), wifi, bluetooth, desktop: desktop_hidden() }
}

/// The Wi-Fi radio alone (no audio): on, off, or None without one. Blocks (WinRT): a worker thread.
pub fn wifi_radio() -> Option<bool> {
    radios().0
}

/// The Bluetooth radio alone: on, off, or None without one (the tray's Bluetooth icon hides then).
/// Blocks (WinRT): a worker thread.
pub fn bluetooth_radio() -> Option<bool> {
    radios().1
}

/// Turn `t` on or off. Blocks: a worker thread (Awake: see [`keep_awake`], not this).
pub fn toggle_set(t: Toggle, on: bool) -> Result<(), String> {
    match t {
        Toggle::Mic => volume::sound_set(Target::Mic, None, None, Some(on)),
        Toggle::Mute => volume::sound_set(Target::Output, None, None, Some(on)),
        Toggle::Dark => set_dark(on)?,
        Toggle::Wifi => set_radio(RadioKind::WiFi, on)?,
        Toggle::Bluetooth => set_radio(RadioKind::Bluetooth, on)?,
        Toggle::Desktop => set_desktop_hidden(on)?,
        Toggle::Awake => return Err("keep_awake runs on the caller's thread".into()),
    }
    Ok(())
}

/// Keep the PC awake (`screen`: the display too) while on, as PowerToys Awake does. The request
/// belongs to the calling thread and ends with it: call it from the UI thread, which lives as long
/// as the dock.
pub fn keep_awake(on: bool, screen: bool) {
    let flags = if !on {
        ES_CONTINUOUS
    } else if screen {
        ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED
    } else {
        ES_CONTINUOUS | ES_SYSTEM_REQUIRED
    };
    unsafe { SetThreadExecutionState(flags) };
}

/* ---------------- radios ---------------- */

pub(crate) fn radio_list() -> Vec<Radio> {
    let Ok(list) = Radio::GetRadiosAsync().and_then(|a| a.join()) else { return Vec::new() };
    (0..list.Size().unwrap_or(0)).filter_map(|i| list.GetAt(i).ok()).collect()
}

/// (Wi-Fi, Bluetooth): on if any radio of that kind is on, None without one.
fn radios() -> (Option<bool>, Option<bool>) {
    let (mut wifi, mut bt) = (None, None);
    for r in radio_list() {
        let on = r.State().is_ok_and(|s| s == RadioState::On);
        let slot = match r.Kind() {
            Ok(k) if k == RadioKind::WiFi => &mut wifi,
            Ok(k) if k == RadioKind::Bluetooth => &mut bt,
            _ => continue,
        };
        *slot = Some(on || *slot == Some(true));
    }
    (wifi, bt)
}

fn set_radio(kind: RadioKind, on: bool) -> Result<(), String> {
    let access = Radio::RequestAccessAsync().and_then(|a| a.join()).map_err(|e| e.message())?;
    if access != RadioAccessStatus::Allowed {
        return Err("Windows didn't allow changing the radio".into());
    }
    let state = if on { RadioState::On } else { RadioState::Off };
    let mut found = false;
    for r in radio_list().into_iter().filter(|r| r.Kind().is_ok_and(|k| k == kind)) {
        found = true;
        r.SetStateAsync(state).and_then(|a| a.join()).map_err(|e| e.message())?;
    }
    if found { Ok(()) } else { Err("No such radio".into()) }
}

/* ---------------- dark mode ---------------- */

const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

fn reg_dword(key: &str, name: &str) -> Option<u32> {
    let (mut v, mut size) = (0u32, 4u32);
    let (key, name) = (windows::core::HSTRING::from(key), windows::core::HSTRING::from(name));
    unsafe { RegGetValueW(HKEY_CURRENT_USER, &key, &name, RRF_RT_REG_DWORD, None, Some((&raw mut v).cast()), Some(&mut size)).ok().ok()? };
    Some(v)
}

fn set_reg_dword(key: &str, name: &str, v: u32) -> Result<(), String> {
    let (key, name) = (windows::core::HSTRING::from(key), windows::core::HSTRING::from(name));
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &key, &name, REG_DWORD.0, Some((&raw const v).cast()), 4).ok().map_err(|e| e.message()) }
}

/// Dark when apps are (AppsUseLightTheme 0), as Settings' "Choose your mode" shows it. A registry
/// read: fine on the UI thread.
pub fn dark() -> Option<bool> {
    reg_dword(PERSONALIZE, "AppsUseLightTheme").map(|v| v == 0)
}

/// Apps and Windows both, then the broadcast Settings sends so open windows repaint.
fn set_dark(on: bool) -> Result<(), String> {
    let light = u32::from(!on);
    set_reg_dword(PERSONALIZE, "AppsUseLightTheme", light)?;
    set_reg_dword(PERSONALIZE, "SystemUsesLightTheme", light)?;
    unsafe {
        SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(w!("ImmersiveColorSet").as_ptr() as isize), SMTO_ABORTIFHUNG, 1000, None);
    }
    Ok(())
}

/* ---------------- desktop icons ---------------- */

/// The desktop's view (SHELLDLL_DefView): under Progman, or under a WorkerW once a slideshow
/// wallpaper has run.
fn desktop_view() -> Option<windows::Win32::Foundation::HWND> {
    unsafe {
        if let Ok(p) = FindWindowW(w!("Progman"), None)
            && let Ok(v) = FindWindowExW(Some(p), None, w!("SHELLDLL_DefView"), None)
        {
            return Some(v);
        }
        let mut after = None;
        while let Ok(wk) = FindWindowExW(None, after, w!("WorkerW"), None) {
            if let Ok(v) = FindWindowExW(Some(wk), None, w!("SHELLDLL_DefView"), None) {
                return Some(v);
            }
            after = Some(wk);
        }
        None
    }
}

/// The desktop's icons are hidden (None: no desktop window). Two window lookups: fine on the UI thread.
pub fn desktop_hidden() -> Option<bool> {
    let view = desktop_view()?;
    let list = unsafe { FindWindowExW(Some(view), None, w!("SysListView32"), None) }.ok()?;
    Some(!unsafe { IsWindowVisible(list) }.as_bool())
}

/// The desktop menu's "Show desktop icons" command (0x7402) flips them; only sent when it changes something.
fn set_desktop_hidden(on: bool) -> Result<(), String> {
    if desktop_hidden() == Some(on) {
        return Ok(());
    }
    let view = desktop_view().ok_or("No desktop window")?;
    unsafe { PostMessageW(Some(view), WM_COMMAND, WPARAM(0x7402), LPARAM(0)) }.map_err(|e| e.message())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_trip() {
        for t in Toggle::ALL {
            assert_eq!(Toggle::from_id(t.id()), Some(t));
        }
        assert_eq!(Toggle::from_id("nope"), None);
        let mut s = States { mic: Some(false), ..Default::default() };
        s.set(Toggle::Mic, true);
        s.set(Toggle::Wifi, true); // no Wi-Fi radio: stays unknown
        assert_eq!((s.get(Toggle::Mic), s.get(Toggle::Wifi)), (Some(true), None));
    }
}
