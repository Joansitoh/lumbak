//! Peripherals that aren't Bluetooth (sources::bluetooth has those): USB mice, keyboards, headsets
//! and game controllers, wired or on their 2.4 GHz receiver, one per physical device (its HID
//! collections grouped by the USB device they hang from), named as their USB descriptor names
//! them, with their battery and charging where it can be read. Windows itself knows no battery of
//! these, so each is asked, read-only (only documented queries: nothing is ever set on a device,
//! and a device is only sent its own maker's protocol, never probed):
//! - Logitech HID++ (Lightspeed, Unifying and Bolt receivers, G headsets, wired G devices), as
//!   Solaar and the Linux kernel (hid-logitech-hidpp.c) do: 0x1004 unified battery, 0x1000 battery
//!   status, 0x1001 battery voltage, 0x1F20 ADC measurement (G733, G535...: their voltage, mapped
//!   with G HUB's own curves for the G733, HeadsetControl's for the rest; where G HUB runs, its own
//!   reading instead: sources::ghub); a receiver's paired devices with 0x0005 for their name and
//!   kind; its older ones (HID++ 1.0) with registers 0x0D and 0x07.
//! - Royal Kludge (`RK`): the "getBasics" frame of RK's web driver.
//! - The other makers (Razer, SteelSeries, Corsair, HyperX, ASUS...): sources::brands.
//! - Any device: the HID battery strength (Generic Device Controls 0x06 / 0x20) or the Battery
//!   System's state of charge (0x85 / 0x65) its report descriptor declares, read with a get report.
//! - [`pads`]: XInput (an Xbox controller on its wireless adapter: not HID).
//! A device that answers nothing is still listed (name and kind), without battery. A wireless one
//! that is off or asleep doesn't answer: a headset its receiver says is off isn't listed; a mouse
//! or keyboard keeps its last reading while its receiver is plugged in (`KEPT` at most on a
//! receiver with several devices, where it may be gone).
//! Everything here blocks (up to a few seconds with devices that don't answer): call it from a
//! worker thread.
use super::brands;
use super::hid::{Coll, Io, open_quiet, preparsed};
use crate::sources::bluetooth::{BtDevice, BtKind};
use crate::sources::ghub;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::mpsc::Sender;
use std::thread::sleep;
use std::time::{Duration, Instant};
use windows::Win32::Devices::DeviceAndDriverInstallation::*;
use windows::Win32::Devices::HumanInterfaceDevice::*;
use windows::Win32::Devices::Properties::{DEVPKEY_Device_BusReportedDeviceDesc, DEVPKEY_Device_InstanceId, DEVPROPTYPE};
use windows::Win32::Foundation::DEVPROPKEY;
use windows::Win32::UI::Input::XboxController::*;
use windows::core::PCWSTR;

/// Royal Kludge devices (they speak RK's protocol): their USB ids (the receiver, the cable).
/// ponytail: only the M3 has been tried; RK's other mice and keyboards answer the same frame
/// according to its web driver: add their ids when someone has one.
const RK: &[(u16, u16, &str, BtKind)] = &[(0x372E, 0x1019, "RK M3", BtKind::Mouse), (0x372E, 0x102A, "RK M3", BtKind::Mouse)];

/// A battery reading: %, charging, an estimate from a few levels (XInput's).
pub(super) type Bat = (u8, bool, bool);

/// The last reading of a device.
struct Last {
    bat: Bat,
    at: Instant,
    /// When it was last read on its charger.
    charged: Option<Instant>,
    name: String,
    kind: BtKind,
    /// It's behind a receiver for several devices.
    shared: bool,
}

/// By the device's USB instance id and slot, while that USB device is plugged in: a mouse asleep
/// keeps it, a headset turned off too.
static LAST: Mutex<BTreeMap<String, Last>> = Mutex::new(BTreeMap::new());

/// How long a device that says nothing goes on being shown as last read, where it may have been
/// turned off or taken away: one of several on a receiver, a headset.
const KEPT: Duration = Duration::from_secs(30 * 60);

/// Past this, the last reading no longer bounds the next (see [`settle`]): the charger may have
/// come and gone unseen (the widget polls only while it's seen; a headset off isn't read). Still
/// charging after still charging is bounded whatever the gap (the charger only added).
const STALE: Duration = Duration::from_secs(10 * 60);
/// Off its charger, a cell's voltage reads high for this long.
const SETTLES: Duration = Duration::from_secs(30 * 60);

/// Reading `b`, worked out from a voltage, given the last one, its age and how long ago it was on
/// its charger. The voltage is wrong right at the switch: plugged in, a G733's first readings are
/// still the cell's, which the charging curve puts near 0 %; unplugged, it reads high for minutes,
/// which the discharge curve puts near 100 %. So charging never lowers the charge, and it doesn't
/// rise until the cell has settled. After that the voltage sags with the load (a headset playing
/// loud) and recovers: each reading moves it a quarter of the way.
fn settle(last: Option<(Bat, Duration, Option<Duration>)>, mut b: Bat) -> Bat {
    let Some((p, _, charged)) = last.filter(|l| l.1 < STALE || (b.1 && l.0.1)) else { return b };
    b.0 = if b.1 {
        b.0.max(p.0)
    } else if p.1 || charged.is_some_and(|t| t < SETTLES) {
        b.0.min(p.0)
    } else {
        let d = i16::from(b.0) - i16::from(p.0);
        (i16::from(p.0) + d.signum() * ((d.abs() + 3) / 4)) as u8
    };
    b
}

/// A physical device: the USB device its collections hang from.
pub(super) struct Dev {
    /// The USB device's instance id ("USB\VID_046D&PID_0AB5\…").
    pub usb: String,
    pub vid: u16,
    pub pid: u16,
    /// What its USB descriptor calls it ("G733 Gaming Headset").
    pub name: String,
    pub colls: Vec<Coll>,
}

fn wstr(w: &[u16]) -> String {
    String::from_utf16_lossy(&w[..w.iter().position(|&c| c == 0).unwrap_or(w.len())])
}

