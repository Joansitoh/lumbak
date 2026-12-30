//! The Wi-Fi and Bluetooth radios: whether the PC has them, whether they are on, switching them, and word when they
//! change. From v1's `sources/toggles.rs` and `sources/bluetooth.rs`, over `Windows.Devices.Radios`.
//!
//! - **What a plain exe needs**: nothing in advance. The `radios` capability is for packaged apps. [`set`] asks Windows
//!   first (`RequestAccessAsync`), and is refused when the user turned off Settings > Privacy & security > Radios for
//!   apps, or by a policy. Reading and [`watch`] need no permission.
//! - **Architecture**: documented, a desktop program only sees the radios if it is built for the PC's own architecture.
//!   Otherwise the list comes back empty with no error, the same as a PC without radios: an x64 lumbak on an ARM64 PC
//!   would say there are none.
//! - **What blocks**: everything but the events, waiting on Windows' services: call it from a worker thread. Each
//!   says how long it took here, on a PC with neither radio; with them it will be more. The thread needs no COM, and may
//!   have it either way. Microsoft asks for `RequestAccessAsync` on the thread with the interface, for the question it
//!   may show; for a plain exe there was no question here, on any thread: "allowed" in under 1 ms.
//! - **Not tried yet**: this was written on a PC with neither radio, so no radio was read, switched or heard changing.
//! - **Airplane mode** isn't told apart: Windows has no documented way to read it. [`State::Disabled`] is documented for
//!   a hardware switch, the firmware or a policy.

use lumbak_core::line_up::LineUp;
use crate::status::com;
use std::sync::{Mutex, OnceLock};
use windows::Devices::Bluetooth::{BluetoothConnectionStatus, BluetoothDevice, BluetoothLEDevice};
use windows::Devices::Enumeration::{DeviceInformation, DeviceInformationUpdate, DeviceWatcher};
use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};
use windows::Foundation::TypedEventHandler;
use windows::core::{HSTRING, Ref, Result};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Wifi,
    Bluetooth,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    On,
    /// [`set`] can turn it on.
    Off,
    /// Off and out of our hands: a hardware switch, the firmware, a policy, or a radio in a bad state.
    Disabled,
}

/// None: the PC has no such radio.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Radios {
    pub wifi: Option<State>,
    pub bluetooth: Option<State>,
}

/// Both radios now. Blocks: 6 to 8 ms the first time in the process, then under 1.
pub fn now() -> Radios {
    let seen: Vec<_> = list().iter().filter_map(|r| Some((r.Kind().ok()?, r.State().unwrap_or(RadioState::Unknown)))).collect();
    Radios { wifi: state_of(&seen, Kind::Wifi), bluetooth: state_of(&seen, Kind::Bluetooth) }
}

/// Turn every radio of that kind on or off. False: Windows refused, or there is none. True is only "accepted": the
/// radio changes a moment later, and a hardware switch may still win, so show what [`now`] says when [`watch`] tells.
///
/// Blocks until Windows answers, and the first time it may be asking the user.
pub fn set(kind: Kind, on: bool) -> bool {
    set_while(kind, on, || true)
}

pub(crate) fn set_while(kind: Kind, on: bool, live: impl Fn() -> bool) -> bool {
    com();
    let allowed = |s: Result<RadioAccessStatus>| s.is_ok_and(|s| s == RadioAccessStatus::Allowed);
    if !allowed(Radio::RequestAccessAsync().and_then(|a| a.join())) {
        return false;
    }
    let to = if on { RadioState::On } else { RadioState::Off };
    let radios = list().into_iter().filter(|r| r.Kind().is_ok_and(|k| k == raw(kind)));
    // Not `any`: one that takes it must not leave the next one out.
    radios.fold(false, |ok, r| (live() && allowed(r.SetStateAsync(to).and_then(|a| a.join()))) | ok)
}

fn list() -> Vec<Radio> {
    com();
    let all = || -> Result<Vec<Radio>> {
        let all = Radio::GetRadiosAsync()?.join()?;
        Ok((0..all.Size()?).filter_map(|i| all.GetAt(i).ok()).collect())
    };
    all().unwrap_or_default()
}

