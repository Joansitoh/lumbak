//! The Bluetooth devices connected now, with their battery when Windows knows it or a game controller itself tells it.
//! Everything here blocks (WinRT). From v1's `sources/bluetooth.rs`.
use lumbak_core::devices::{Device, Kind};
use windows::Devices::Bluetooth::{BluetoothDevice, BluetoothLEDevice};
use windows::Devices::Enumeration::{DeviceInformation, DeviceInformationKind};
use windows::Foundation::IPropertyValue;
use windows::core::{GUID, HSTRING, Interface};
use windows_collections::IIterable;

const IS_CONNECTED: &str = "System.Devices.Aep.IsConnected";
const CONTAINER: &str = "System.Devices.Aep.ContainerId";
const COD_MAJOR: &str = "System.Devices.Aep.Bluetooth.Cod.Major";
const COD_MINOR: &str = "System.Devices.Aep.Bluetooth.Cod.Minor";
const LE_CATEGORY: &str = "System.Devices.Aep.Bluetooth.Le.Appearance.Category";
const LE_SUB: &str = "System.Devices.Aep.Bluetooth.Le.Appearance.Subcategory";
/// The battery level Windows' Settings shows for a Bluetooth device (a byte, %), on one of the PnP
/// device nodes of the device's container (its hands-free or HID service).
const BATTERY: &str = "{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2";

fn props(keys: &[&str]) -> IIterable<HSTRING> {
    keys.iter().map(|k| HSTRING::from(*k)).collect::<Vec<_>>().into()
}

/// Property `key` of `d` as a property value (None: missing or empty).
fn prop(d: &DeviceInformation, key: &str) -> Option<IPropertyValue> {
    d.Properties().ok()?.Lookup(&HSTRING::from(key)).ok()?.cast::<IPropertyValue>().ok()
}

/// A number whatever its width (the properties are bytes, words or dwords).
fn num(v: &IPropertyValue) -> Option<u32> {
    v.GetUInt32().ok().or_else(|| v.GetUInt8().ok().map(u32::from)).or_else(|| v.GetUInt16().ok().map(u32::from)).or_else(|| v.GetInt32().ok().and_then(|n| u32::try_from(n).ok()))
}

/// "{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}", as AQS takes a container id.
fn braced(g: GUID) -> String {
    let d = g.data4;
    format!("{{{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}}}", g.data1, g.data2, g.data3, d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7])
}

/// The devices connected now, one per container: one that is both classic and Low Energy comes twice, and the first wins.
///
/// (Asked of the paired ones: a paired one's link is known at once, where asking for the connected ones looks for others.)
fn connected(keys: &[&str]) -> Vec<(DeviceInformation, Option<GUID>)> {
    let keys = props(keys);
    let mut out: Vec<(DeviceInformation, Option<GUID>, bool)> = Vec::new();
    for selector in [BluetoothDevice::GetDeviceSelectorFromPairingState(true), BluetoothLEDevice::GetDeviceSelectorFromPairingState(true)].into_iter().flatten() {
        let Ok(list) = DeviceInformation::FindAllAsyncAqsFilterAndAdditionalProperties(&selector, &keys).and_then(|a| a.join()) else { continue };
        for d in &list {
            let container = prop(&d, CONTAINER).and_then(|v| v.GetGuid().ok());
            let on = prop(&d, IS_CONNECTED).and_then(|v| v.GetBoolean().ok()).unwrap_or(false);
            match out.iter_mut().find(|(_, c, _)| container.is_some() && *c == container) {
                Some(known) => known.2 |= on,
                None => out.push((d, container, on)),
            }
        }
    }
    out.into_iter().filter(|d| d.2).map(|(d, container, _)| (d, container)).collect()
}