/// The present HID collections' interface paths, NUL-terminated.
fn hid_paths() -> Vec<Vec<u16>> {
    let g = unsafe { HidD_GetHidGuid() };
    let mut len = 0u32;
    if unsafe { CM_Get_Device_Interface_List_SizeW(&mut len, &g, PCWSTR::null(), CM_GET_DEVICE_INTERFACE_LIST_PRESENT) } != CR_SUCCESS {
        return Vec::new();
    }
    let mut buf = vec![0u16; len as usize + 1];
    if unsafe { CM_Get_Device_Interface_ListW(&g, PCWSTR::null(), &mut buf, CM_GET_DEVICE_INTERFACE_LIST_PRESENT) } != CR_SUCCESS {
        return Vec::new();
    }
    buf.split(|&c| c == 0).filter(|s| !s.is_empty()).map(|s| s.iter().copied().chain([0]).collect()).collect()
}

/// A string property of an interface (`iface`: its path) or else of device node `node`.
fn prop_str(iface: Option<&[u16]>, node: u32, key: &DEVPROPKEY) -> Option<String> {
    let mut buf = [0u16; 400];
    let mut size = (buf.len() * 2) as u32;
    let mut ty = DEVPROPTYPE::default();
    let p = Some(buf.as_mut_ptr().cast::<u8>());
    let r = match iface {
        Some(path) => unsafe { CM_Get_Device_Interface_PropertyW(PCWSTR(path.as_ptr()), key, &mut ty, p, &mut size, 0) },
        None => unsafe { CM_Get_DevNode_PropertyW(node, key, &mut ty, p, &mut size, 0) },
    };
    (r == CR_SUCCESS).then(|| wstr(&buf).trim().to_string()).filter(|s| !s.is_empty())
}

fn node_id(node: u32) -> String {
    let mut buf = [0u16; 400];
    unsafe { _ = CM_Get_Device_IDW(node, &mut buf, 0) };
    wstr(&buf)
}

fn parent(node: u32) -> Option<u32> {
    let mut p = 0;
    (unsafe { CM_Get_Parent(&mut p, node, 0) } == CR_SUCCESS).then_some(p)
}

fn locate(inst: &str) -> Option<u32> {
    let mut node = 0;
    let w: Vec<u16> = inst.encode_utf16().chain([0]).collect();
    (unsafe { CM_Locate_DevNodeW(&mut node, PCWSTR(w.as_ptr()), CM_LOCATE_DEVNODE_NORMAL) } == CR_SUCCESS).then_some(node)
}

/// The USB device a HID collection belongs to (through its interface, "&MI_xx", on a composite
/// device): its node. None for anything not on USB: Bluetooth, the virtual HID collections, a
/// laptop's own I2C keyboard and touchpad.
fn usb_of(inst: &str) -> Option<u32> {
    let mut p = parent(locate(inst)?)?;
    if node_id(p).to_ascii_uppercase().contains("&MI_") {
        p = parent(p)?;
    }
    node_id(p).to_ascii_uppercase().starts_with("USB\\").then_some(p)
}

/// Whether a USB device both plays and records: Windows hangs its audio endpoints under it (under
/// its audio interface), named by their direction.
fn plays_and_records(usb: &str) -> bool {
    fn walk(node: u32, deep: u8, found: &mut [bool; 2]) {
        let mut c = 0;
        let mut r = unsafe { CM_Get_Child(&mut c, node, 0) };
        while r == CR_SUCCESS {
            let id = node_id(c).to_ascii_uppercase();
            found[0] |= id.starts_with("SWD\\MMDEVAPI\\{0.0.0.");
            found[1] |= id.starts_with("SWD\\MMDEVAPI\\{0.0.1.");
            if deep > 0 {
                walk(c, deep - 1, found);
            }
            let mut next = 0;
            r = unsafe { CM_Get_Sibling(&mut next, c, 0) };
            c = next;
        }
    }
    let mut found = [false; 2];
    if let Some(n) = locate(usb) {
        walk(n, 1, &mut found);
    }
    found == [true; 2]
}

/// "VID_046D&PID_0AB5" in an instance id.
fn vid_pid(id: &str) -> Option<(u16, u16)> {
    let u = id.to_ascii_uppercase();
    let hex = |tag: &str| u.find(tag).and_then(|i| u.get(i + tag.len()..i + tag.len() + 4)).and_then(|h| u16::from_str_radix(h, 16).ok());
    Some((hex("VID_")?, hex("PID_")?))
}

/// The USB HID devices, their collections grouped in the device's order.
fn usb_devices() -> Vec<Dev> {
    let mut out: Vec<Dev> = Vec::new();
    for path in hid_paths() {
        let Some(inst) = prop_str(Some(&path), 0, &DEVPKEY_Device_InstanceId) else { continue };
        let Some(node) = usb_of(&inst) else { continue };
        let Some((_, c)) = open_quiet(&path).and_then(|h| preparsed(&h)) else { continue };
        let usb = node_id(node);
        let coll = Coll { path, inst, page: c.UsagePage, usage: c.Usage, in_len: c.InputReportByteLength, out_len: c.OutputReportByteLength, feat_len: c.FeatureReportByteLength };
        match out.iter_mut().find(|d| d.usb == usb) {
            Some(d) => d.colls.push(coll),
            None => {
                let Some((vid, pid)) = vid_pid(&usb) else { continue };
                let name = prop_str(None, node, &DEVPKEY_Device_BusReportedDeviceDesc).unwrap_or_else(|| format!("USB {vid:04X}:{pid:04X}"));
                out.push(Dev { usb, vid, pid, name, colls: vec![coll] });
            }
        }
    }
    for d in &mut out {
        d.colls.sort_by(|a, b| a.inst.cmp(&b.inst));
    }
    out
}

