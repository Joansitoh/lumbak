//! Battery of wireless mice and keyboards on their maker's own 2.4 GHz receiver. Windows knows
//! nothing about it (sources::bluetooth has what Windows does), so the device is asked, with the
//! query its maker's software sends. Only the models in `MODELS`: each speaks its own protocol and
//! a wrong command can reconfigure a device, so nothing is guessed or probed.
//!
//! Royal Kludge M3 mouse (372E:1019 receiver, 372E:102A on the cable): the "getBasics" frame of
//! RK's web driver (drive.rkgaming.com), a 64-byte feature report on its vendor collection
//! FF00:0001; the reply's byte 6 is the percentage (bit 7: charging). Tested on the receiver; that
//! driver sends the same on the cable. A mouse asleep or off doesn't answer: the last value stays.
//! Everything here blocks (~0.2 s per device): call it from a worker thread.
use crate::sources::bluetooth::{BtDevice, BtKind};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::thread::sleep;
use std::time::Duration;
use windows::Win32::Devices::DeviceAndDriverInstallation::{CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_Get_Device_Interface_List_SizeW, CM_Get_Device_Interface_ListW, CR_SUCCESS};
use windows::Win32::Devices::HumanInterfaceDevice::{HIDP_CAPS, HIDP_STATUS_SUCCESS, HidD_FreePreparsedData, HidD_GetFeature, HidD_GetHidGuid, HidD_GetPreparsedData, HidD_SetFeature, HidP_GetCaps, PHIDP_PREPARSED_DATA};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Storage::FileSystem::{CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
use windows::core::PCWSTR;

struct Model {
    name: &'static str,
    kind: BtKind,
    /// As its interface paths name it (lowercase): the receiver, the cable.
    ids: &'static [&'static str],
}

const MODELS: &[Model] = &[Model { name: "RK M3", kind: BtKind::Mouse, ids: &["vid_372e&pid_1019", "vid_372e&pid_102a"] }];

/// The last percentage each present model answered. Locked while asking: one query at a time.
static LAST: Mutex<BTreeMap<&str, u8>> = Mutex::new(BTreeMap::new());

/// The plugged in receivers' (or cabled) devices that have answered with their battery.
pub fn devices() -> Vec<BtDevice> {
    let paths = hid_paths();
    let mut last = LAST.lock().unwrap();
    let mut out = Vec::new();
    for m in MODELS {
        let mine: Vec<&String> = paths.iter().filter(|p| m.ids.iter().any(|id| p.contains(id))).collect();
        if mine.is_empty() {
            last.remove(m.name); // unplugged
            continue;
        }
        if let Some(b) = mine.iter().find_map(|p| ask(p)) {
            last.insert(m.name, b);
        }
        if let Some(&b) = last.get(m.name) {
            out.push(BtDevice { name: m.name.into(), connected: true, kind: m.kind, battery: Some(b) });
        }
    }
    out
}

/// The present HID interfaces' paths, lowercase.
fn hid_paths() -> Vec<String> {
    let mut len = 0u32;
    let mut buf;
    unsafe {
        let guid = HidD_GetHidGuid();
        if CM_Get_Device_Interface_List_SizeW(&mut len, &guid, PCWSTR::null(), CM_GET_DEVICE_INTERFACE_LIST_PRESENT) != CR_SUCCESS {
            return Vec::new();
        }
        buf = vec![0u16; len as usize];
        if CM_Get_Device_Interface_ListW(&guid, PCWSTR::null(), &mut buf, CM_GET_DEVICE_INTERFACE_LIST_PRESENT) != CR_SUCCESS {
            return Vec::new();
        }
    }
    buf.split(|&c| c == 0).filter(|s| !s.is_empty()).map(|s| String::from_utf16_lossy(s).to_ascii_lowercase()).collect()
}

/// The battery the interface at `path` answers, if it's the one that takes the query.
fn ask(path: &str) -> Option<u8> {
    let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
    // No access asked: enough for feature reports, on a device Windows holds as its mouse.
    let h = unsafe { CreateFileW(PCWSTR(wide.as_ptr()), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(0), None) }.ok()?;
    let battery = if vendor(h) { exchange(h) } else { None };
    unsafe { _ = CloseHandle(h) };
    battery
}

/// The collection the query goes to: vendor page FF00, usage 1, 64-byte feature reports.
fn vendor(h: HANDLE) -> bool {
    unsafe {
        let mut data = PHIDP_PREPARSED_DATA(0);
        if !HidD_GetPreparsedData(h, &mut data) {
            return false;
        }
        let mut caps = HIDP_CAPS::default();
        let ok = HidP_GetCaps(data, &mut caps) == HIDP_STATUS_SUCCESS;
        _ = HidD_FreePreparsedData(data);
        ok && caps.UsagePage == 0xFF00 && caps.Usage == 1 && caps.FeatureReportByteLength == 64
    }
}

/// getBasics: report 3, the checksum (of all that follows it), 0x50, no payload, sequence 2,
/// command 0x4F 0x81.
fn query() -> [u8; 64] {
    let mut q = [0u8; 64];
    q[..7].copy_from_slice(&[3, 0, 0x50, 0, 2, 0x4F, 0x81]);
    q[1] = q[2..].iter().fold(0u8, |a, &b| a.wrapping_add(b));
    q
}

/// The percentage in `r`, when it's the query's answer (status 0, its sequence echoed).
fn parse(r: &[u8; 64]) -> Option<u8> {
    let ok = r[0] == 3 && r[1] == 0x50 && r[2] == 0 && r[4] == 2 && r[5] == 1;
    Some(r[6] & 0x7F).filter(|&p| ok && p <= 100)
}

fn exchange(h: HANDLE) -> Option<u8> {
    let q = query();
    if !unsafe { HidD_SetFeature(h, q.as_ptr().cast(), q.len() as u32) } {
        return None;
    }
    // The receiver asks the mouse over the air: a read too early still has what was there before.
    for wait in [200, 100, 100] {
        sleep(Duration::from_millis(wait));
        let mut r = [0u8; 64];
        r[0] = 3;
        if unsafe { HidD_GetFeature(h, r.as_mut_ptr().cast(), r.len() as u32) }
            && let Some(b) = parse(&r)
        {
            return Some(b);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_and_reply() {
        assert_eq!(query()[..8], [3, 0x22, 0x50, 0, 2, 0x4F, 0x81, 0]);
        // A reply read from an RK M3: 53 %, not charging.
        let mut r = [0u8; 64];
        r[..12].copy_from_slice(&[3, 0x50, 0, 0x0B, 2, 1, 0x35, 0x21, 7, 1, 0x30, 0x75]);
        assert_eq!(parse(&r), Some(53));
        r[6] = 0x80 | 90; // charging
        assert_eq!(parse(&r), Some(90));
        r[5] = 0; // not an answer
        assert_eq!(parse(&r), None);
        assert_eq!(parse(&[0; 64]), None);
    }
}