/// The connected ones. Blocks: a question for all, and one more for each one's battery.
pub(super) fn devices() -> Vec<Device> {
    let told = |(d, container): (DeviceInformation, Option<GUID>)| {
        let n = |key: &str| prop(&d, key).and_then(|v| num(&v));
        let kind = kind(n(COD_MAJOR), n(COD_MINOR), n(LE_CATEGORY), n(LE_SUB));
        // Windows', else a game controller's own.
        let battery = container.and_then(|c| battery_of(c).map(|p| (p, false, false)).or_else(|| super::receiver::bt_battery(c)));
        let (battery, charging, approx) = battery.map_or((None, false, false), |b| (Some(b.0), b.1, b.2));
        Device { name: d.Name().map(|s| s.to_string()).unwrap_or_default(), kind, battery, charging, approx }
    };
    connected(&[IS_CONNECTED, CONTAINER, COD_MAJOR, COD_MINOR, LE_CATEGORY, LE_SUB]).into_iter().map(told).collect()
}

/// The battery Windows reports for the device in `container` (the first of its nodes that has one).
fn battery_of(container: GUID) -> Option<u8> {
    let aqs = HSTRING::from(format!("System.Devices.ContainerId:=\"{}\"", braced(container)));
    let list = DeviceInformation::FindAllAsyncWithKindAqsFilterAndAdditionalProperties(&aqs, &props(&[BATTERY]), DeviceInformationKind::Device).and_then(|a| a.join()).ok()?;
    (&list).into_iter().find_map(|d| prop(&d, BATTERY).and_then(|v| num(&v))).map(|p| p.min(100) as u8)
}

/// Bluetooth's class of device (major, minor: the 6-bit minor field) or Low Energy appearance
/// (category, subcategory) as a kind.
fn kind(major: Option<u32>, minor: Option<u32>, le: Option<u32>, le_sub: Option<u32>) -> Kind {
    let minor = minor.unwrap_or(0);
    match (major, le) {
        (Some(1), _) => Kind::Computer,
        (Some(2), _) => Kind::Phone,
        (Some(4), _) => Kind::Audio,
        // Peripheral: keyboard / pointing bits, then joystick or gamepad.
        (Some(5), _) if minor & 0x0F == 1 || minor & 0x0F == 2 => Kind::Gamepad,
        (Some(5), _) if minor & 0x30 == 0x10 => Kind::Keyboard,
        (Some(5), _) if minor & 0x30 == 0x20 => Kind::Mouse,
        (_, Some(1)) => Kind::Phone,
        (_, Some(2)) => Kind::Computer,
        // HID: keyboard, mouse, joystick, gamepad.
        (_, Some(15)) => match le_sub {
            Some(1) => Kind::Keyboard,
            Some(2) => Kind::Mouse,
            Some(3 | 4) => Kind::Gamepad,
            _ => Kind::Other,
        },
        // Audio sink / source, wearable audio device.
        (_, Some(33 | 34 | 37)) => Kind::Audio,
        _ => Kind::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds() {
        assert_eq!(kind(Some(4), Some(1), None, None), Kind::Audio); // a headset
        assert_eq!(kind(Some(5), Some(0x10), None, None), Kind::Keyboard);
        assert_eq!(kind(Some(5), Some(0x20), None, None), Kind::Mouse);
        assert_eq!(kind(Some(5), Some(0x02), None, None), Kind::Gamepad);
        assert_eq!(kind(None, None, Some(15), Some(2)), Kind::Mouse);
        assert_eq!(kind(None, None, Some(37), Some(1)), Kind::Audio);
        assert_eq!(kind(None, None, None, None), Kind::Other);
    }

    #[test]
    fn container_ids() {
        let g = GUID { data1: 0x5e03035c, data2: 0x485d, data3: 0x589f, data4: [0xa5, 0x34, 0x54, 0x04, 0xdf, 0x0a, 0x7b, 0x9a] };
        assert_eq!(braced(g), "{5E03035C-485D-589F-A534-5404DF0A7B9A}");
    }
}