/// What a device is from its collections' (usage page, usage), in the device's order: a headset
/// has a telephony collection (its call buttons); a game controller, a joystick or gamepad one;
/// many headsets' receivers only have volume keys, but they play and record (`headset`);
/// otherwise its first keyboard or mouse (a mouse's receiver adds a keyboard for its macros after
/// it, a keyboard's a mouse). None: not a peripheral to list (an RGB controller, a UPS, a hub).
fn kind(colls: &[(u16, u16)], headset: impl Fn() -> bool) -> Option<BtKind> {
    if colls.iter().any(|&(p, _)| p == 0x0B) {
        return Some(BtKind::Audio);
    }
    if colls.iter().any(|&c| matches!(c, (1, 4 | 5))) {
        return Some(BtKind::Gamepad);
    }
    if headset() {
        return Some(BtKind::Audio);
    }
    colls.iter().find_map(|&c| match c {
        (1, 6) => Some(BtKind::Keyboard),
        (1, 2) => Some(BtKind::Mouse),
        _ => None,
    })
}

/// Whether a USB device that plays and records is something else than a headset, by its name: a
/// motherboard's own sound ("USB Audio"), a microphone with a headphone jack, a dock, a monitor.
/// ponytail: a list of words; a device it misses shows as headphones without battery.
fn not_worn(name: &str) -> bool {
    const PARTS: &[&str] = &[
        "usb audio", "realtek", "camera", "webcam", "microphone", "interface", "monitor", "display", "mixer", "speaker", "soundbar", "sound blaster", "capture", "docking", "scarlett", "yeti", "quadcast", "snowball", "goxlr",
    ];
    let n = name.to_lowercase();
    PARTS.iter().any(|p| n.contains(p)) || n.split(|c: char| !c.is_alphanumeric()).any(|w| matches!(w, "cam" | "mic" | "dac" | "amp" | "dock" | "hub"))
}

/// A row of [`devices`], and whether its battery was read just now.
fn row(name: &str, kind: BtKind, l: Option<&Last>, now: bool) -> (BtDevice, bool) {
    (BtDevice { name: name.into(), connected: true, kind, battery: l.map(|l| l.bat.0), charging: l.is_some_and(|l| l.bat.1), approx: l.is_some_and(|l| l.bat.2) }, now)
}

/// The connected USB peripherals and their battery (none read: their last reading, if any).
/// Blocks: a few queries per device.
pub fn devices() -> Vec<BtDevice> {
    let mut rows = Vec::new();
    let mut last = LAST.lock().unwrap();
    let mut present = Vec::new();
    // G HUB's readings, asked once, when a Logitech device of its own (not a receiver) is there.
    let mut gh: Option<Vec<(u16, u8, bool)>> = None;
    let behind = |key: &str, usb: &str| key.rsplit_once('/').is_some_and(|k| k.0 == usb);
    for d in usb_devices() {
        present.push(d.usb.clone());
        let known = brands::kind(&d);
        let by_colls = || kind(&d.colls.iter().map(|c| (c.page, c.usage)).collect::<Vec<_>>(), || !not_worn(&d.name) && plays_and_records(&d.usb));
        let Some(kind) = known.or_else(by_colls) else { continue };
        // Several devices may be behind it: the ones it doesn't tell of now are asleep, or gone.
        let mut shared = false;
        let found: Vec<Found> = if let Some(&(.., name, kind)) = RK.iter().find(|m| (m.0, m.1) == (d.vid, d.pid)) {
            let battery = d.colls.iter().filter(|c| c.is(0xFF00, 1) && c.feat_len == 64).find_map(rk);
            vec![Found { name: Some(name.into()), kind: Some(kind), battery, ..Default::default() }]
        } else if let Some(c) = d.colls.iter().find(|c| known.is_none() && d.vid == 0x046D && c.page >= 0xFF00 && c.out_len == 20) {
            // A receiver (Unifying, Lightspeed, Bolt: product ids 0xC5xx) lists what is paired to
            // it and on; anything else is the device itself (a wireless headset's own receiver
            // answers for it: nothing while it's off).
            shared = d.pid & 0xFF00 == 0xC500;
            // A G733 charging: whether its last reading got past the top of the charging curve.
            let topping = last.get(&format!("{}/255", d.usb)).is_some_and(|l| l.bat.1 && l.bat.0 >= 84);
            let mut found = hidpp(&d, c, kind, topping);
            if !shared && !found.is_empty() {
                // On (it answered), G HUB's own reading when it runs: the number its window shows.
                if let Some(g) = gh.get_or_insert_with(ghub::batteries).iter().find(|g| g.0 == d.pid) {
                    (found[0].battery, found[0].volt) = (Some((g.1, g.2, false)), false);
                }
            }
            found
        } else if let Some(r) = brands::read(&d) {
            shared = r.shared;
            // A headset without a battery to tell is off.
            let here = r.hits.into_iter().filter(|h| h.bat.is_some() || h.kind.unwrap_or(kind) != BtKind::Audio);
            here.map(|h| Found { slot: h.slot, name: h.name, kind: h.kind, battery: h.bat, volt: false }).collect()
        } else if last.iter().any(|(k, l)| l.shared && behind(k, &d.usb)) {
            shared = true;
            Vec::new()
        } else {
            vec![Found { battery: d.colls.iter().find_map(hid_battery), ..Default::default() }]
        };
        let mut told = Vec::new();
        for f in found {
            let key = format!("{}/{}", d.usb, f.slot);
            let kind = f.kind.unwrap_or(kind);
            let name = f.name.unwrap_or_else(|| brands::nice(&d.name, d.vid));
            if let Some(b) = f.battery {
                let p = last.get(&key);
                let bat = if f.volt { settle(p.map(|l| (l.bat, l.at.elapsed(), l.charged.map(|t| t.elapsed()))), b) } else { b };
                let now = Instant::now();
                let charged = if bat.1 { Some(now) } else { p.and_then(|l| l.charged) };
                last.insert(key.clone(), Last { bat, at: now, charged, name: name.clone(), kind, shared });
            }
            let l = last.get(&key).filter(|l| kind != BtKind::Audio || l.at.elapsed() < KEPT);
            rows.push(row(&name, kind, l, f.battery.is_some()));
            told.push(key);
        }
        if shared {
            let quiet = last.iter().filter(|(k, l)| behind(k, &d.usb) && !told.contains(k) && l.kind != BtKind::Audio && l.at.elapsed() < KEPT);
            rows.extend(quiet.map(|(_, l)| row(&l.name, l.kind, Some(l), false)));
        }
    }
    // A device turned off keeps its last reading while its receiver is plugged in (a headset
    // turned off and on again on its charger doesn't start over from its first reading).
    last.retain(|k, _| present.iter().any(|p| behind(k, p)));
    brands::keep(&present);
    once(rows)
}