/// The names of the Bluetooth devices connected now, by name; one that is both classic and Low Energy comes once. A
/// name may be empty. Blocks: 12 to 33 ms, two questions to Windows' device service (it only lists, it doesn't search the air).
// ponytail: `watch` doesn't tell when one connects: read it when the panel opens. v1 watched the paired ones for
// their connected state, which takes naming WinRT's collections (the `windows-collections` crate). Their kind and
// battery are in v1's `sources/bluetooth.rs` too.
pub fn connected() -> Vec<String> {
    com();
    let found = |selector: Result<HSTRING>| -> Result<Vec<Device>> {
        let all = DeviceInformation::FindAllAsyncAqsFilter(&selector?)?.join()?;
        let device = |d: DeviceInformation| {
            Some(Device { id: d.Id().ok()?.to_string(), name: d.Name().unwrap_or_default().to_string() })
        };
        Ok((0..all.Size()?).filter_map(|i| all.GetAt(i).ok().and_then(device)).collect())
    };
    let on = BluetoothConnectionStatus::Connected;
    names(
        found(BluetoothDevice::GetDeviceSelectorFromConnectionStatus(on)).unwrap_or_default(),
        found(BluetoothLEDevice::GetDeviceSelectorFromConnectionStatus(on)).unwrap_or_default(),
    )
}

// ---- Word of changes

static CHANGED: OnceLock<fn()> = OnceLock::new();

fn tell() {
    if let Some(changed) = CHANGED.get() {
        changed();
    }
}

/// Kept so their events keep coming: the adapters' watcher, and each radio with its device's id.
static WATCHER: OnceLock<DeviceWatcher> = OnceLock::new();
static RADIOS: Mutex<Vec<(HSTRING, Radio)>> = Mutex::new(Vec::new());

/// Call `changed` when a radio is switched, by anyone, and when one is plugged in or out: time to read [`now`] again.
/// False if Windows refused, or if it was called before.
///
/// `changed` runs on a thread of Windows' and may only post a message. It is also called once for each radio the PC has
/// when this starts, so an answer equal to the one before is normal. Blocks for some ms; any thread may call this, and may
/// end after. No thread of ours waits meanwhile.
// ponytail: it stays on for the life of the process; an `unwatch` when something needs one.
pub fn watch(changed: fn()) -> bool {
    if CHANGED.set(changed).is_err() {
        return false;
    }
    com();
    let start = || -> Result<DeviceWatcher> {
        // The radios there are come as `Added` too, so there is one way in for all.
        let w = DeviceInformation::CreateWatcherAqsFilter(&Radio::GetDeviceSelector()?)?;
        w.Added(&TypedEventHandler::new(|_, d: Ref<DeviceInformation>| listen(d.ok()?.Id()?)))?;
        w.Removed(&TypedEventHandler::new(|_, d: Ref<DeviceInformationUpdate>| {
            let id = d.ok()?.Id()?;
            RADIOS.lock().unwrap().retain(|(i, _)| *i != id);
            tell();
            Ok(())
        }))?;
        // Nothing to do with it: v1 listened to all three, and whether Windows tells the others without it isn't known.
        w.Updated(&TypedEventHandler::new(|_, _| Ok(())))?;
        w.Start()?;
        Ok(w)
    };
    start().is_ok_and(|w| WATCHER.set(w).is_ok())
}

/// Hear the radio of device `id`, without waiting for Windows to open it: this runs inside its watcher's call.
fn listen(id: HSTRING) -> Result<()> {
    Radio::FromIdAsync(&id)?.when(move |radio| {
        let hear = TypedEventHandler::new(|_, _| {
            tell();
            Ok(())
        });
        if let Ok(r) = radio
            && r.StateChanged(&hear).is_ok()
        {
            let mut all = RADIOS.lock().unwrap();
            all.retain(|(i, _)| *i != id);
            all.push((id, r));
        }
        tell();
    })
}

// ---- pure: nothing below needs Windows