/// A device on its cable is there twice, as itself and as its receiver, which no longer hears it:
/// the one that answers is the one to show.
fn once(rows: Vec<(BtDevice, bool)>) -> Vec<BtDevice> {
    let read: Vec<String> = rows.iter().filter(|r| r.1).map(|r| r.0.name.clone()).collect();
    rows.into_iter().filter(|r| r.1 || !read.contains(&r.0.name)).map(|r| r.0).collect()
}

/// The getBasics answer of an RK device on its vendor collection: report 3, the checksum (of all
/// that follows it), 0x50, no payload, sequence 2, command 0x4F 0x81. The reply's byte 6 is the
/// percentage, bit 7 charging. The receiver asks the device over the air: a read too early still
/// has what was there before.
fn rk(c: &Coll) -> Option<Bat> {
    let io = Io::open(c)?;
    io.set(&rk_query())?;
    [200, 100, 100].iter().find_map(|&wait| {
        sleep(Duration::from_millis(wait));
        rk_parse(&io.get(3)?)
    })
}

fn rk_query() -> [u8; 64] {
    let mut q = [0u8; 64];
    q[..7].copy_from_slice(&[3, 0, 0x50, 0, 2, 0x4F, 0x81]);
    q[1] = q[2..].iter().fold(0u8, |a, &b| a.wrapping_add(b));
    q
}

/// The battery in `r`, when it's the query's answer (status 0, its sequence echoed).
fn rk_parse(r: &[u8]) -> Option<Bat> {
    let ok = r[0] == 3 && r[1] == 0x50 && r[2] == 0 && r[4] == 2 && r[5] == 1;
    Some((r[6] & 0x7F, r[6] & 0x80 != 0, false)).filter(|b| ok && b.0 <= 100)
}

/// The battery a collection declares with the HID battery strength usage (Generic Device Controls
/// 0x20) or the Battery System's state of charge (0x65), read with a get feature / input report.
fn hid_battery(c: &Coll) -> Option<Bat> {
    let h = open_quiet(&c.path)?;
    let (pp, cp) = preparsed(&h)?;
    for (ty, len, n) in [(HidP_Feature, cp.FeatureReportByteLength, cp.NumberFeatureValueCaps), (HidP_Input, cp.InputReportByteLength, cp.NumberInputValueCaps)] {
        if n == 0 || len == 0 {
            continue;
        }
        let mut vc = vec![HIDP_VALUE_CAPS::default(); n as usize];
        let mut n = n;
        if unsafe { HidP_GetValueCaps(ty, vc.as_mut_ptr(), &mut n, pp.0) }.is_err() {
            continue;
        }
        for v in &vc[..n as usize] {
            let usage = unsafe { if v.IsRange { v.Anonymous.Range.UsageMin } else { v.Anonymous.NotRange.Usage } };
            if !matches!((v.UsagePage, usage), (0x06, 0x20) | (0x85, 0x65)) {
                continue;
            }
            let mut buf = vec![0u8; len as usize];
            buf[0] = v.ReportID;
            let ok = unsafe { if ty == HidP_Feature { HidD_GetFeature(h.0, buf.as_mut_ptr().cast(), len as u32) } else { HidD_GetInputReport(h.0, buf.as_mut_ptr().cast(), len as u32) } };
            let mut val = 0u32;
            if ok && unsafe { HidP_GetUsageValue(ty, v.UsagePage, Some(v.LinkCollection), usage, &mut val, pp.0, &buf) }.is_ok() {
                return Some((scale(val, v.LogicalMin, v.LogicalMax), false, false));
            }
        }
    }
    None
}

/// A value in its logical range as a percentage (a range that isn't one: already %).
fn scale(val: u32, lo: i32, hi: i32) -> u8 {
    let (lo, hi) = if hi > lo { (i64::from(lo), i64::from(hi)) } else { (0, 100) };
    ((i64::from(val) - lo).clamp(0, hi - lo) * 100 / (hi - lo)) as u8
}

/// What one device answered.
#[derive(Default)]
struct Found {
    /// Its device index on its receiver (0xFF: the device itself).
    slot: u8,
    name: Option<String>,
    kind: Option<BtKind>,
    battery: Option<Bat>,
    /// The battery is worked out from its voltage (see [`settle`]).
    volt: bool,
}

/// Our HID++ software id (the low nibble of the function byte): tells our answers from those to
/// other software talking to the device (G HUB, Options+).
const SW: u8 = 0x0E;

/// Which HID++ a device on a receiver speaks; one off or an empty slot has none.
#[derive(Clone, Copy, PartialEq)]
enum Speaks {
    V1,
    V2,
}

/// A Logitech device or receiver opened for queries: its long reports (20 bytes) and, where it has
/// them, its short ones (7 bytes: HID++ 1.0's, and a receiver's errors).
struct Hidpp {
    long: Io,
    short: Option<Io>,
    /// The USB product: whose voltage curve.
    pid: u16,
    /// See [`adc`].
    topping: bool,
}

impl Hidpp {
    /// Feature index `feat`'s function `func` on device `dev` with `params`: its answer's 16
    /// bytes. None on an error answer or none within 250 ms.
    fn call(&self, dev: u8, feat: u8, func: u8, params: &[u8]) -> Option<[u8; 16]> {
        let mut req = [0u8; 20];
        req[..4].copy_from_slice(&[0x11, dev, feat, func << 4 | SW]);
        req[4..4 + params.len()].copy_from_slice(params);
        self.long.ask(&req, 250, |r| {
            if r[1] != dev {
                None // another device's report
            } else if r[2] == feat && r[3] == req[3] {
                Some(r[4..20].try_into().ok())
            } else {
                // HID++ 2.0's error (0xFF), or 1.0's (0x8F) from a receiver for an empty slot.
                (matches!(r[2], 0xFF | 0x8F) && r[3] == feat).then_some(None)
            }
        })?
    }

    /// The reports of both collections until `f` takes one, for `ms`.
    fn hear<T>(&self, ms: u64, mut f: impl FnMut(&[u8]) -> Option<T>) -> Option<T> {
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end {
            for io in [Some(&self.long), self.short.as_ref()].into_iter().flatten() {
                // One each in turn, whatever else the device is sending (a mouse moving).
                if let Some(t) = io.read(15).and_then(|r| f(&r)) {
                    return Some(t);
                }
            }
        }
        None
    }

    /// ROOT's ping (getProtocolVersion): only a device that is on answers it; one of HID++ 1.0
    /// says it's an unknown command (error 1), and the receiver, on its short reports, that a slot
    /// is empty. Without them, silence is waited for less: a Bolt keyboard may take 0.8 s to wake.
    fn ping(&self, dev: u8) -> Option<Speaks> {
        const PING: u8 = 1 << 4 | SW;
        self.long.write(&[0x11, dev, 0, PING, 0, 0, 0x5A])?;
        self.hear(if self.short.is_some() { 1000 } else { 250 }, |r| match r[1..6] {
            [d, ..] if d != dev => None,
            [_, 0, PING, v, _] => Some((v >= 2).then_some(Speaks::V2)),
            [_, 0x8F | 0xFF, 0, PING, e] => Some((e == 1).then_some(Speaks::V1)),
            _ => None,
        })?
    }

    /// HID++ 1.0: register `reg` of `dev` (`sub` 0x81 a short one, 0x83 a long one) with `p`: what
    /// follows its number in the answer.
    fn register(&self, dev: u8, sub: u8, reg: u8, p: u8) -> Option<Vec<u8>> {
        self.short.as_ref()?.write(&[0x10, dev, sub, reg, p, 0, 0])?;
        self.hear(400, |r| {
            if r[1] == dev && r[2..4] == [sub, reg] {
                return Some(Some(r[4..20].to_vec()));
            }
            (r[1] == dev && r[2..5] == [0x8F, sub, reg]).then_some(None)
        })?
    }

    /// An older device's battery: register 0x0D its percentage, or 0x07 one of 7 levels.
    fn battery_v1(&self, dev: u8) -> Option<Bat> {
        let charging = |s: u8| matches!(s, 0x21..=0x26);
        if let Some(r) = self.register(dev, 0x81, 0x0D, 0).filter(|r| (1..=100).contains(&r[0])) {
            return Some((r[0], charging(r[2]), false));
        }
        let r = self.register(dev, 0x81, 7, 0).filter(|r| r[0] > 0)?;
        Some(([0, 5, 10, 20, 35, 50, 75, 100][usize::from(r[0].min(7))], charging(r[1]), true))
    }

    /// Its name as its receiver keeps it (register 0xB5): its length, then it.
    fn name_v1(&self, dev: u8) -> Option<String> {
        let r = self.register(0xFF, 0x83, 0xB5, 0x40 | (dev - 1))?;
        let name = String::from_utf8_lossy(&r[2..2 + usize::from(r[1]).min(14)]).trim_matches(char::from(0)).trim().to_string();
        (!name.is_empty()).then_some(name)
    }

    /// The index of feature `id` on device `dev` (ROOT's getFeature), None without it.
    fn feature(&self, dev: u8, id: u16) -> Option<u8> {
        self.call(dev, 0, 0, &id.to_be_bytes()).map(|r| r[0]).filter(|&i| i != 0)
    }

    /// Its battery, and whether it's worked out from its voltage. Err: it has one but doesn't
    /// answer for it (a wireless headset that is off: its receiver answers with an error, as
    /// HeadsetControl reads it).
    fn battery(&self, dev: u8) -> Result<Option<(Bat, bool)>, ()> {
        let read = |f| self.call(dev, f, 0, &[]).ok_or(());
        if let Some(f) = self.feature(dev, 0x1004) {
            // Unified battery, get_status (function 1): state of charge %, level flags, charging.
            let r = self.call(dev, f, 1, &[]).ok_or(())?;
            return Ok(Some((unified(r[0], r[1], r[2]), false)));
        }
        if let Some(f) = self.feature(dev, 0x1000) {
            // Battery status: level %, next level, status (1, 2, 4 charging; 3 full).
            let r = read(f)?;
            let b = match r[2] {
                3 => Some((100, true, false)),
                s => (r[0] > 0).then_some((r[0].min(100), matches!(s, 1 | 2 | 4), false)),
            };
            return Ok(b.map(|b| (b, false)));
        }
        if let Some(f) = self.feature(dev, 0x1001) {
            // Battery voltage: mV, flags (bit 7: on external power).
            let r = read(f)?;
            return Ok(Some(((volt_pct(u16::from_be_bytes([r[0], r[1]])), r[2] & 0x80 != 0, false), true)));
        }
        if let Some(f) = self.feature(dev, 0x1F20) {
            return adc(read(f)?, self.pid, self.topping).map(|b| Some((b, true))).ok_or(());
        }
        Ok(None)
    }

    /// Device name (0x0005: its length, then pieces of up to 16 bytes) and kind.
    fn name_kind(&self, dev: u8) -> (Option<String>, Option<BtKind>) {
        let Some(f) = self.feature(dev, 0x0005) else { return (None, None) };
        let len = self.call(dev, f, 0, &[]).map_or(0, |r| r[0] as usize).min(64);
        let mut name = Vec::new();
        while name.len() < len {
            let Some(r) = self.call(dev, f, 1, &[name.len() as u8]) else { break };
            name.extend_from_slice(&r[..(len - name.len()).min(16)]);
        }
        let kind = self.call(dev, f, 2, &[]).and_then(|r| match r[0] {
            0 | 2 => Some(BtKind::Keyboard),
            3..=5 => Some(BtKind::Mouse),
            8 => Some(BtKind::Audio),
            10..=12 => Some(BtKind::Gamepad),
            _ => None,
        });
        let name = String::from_utf8_lossy(&name).trim_matches(char::from(0)).trim().to_string();
        ((!name.is_empty()).then_some(name), kind)
    }
}