fn raw(kind: Kind) -> RadioKind {
    match kind {
        Kind::Wifi => RadioKind::WiFi,
        Kind::Bluetooth => RadioKind::Bluetooth,
    }
}

/// A PC may have two of a kind (a USB adapter besides its own): on if either is, else off if either can be turned on.
fn state_of(seen: &[(RadioKind, RadioState)], kind: Kind) -> Option<State> {
    let state = |s| match s {
        RadioState::On => State::On,
        RadioState::Off => State::Off,
        _ => State::Disabled,
    };
    seen.iter().filter(|(k, _)| *k == raw(kind)).map(|(_, s)| state(*s)).min_by_key(|s| *s as u8)
}

struct Device {
    /// "Bluetooth#Bluetooth<the PC's address>-<the device's>", or the same with "BluetoothLE".
    id: String,
    name: String,
}

/// A device that speaks both comes in both lists. Told by its address, or by its name when its Low Energy address is
/// another one; two of the same model are in the same list, so they stay two.
// ponytail: v1 compared their container ids, which takes naming WinRT's collections. This one takes two different devices
// with the same name, one of each kind, for one.
fn names(classic: Vec<Device>, low_energy: Vec<Device>) -> Vec<String> {
    let address = |d: &Device| d.id.rsplit_once('-').map(|(_, a)| a.to_ascii_lowercase());
    let same = |a: &Device, b: &Device| (address(a).is_some() && address(a) == address(b)) || (!a.name.is_empty() && a.name == b.name);
    let only: Vec<Device> = low_energy.into_iter().filter(|l| !classic.iter().any(|c| same(c, l))).collect();
    let mut all: Vec<String> = classic.into_iter().chain(only).map(|d| d.name).collect();
    all.line_up_by_key(|n| n.to_lowercase());
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states() {
        let wifi = |s: &[RadioState]| state_of(&s.iter().map(|s| (RadioKind::WiFi, *s)).collect::<Vec<_>>(), Kind::Wifi);
        assert_eq!(wifi(&[]), None);
        assert_eq!(wifi(&[RadioState::On]), Some(State::On));
        assert_eq!(wifi(&[RadioState::Off]), Some(State::Off));
        assert_eq!(wifi(&[RadioState::Disabled]), Some(State::Disabled));
        assert_eq!(wifi(&[RadioState::Unknown]), Some(State::Disabled));
        // Two of them.
        assert_eq!(wifi(&[RadioState::Off, RadioState::On]), Some(State::On));
        assert_eq!(wifi(&[RadioState::Disabled, RadioState::Off]), Some(State::Off));
        // Another kind's is not its own.
        let seen = [(RadioKind::MobileBroadband, RadioState::On), (RadioKind::Bluetooth, RadioState::Off)];
        assert_eq!(state_of(&seen, Kind::Wifi), None);
        assert_eq!(state_of(&seen, Kind::Bluetooth), Some(State::Off));
    }

    #[test]
    fn connected_once() {
        let d = |le: &str, address: &str, name: &str| {
            Device { id: format!("Bluetooth{le}#Bluetooth{le}00:11:22:33:44:55-{address}"), name: name.into() }
        };
        // The same address, whatever each half calls itself; the same name with another address.
        assert_eq!(names(vec![d("", "aa:01", "Headset")], vec![d("LE", "AA:01", "LE_Headset")]), ["Headset"]);
        assert_eq!(names(vec![d("", "aa:01", "Headset")], vec![d("LE", "bb:02", "Headset")]), ["Headset"]);
        // Two of the same model are two, and so are two with no name.
        assert_eq!(names(vec![d("", "aa:01", "Pad"), d("", "aa:02", "Pad")], vec![]), ["Pad", "Pad"]);
        assert_eq!(names(vec![d("", "aa:01", "")], vec![d("LE", "bb:02", "")]).len(), 2);
        assert_eq!(names(vec![d("", "aa:01", "phone")], vec![d("LE", "bb:02", "Mouse")]), ["Mouse", "phone"]);
    }
}