/// 0x1004's state of charge, level flags (8 full, 4 good, 2 low, 1 critical: a device without a
/// percentage) and charging status (1, 2 charging; 3 complete).
fn unified(soc: u8, level: u8, status: u8) -> Bat {
    let charging = matches!(status, 1..=3);
    if soc > 0 {
        return (soc.min(100), charging, false);
    }
    let pct = match level {
        l if l & 8 != 0 => 100,
        l if l & 4 != 0 => 50,
        l if l & 2 != 0 => 20,
        _ => 5,
    };
    (pct, charging, true)
}

/// 0x1F20's measurement: mV, flags (1 discharging, 3 charging, 7 full; anything else, as 0x0F:
/// no reading, the headset is off), as hid-logitech-hidpp.c reads it. Charging, the voltage is
/// the charger's, well above the cell's (a G733 at 21 % reads 4.13 V): it has a curve of its own.
/// `topping`: the charge is past the charging curve's top, where the voltage falls again as the
/// charger tops the cell up.
/// ponytail: the G733's charge read when lumbak starts while it's topping up shows low until
/// it's full; and other headsets have no charging curve (G HUB has theirs, one XML per pid).
fn adc(r: [u8; 16], pid: u16, topping: bool) -> Option<Bat> {
    let mv = u16::from_be_bytes([r[0], r[1]]);
    let g733 = matches!(pid, 0x0AB5 | 0x0AFE | 0x0B1F);
    let pct = match r[2] {
        _ if mv == 0 => return None,
        7 => 100,
        3 if g733 && topping => curve(mv, &G733_TOPPING),
        3 if g733 => curve(mv, &G733_CHARGING),
        1 | 3 => match pid {
            _ if g733 => curve(mv, &G733),
            // HeadsetControl's: G533; G535; PRO X.
            0x0A66 => curve(mv, &[(4200, 100), (3850, 50), (3790, 30), (3750, 20), (3680, 5), (3330, 0)]),
            0x0AC4 => curve(mv, &[(4175, 100), (3817, 50), (3766, 30), (3730, 20), (3664, 5), (3310, 0)]),
            0x0AA7 | 0x0AAA | 0x0ABA | 0x0AFB => curve(mv, &[(4150, 100), (3830, 50), (3780, 30), (3740, 20), (3670, 5), (3320, 0)]),
            _ => adc_pct(mv),
        },
        _ => return None,
    };
    Some((pct, r[2] != 1, false))
}

/// The G733's curves from G HUB's power model for it (ProgramData\LGHUB\depots\…\g733_0ab5\
/// battery_0ab5.xml), within 2 % of it: mV, % from 100 down. Discharging (its mWh left at each
/// voltage), charging, and topping up (the charging curve's second part: the voltage falls).
const G733: [(u16, u8); 26] = [
    (4175, 100), (4135, 96), (4099, 92), (4066, 87), (4042, 83), (3993, 79), (3968, 75), (3951, 71), (3927, 67), (3901, 63), (3866, 59), (3839, 55), (3820, 51),
    (3805, 47), (3791, 42), (3780, 38), (3769, 34), (3759, 30), (3747, 26), (3732, 22), (3710, 18), (3683, 14), (3674, 9), (3634, 5), (3414, 1), (3341, 0),
];
const G733_CHARGING: [(u16, u8); 22] = [
    (4424, 86), (4409, 84), (4356, 80), (4328, 76), (4306, 71), (4283, 67), (4262, 63), (4241, 58), (4222, 54), (4203, 50), (4188, 46),
    (4175, 42), (4166, 37), (4159, 33), (4153, 29), (4144, 25), (4127, 21), (4102, 17), (4073, 12), (4053, 8), (4011, 4), (3447, 0),
];
const G733_TOPPING: [(u16, u8); 10] = [(4235, 100), (4241, 99), (4259, 98), (4276, 96), (4297, 95), (4319, 93), (4352, 92), (4373, 90), (4394, 88), (4416, 87)];

/// `mv` on curve `c` (mV, % from 100 down; the voltage rising or falling with the charge),
/// linear between its points; past its ends, the nearer end's %.
pub(super) fn curve(mv: u16, c: &[(u16, u8)]) -> u8 {
    let mv = i32::from(mv);
    for w in c.windows(2) {
        let [(hv, hp), (lv, lp)] = [w[0], w[1]].map(|(v, p)| (i32::from(v), i32::from(p)));
        if (hv.min(lv)..=hv.max(lv)).contains(&mv) {
            return (lp + (mv - lv) * (hp - lp) / (hv - lv)) as u8;
        }
    }
    let (a, z) = (c[0], c[c.len() - 1]);
    if mv.abs_diff(a.0.into()) < mv.abs_diff(z.0.into()) { a.1 } else { z.1 }
}

/// The voltage curve of the kernel's 0x1F20 support (HeadsetControl's G633 / G933 one): mV at
/// 100 %, 99 %, ... 1 %.
fn adc_pct(mv: u16) -> u8 {
    const V: [u16; 100] = [
        4030, 4024, 4018, 4011, 4003, 3994, 3985, 3975, 3963, 3951, 3937, 3922, 3907, 3893, 3880, 3868, 3857, 3846, 3837, 3828, 3820, 3812, 3805, 3798, 3791, 3785, 3779, 3773, 3768, 3762, 3757, 3752, 3747, 3742, 3738,
        3733, 3729, 3724, 3720, 3716, 3712, 3708, 3704, 3700, 3696, 3692, 3688, 3685, 3681, 3677, 3674, 3670, 3667, 3663, 3660, 3657, 3653, 3650, 3646, 3643, 3640, 3637, 3633, 3630, 3627, 3624, 3620, 3617, 3614, 3611,
        3608, 3604, 3601, 3598, 3595, 3592, 3589, 3585, 3582, 3579, 3576, 3573, 3569, 3566, 3563, 3560, 3556, 3553, 3550, 3546, 3543, 3539, 3536, 3532, 3529, 3525, 3499, 3466, 3433, 3399,
    ];
    V.iter().position(|&v| mv >= v).map_or(0, |i| (100 - i) as u8)
}

/// A lithium cell's charge from its voltage (mV), as Solaar estimates it (0x1001).
/// ponytail: one curve for every cell; a device's own curve (G HUB has them) if it reads off.
pub(super) fn volt_pct(mv: u16) -> u8 {
    curve(mv, &[(4186, 100), (4067, 90), (3989, 80), (3922, 70), (3859, 60), (3811, 50), (3778, 40), (3751, 30), (3717, 20), (3671, 10), (3646, 5), (3579, 2), (3500, 0)])
}

/// The devices on a Logitech device's long-report collection `c`: the device itself (index 0xFF),
/// or a receiver's paired devices that are on (1 to 6).
fn hidpp(d: &Dev, c: &Coll, kind: BtKind, topping: bool) -> Vec<Found> {
    let Some(long) = Io::open(c) else { return Vec::new() };
    let short = d.colls.iter().find(|c| c.page >= 0xFF00 && c.out_len == 7).and_then(Io::open);
    let p = Hidpp { long, short, pid: d.pid, topping };
    let found = |slot: u8, name: Option<String>, kind: Option<BtKind>, b: Option<(Bat, bool)>| Found { slot, name, kind, battery: b.map(|b| b.0), volt: b.is_some_and(|b| b.1) };
    if d.pid & 0xFF00 != 0xC500 {
        // The device's own receiver answers for it; an error for its battery: it's off.
        return match p.battery(0xFF) {
            // Some G733 receivers have the headset as their first device instead.
            Ok(None) if kind == BtKind::Audio && p.ping(1) == Some(Speaks::V2) => p.battery(1).map(|b| found(0xFF, None, None, b)).into_iter().collect(),
            Ok(b) => vec![found(0xFF, None, None, b)],
            Err(()) => Vec::new(),
        };
    }
    (1..=6)
        .filter_map(|n| match p.ping(n)? {
            Speaks::V2 => {
                let (name, kind) = p.name_kind(n);
                Some(found(n, name, kind, p.battery(n).ok().flatten()))
            }
            Speaks::V1 => {
                let name = p.name_v1(n);
                // Its name says what it is ("K270", "M185"); else, as the receiver's collections do.
                let kind = match name.as_ref().and_then(|n| n.chars().next()) {
                    Some('K') => Some(BtKind::Keyboard),
                    Some('M') => Some(BtKind::Mouse),
                    _ => None,
                };
                Some(found(n, name, kind, p.battery_v1(n).map(|b| (b, false))))
            }
        })
        .collect()
}

/// XInput's controllers (an Xbox controller on its wireless adapter, or wired: not HID, so not in
/// [`devices`]): their battery goes to a game controller already in `v` without one (the same pad,
/// over Bluetooth), else they are a device of their own. XInput only has four levels: `approx`.
pub fn pads(v: &mut Vec<BtDevice>) {
    for i in 0..4 {
        let mut caps = XINPUT_CAPABILITIES::default();
        if unsafe { XInputGetCapabilities(i, XINPUT_FLAG(0), &mut caps) } != 0 {
            continue;
        }
        let mut b = XINPUT_BATTERY_INFORMATION::default();
        let battery = (unsafe { XInputGetBatteryInformation(i, BATTERY_DEVTYPE_GAMEPAD, &mut b) } == 0)
            .then_some(b)
            .filter(|b| matches!(b.BatteryType, BATTERY_TYPE_ALKALINE | BATTERY_TYPE_NIMH))
            .map(|b| [5, 20, 50, 100][(b.BatteryLevel.0 as usize).min(3)]);
        let pad = v.iter().any(|d| d.kind == BtKind::Gamepad);
        match v.iter_mut().find(|d| d.kind == BtKind::Gamepad && d.battery.is_none()) {
            Some(d) => (d.battery, d.approx) = (battery, battery.is_some()),
            // ponytail: matched by kind only; a second pad that is also HID gets a row of its own.
            None if battery.is_some() || !pad => {
                v.push(BtDevice { name: "Xbox Controller".into(), connected: true, kind: BtKind::Gamepad, battery, charging: false, approx: battery.is_some() })
            }
            None => {}
        }
    }
}

/// Sends on its channel whenever a HID collection comes or goes (a peripheral or receiver plugged
/// in or out: Windows' device notifications, no polling), until dropped.
pub struct Watch {
    h: HCMNOTIFICATION,
    _tx: Box<Sender<()>>,
}

// The handle is only used to unregister.
unsafe impl Send for Watch {}

impl Drop for Watch {
    fn drop(&mut self) {
        // Waits for a callback in flight, so the box outlives it.
        unsafe { _ = CM_Unregister_Notification(self.h) };
    }
}

pub fn watch(tx: Sender<()>) -> Option<Watch> {
    unsafe extern "system" fn cb(_: HCMNOTIFICATION, ctx: *const core::ffi::c_void, _: CM_NOTIFY_ACTION, _: *const CM_NOTIFY_EVENT_DATA, _: u32) -> u32 {
        _ = unsafe { &*ctx.cast::<Sender<()>>() }.send(());
        0
    }
    let mut f = CM_NOTIFY_FILTER { cbSize: size_of::<CM_NOTIFY_FILTER>() as u32, FilterType: CM_NOTIFY_FILTER_TYPE_DEVICEINTERFACE, ..Default::default() };
    f.u.DeviceInterface.ClassGuid = unsafe { HidD_GetHidGuid() };
    let tx = Box::new(tx);
    let mut h = HCMNOTIFICATION::default();
    (unsafe { CM_Register_Notification(&f, Some(std::ptr::from_ref(&*tx).cast()), Some(cb), &mut h) } == CR_SUCCESS).then(|| Watch { h, _tx: tx })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds() {
        // G733: consumer controls, telephony, vendor.
        let kind = |c: &[(u16, u16)]| super::kind(c, || false);
        assert_eq!(kind(&[(0x0C, 1), (0x0B, 5), (0xFF43, 0x202)]), Some(BtKind::Audio));
        // A mouse whose receiver adds keyboards; a keyboard that adds a mouse.
        assert_eq!(kind(&[(1, 2), (1, 6), (0x0C, 1)]), Some(BtKind::Mouse));
        assert_eq!(kind(&[(1, 6), (0x0C, 1), (1, 2)]), Some(BtKind::Keyboard));
        assert_eq!(kind(&[(1, 5)]), Some(BtKind::Gamepad));
        // An RGB controller.
        assert_eq!(kind(&[(0xFF00, 1), (0xFF00, 2)]), None);
        // A headset's receiver with only volume keys (and a keyboard for them): it plays and
        // records. A controller with a headphone jack is still a controller.
        assert_eq!(super::kind(&[(0x0C, 1), (1, 6)], || true), Some(BtKind::Audio));
        assert_eq!(super::kind(&[(1, 5)], || true), Some(BtKind::Gamepad));
        assert!(["USB Audio", "Blue Yeti", "HD Pro Webcam C920", "Fifine Mic"].iter().all(|n| not_worn(n)));
        assert!(!["OXS Storm G2", "Dynamic Headset", "Wireless Gaming Headset"].iter().any(|n| not_worn(n)));
        assert_eq!(vid_pid("USB\\VID_046D&PID_0AB5\\6&28CF390B&0&9"), Some((0x046D, 0x0AB5)));
    }

    #[test]
    fn batteries() {
        assert_eq!((volt_pct(4200), volt_pct(3400), volt_pct(3811), volt_pct(3835)), (100, 0, 50, 55));
        assert_eq!((adc_pct(4100), adc_pct(4030), adc_pct(3700), adc_pct(3300)), (100, 100, 57, 0));
        let r = |mv: u16, f: u8| {
            let mut r = [0u8; 16];
            r[..3].copy_from_slice(&[(mv >> 8) as u8, mv as u8, f]);
            r
        };
        assert_eq!(adc(r(3700, 1), 0, false), Some((57, false, false)));
        assert_eq!(adc(r(3700, 3), 0, false), Some((57, true, false)));
        assert_eq!(adc(r(0, 0x0F), 0, false), None); // off
        assert_eq!(adc(r(4000, 7), 0, false), Some((100, true, false))); // full
        assert_eq!(adc(r(3850, 1), 0x0A66, false), Some((50, false, false))); // a G533
        // A G733 just put on its charger reads 4129 mV: 21 %, not 100 %.
        assert_eq!(adc(r(4129, 3), 0x0AB5, false), Some((21, true, false)));
        assert_eq!(adc(r(3700, 1), 0x0AFE, false), Some((16, false, false)));
        assert_eq!(adc(r(4500, 3), 0x0AB5, false), Some((86, true, false)));
        assert_eq!(adc(r(4300, 3), 0x0AB5, true), Some((94, true, false)));
        assert_eq!(adc(r(4200, 3), 0x0B1F, true), Some((100, true, false)));
        // At 68 %: plugged in, the first reading (2 %) doesn't drop it; unplugged, the high
        // reading (100 %) doesn't lift it, nor any for a while; after a gap, as read.
        let at = |m: u64| Duration::from_secs(m * 60);
        let s = |p: u8, pc: bool, b: u8, bc: bool, mins: u64| settle(Some(((p, pc, false), at(mins), None)), (b, bc, false)).0;
        assert_eq!((s(68, false, 2, true, 1), s(68, true, 100, false, 1), s(68, true, 75, true, 1), s(40, true, 95, false, 30)), (68, 68, 75, 95));
        assert_eq!(settle(Some(((68, false, false), at(1), Some(at(20)))), (90, false, false)).0, 68);
        // In use a sag moves it a quarter of the way, and it comes back.
        assert_eq!((s(68, false, 60, false, 1), s(66, false, 70, false, 1), s(69, false, 70, false, 1), s(5, false, 0, false, 1)), (66, 67, 70, 3));
        assert_eq!(settle(None, (100, false, false)).0, 100);
        // Turned off and on again on its charger, however long after: it goes on from 45 %.
        assert_eq!(s(45, true, 2, true, 60), 45);
        assert_eq!((unified(64, 4, 0), unified(0, 2, 1)), ((64, false, false), (20, true, true)));
        assert_eq!(scale(128, 0, 255), 50);
        assert_eq!(scale(70, 0, 0), 70);
        assert_eq!(rk_query()[..8], [3, 0x22, 0x50, 0, 2, 0x4F, 0x81, 0]);
        // A reply read from an RK M3: 53 %, not charging.
        let mut r = [0u8; 64];
        r[..12].copy_from_slice(&[3, 0x50, 0, 0x0B, 2, 1, 0x35, 0x21, 7, 1, 0x30, 0x75]);
        assert_eq!(rk_parse(&r), Some((53, false, false)));
        r[6] = 0x80 | 90;
        assert_eq!(rk_parse(&r), Some((90, true, false)));
        r[5] = 0; // not an answer
        assert_eq!(rk_parse(&r), None);
    }

    #[test]
    fn on_its_cable() {
        let r = |name: &str, battery, now| (BtDevice { name: name.into(), connected: true, kind: BtKind::Mouse, battery, charging: now, approx: false }, now);
        // The receiver's row, not heard now, gives way to the cable's; another device's stays.
        let v = once(vec![r("Viper", Some(40), false), r("Viper", Some(42), true), r("K70", None, false)]);
        assert_eq!(v.iter().map(|d| (d.name.as_str(), d.battery)).collect::<Vec<_>>(), [("Viper", Some(42)), ("K70", None)]);
    }

    /// What this PC has: `cargo test -p lumbak-core peripherals_here -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn peripherals_here() {
        for d in usb_devices() {
            println!("{} {:04X}:{:04X} {:?}", d.usb, d.vid, d.pid, d.name);
            for c in &d.colls {
                println!("    {:04X}/{:04X} in {} out {} feat {} {}", c.page, c.usage, c.in_len, c.out_len, c.feat_len, c.inst);
            }
        }
        let t = Instant::now();
        let mut v = devices();
        pads(&mut v);
        println!("{:?}", t.elapsed());
        for d in v {
            println!("{d:?}");
        }
    }
}
