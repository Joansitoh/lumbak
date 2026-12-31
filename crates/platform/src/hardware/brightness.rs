//! How bright the screens are, 0 to 100: a laptop's own panel through WMI, the others through DDC/CI, the wire on
//! which a monitor takes orders from the PC. From v1's `sources/display.rs`.
//!
//! - **What blocks**: [`list`], and for long: a DDC/CI call takes 54 ms here (Windows waits that long for the
//!   monitor, and says so in its documentation), one per monitor. On a worker thread, never the loop's.
//! - **[`set`] doesn't block**: it leaves the value and returns. A thread that lives only while there is something to
//!   set takes the newest, so a slider may call it on every move of the pointer: what the monitor is too slow for is
//!   skipped, and the last value always arrives.
//! - **Many monitors have none** (no DDC/CI, or turned off in their own menu; TVs, most often): [`Screen::percent`] is
//!   None and [`set`] does nothing.
//! - Windows doesn't tell when someone turns a monitor's own knob: read [`list`] when the panel opens.
//!
//! The laptop's half was written without a laptop: on a desktop its reading was asked and answered "none", and
//! its order was filled in but never sent.

use std::sync::Mutex;
use windows::Win32::Devices::Display::{
    DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, DISPLAYCONFIG_DEVICE_INFO_HEADER,
    DISPLAYCONFIG_DEVICE_INFO_TYPE, DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED,
    DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_UDI_EMBEDDED,
    DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_SOURCE_DEVICE_NAME, DISPLAYCONFIG_TARGET_DEVICE_NAME, DestroyPhysicalMonitors,
    DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes, GetMonitorBrightness, GetNumberOfPhysicalMonitorsFromHMONITOR,
    GetPhysicalMonitorsFromHMONITOR, PHYSICAL_MONITOR, QDC_ONLY_ACTIVE_PATHS, QueryDisplayConfig, SetMonitorBrightness,
};
use windows::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS, LPARAM, LUID, RECT};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO, MONITORINFOEXW};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, CoSetProxyBlanket, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::System::Wmi::{
    IWbemClassObject, IWbemLocator, IWbemServices, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY,
    WBEM_FLAG_RETURN_WBEM_COMPLETE, WBEM_GENERIC_FLAG_TYPE, WbemLocator,
};
use windows::core::{BOOL, BSTR, Error, PCWSTR, Result, w};

/// One monitor on the desktop.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Screen {
    /// Windows' name for its place on the desktop (`\\.\DISPLAY1`, what `GetMonitorInfoW` gives): for [`set`]. Another
    /// monitor may have it after one is plugged in or out.
    pub id: String,
    /// The monitor's own ("DELL U2720Q"). Empty: neither it nor Windows says.
    pub name: String,
    /// A laptop's own panel.
    pub internal: bool,
    /// How bright it is. None: it can't be read, so it can't be set.
    pub percent: Option<u8>,
}

/// Every monitor on the desktop, in Windows' order, with its brightness now. Blocks: 54 ms for each one
/// that answers, 2 for one that has none (118 ms for two and one); a laptop's panel, some 40.
pub fn list() -> Vec<Screen> {
    let targets = targets();
    monitors()
        .into_iter()
        .map(|(h, id)| {
            let t = targets.iter().find(|t| t.gdi == id);
            let internal = t.is_some_and(|t| t.internal);
            let percent = Knob::open(h, internal).and_then(|k| k.read()).map(|r| r.percent());
            Screen { id, name: t.map(|t| t.name.clone()).unwrap_or_default(), internal, percent }
        })
        .collect()
}

/// The [`Screen::id`] of the monitor a window is on. Empty: Windows doesn't say. It doesn't block.
pub fn of(window: isize) -> String {
    let on = crate::wins::monitor(window);
    monitors().into_iter().find(|(h, _)| h.0 as isize == on).map(|(_, id)| id).unwrap_or_default()
}

/// What is left to set, and whether a thread is at it.
struct Wanted {
    /// Screen and percent: one per screen, the newest.
    left: Vec<(String, u8)>,
    busy: bool,
}

impl Wanted {
    fn put(&mut self, id: &str, percent: u8) {
        match self.left.iter_mut().find(|(i, _)| i == id) {
            Some((_, p)) => *p = percent,
            None => self.left.push((id.into(), percent)),
        }
    }

    /// The next one, the screen that has waited longest. None: nothing is left, and the thread that asked must end.
    fn take(&mut self) -> Option<(String, u8)> {
        self.busy = !self.left.is_empty();
        self.busy.then(|| self.left.remove(0))
    }
}

static WANTED: Mutex<Wanted> = Mutex::new(Wanted { left: Vec::new(), busy: false });

/// Make screen `id` (of [`list`]) `percent` bright, 0 to 100. From any thread, as often as wanted: it returns at once,
/// and of the values that come while the monitor is busy only the newest is set.
/// A monitor takes one every 54 ms, after some 60 to open it when a drag begins.
///
/// Nothing says whether the monitor obeyed: [`list`] does.
pub fn set(id: &str, percent: u8) {
    let mut wanted = WANTED.lock().unwrap();
    wanted.put(id, percent.min(100));
    if !std::mem::replace(&mut wanted.busy, true) {
        lumbak_core::aside::spawn(work);
    }
}

/// Set what is wanted until nothing is.
fn work() {
    // The screens of this drag, open, with the values they take. None: it has no brightness, don't ask again.
    let mut open: Vec<(String, Option<(Knob, Range)>)> = Vec::new();
    loop {
        // Its own line: the lock must not be held while the monitor works.
        let next = WANTED.lock().unwrap().take();
        let Some((id, percent)) = next else { return };
        let at = open.iter().position(|(i, _)| *i == id).unwrap_or_else(|| {
            open.push((id.clone(), knob(&id)));
            open.len() - 1
        });
        if let Some((knob, range)) = &open[at].1 {
            knob.set(range.raw(percent));
        }
    }
}

/// A single request can be cancelled while the monitor answers.
pub(crate) fn adjust(id: &str, change: impl FnOnce(u8) -> Option<u8>) -> bool {
    let Some((knob, range)) = knob(id) else { return false };
    let Some(percent) = change(range.percent()) else { return false };
    knob.set(range.raw(percent));
    true
}

fn knob(id: &str) -> Option<(Knob, Range)> {
    let (h, _) = monitors().into_iter().find(|(_, i)| i == id)?;
    let knob = Knob::open(h, targets().iter().any(|t| t.gdi == id && t.internal))?;
    let range = knob.read()?;
    Some((knob, range))
}

/// The brightness as a monitor counts it.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Range {
    min: u32,
    now: u32,
    /// More than `min`.
    max: u32,
}

impl Range {
    fn percent(&self) -> u8 {
        let span = self.max - self.min;
        ((self.now.clamp(self.min, self.max) - self.min) as f32 / span as f32 * 100.0).round() as u8
    }

    fn raw(&self, percent: u8) -> u32 {
        self.min + ((self.max - self.min) as f32 * percent.min(100) as f32 / 100.0).round() as u32
    }
}

/// What turns a screen's brightness.
enum Knob {
    /// DDC/CI. Several when the desktop is duplicated on them.
    // ponytail: only the first one is read and set; the others when somebody asks for it.
    Wire(Vec<PHYSICAL_MONITOR>),
    /// WMI, for the laptop's panel.
    Panel(IWbemServices),
}

impl Knob {
    fn open(h: HMONITOR, internal: bool) -> Option<Knob> {
        if internal {
            return wmi().ok().map(Knob::Panel);
        }
        unsafe {
            let mut n = 0;
            GetNumberOfPhysicalMonitorsFromHMONITOR(h, &mut n).ok()?;
            let mut all = vec![PHYSICAL_MONITOR::default(); n as usize];
            GetPhysicalMonitorsFromHMONITOR(h, &mut all).ok()?;
            (!all.is_empty()).then_some(Knob::Wire(all))
        }
    }

    fn read(&self) -> Option<Range> {
        let r = match self {
            Knob::Wire(all) => {
                let ask = || {
                    let mut r = Range { min: 0, now: 0, max: 0 };
                    let ok = unsafe { GetMonitorBrightness(all[0].hPhysicalMonitor, &mut r.min, &mut r.now, &mut r.max) };
                    (ok != 0).then_some(r)
                };
                // Twice: the wire loses an answer now and then (v1 saw it).
                ask().or_else(ask)?
            }
            Knob::Panel(wmi) => Range { min: 0, now: panel(wmi).ok()?, max: 100 },
        };
        (r.max > r.min).then_some(r)
    }

    fn set(&self, raw: u32) {
        match self {
            Knob::Wire(all) => unsafe { _ = SetMonitorBrightness(all[0].hPhysicalMonitor, raw) },
            Knob::Panel(wmi) => _ = set_panel(wmi, raw as u8),
        }
    }
}

impl Drop for Knob {
    fn drop(&mut self) {
        if let Knob::Wire(all) = self {
            unsafe { _ = DestroyPhysicalMonitors(all) };
        }
    }
}

// ---- Which monitors there are

/// Every monitor on the desktop and its name there.
fn monitors() -> Vec<(HMONITOR, String)> {
    unsafe extern "system" fn each(h: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> BOOL {
        unsafe { &mut *(out.0 as *mut Vec<HMONITOR>) }.push(h);
        true.into()
    }
    let mut all: Vec<HMONITOR> = Vec::new();
    unsafe { _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&raw mut all as isize)) };
    let name = |h| {
        let mut m = MONITORINFOEXW::default();
        m.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        unsafe { GetMonitorInfoW(h, (&raw mut m).cast::<MONITORINFO>()) }.as_bool().then(|| text(&m.szDevice))
    };
    all.into_iter().filter_map(|h| Some((h, name(h)?))).collect()
}

fn text(s: &[u16]) -> String {
    String::from_utf16_lossy(&s[..s.iter().position(|&c| c == 0).unwrap_or(s.len())])
}

/// What is at the end of the cable of a place on the desktop.
struct Target {
    gdi: String,
    name: String,
    internal: bool,
}

fn targets() -> Vec<Target> {
    fn header<T>(kind: DISPLAYCONFIG_DEVICE_INFO_TYPE, adapter: LUID, id: u32) -> DISPLAYCONFIG_DEVICE_INFO_HEADER {
        DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type: kind, size: size_of::<T>() as u32, adapterId: adapter, id }
    }
    unsafe {
        let paths = loop {
            let (mut n, mut m) = (0, 0);
            if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut n, &mut m) != ERROR_SUCCESS {
                return Vec::new();
            }
            let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); n as usize];
            let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); m as usize];
            match QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut n, paths.as_mut_ptr(), &mut m, modes.as_mut_ptr(), None) {
                ERROR_SUCCESS => {
                    paths.truncate(n as usize);
                    break paths;
                }
                ERROR_INSUFFICIENT_BUFFER => {} // one was plugged in between the two calls
                _ => return Vec::new(),
            }
        };
        let read = |p: &DISPLAYCONFIG_PATH_INFO| {
            let (from, to) = (&p.sourceInfo, &p.targetInfo);
            let mut s = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
                header: header::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>(DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, from.adapterId, from.id),
                ..Default::default()
            };
            if DisplayConfigGetDeviceInfo(&mut s.header) != 0 {
                return None;
            }
            let mut t = DISPLAYCONFIG_TARGET_DEVICE_NAME {
                header: header::<DISPLAYCONFIG_TARGET_DEVICE_NAME>(DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, to.adapterId, to.id),
                ..Default::default()
            };
            let named = DisplayConfigGetDeviceInfo(&mut t.header) == 0;
            let plug = if named { t.outputTechnology } else { to.outputTechnology };
            let internal = [
                DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL,
                DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED,
                DISPLAYCONFIG_OUTPUT_TECHNOLOGY_UDI_EMBEDDED,
                DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS,
            ]
            .contains(&plug);
            // Empty when it failed.
            Some(Target { gdi: text(&s.viewGdiDeviceName), name: text(&t.monitorFriendlyDeviceName), internal })
        };
        paths.iter().filter_map(read).collect()
    }
}

// ---- The laptop's panel
//
// WMI and not the documented `IOCTL_VIDEO_SET_DISPLAY_BRIGHTNESS`: that one takes only the levels the firmware lists,
// and Microsoft's page for it sends whoever reads it to WMI.

fn wmi() -> Result<IWbemServices> {
    crate::status::com();
    unsafe {
        let at: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
        let none = BSTR::new();
        let wmi = at.ConnectServer(&BSTR::from(r"root\WMI"), &none, &none, &none, 0, &none, None)?;
        // 10: RPC_C_AUTHN_WINNT, 0: RPC_C_AUTHZ_NONE (a whole feature of the crate for two numbers).
        CoSetProxyBlanket(&wmi, 10, 0, PCWSTR::null(), RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE, None, EOAC_NONE)?;
        Ok(wmi)
    }
}

/// The first row of a query. An error when there is none.
// ponytail: a laptop with two panels moves the first one only; WMI's `InstanceName` tells them apart.
fn first(wmi: &IWbemServices, query: &str) -> Result<IWbemClassObject> {
    unsafe {
        let rows = wmi.ExecQuery(&BSTR::from("WQL"), &BSTR::from(query), WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY, None)?;
        let (mut row, mut n) = ([None], 0);
        rows.Next(5000, &mut row, &mut n).ok()?; // ms
        let [row] = row;
        row.ok_or_else(Error::empty)
    }
}

fn value(row: &IWbemClassObject, name: PCWSTR) -> Result<VARIANT> {
    let mut v = VARIANT::default();
    unsafe { row.Get(name, 0, &mut v, None, None)? };
    Ok(v)
}

fn panel(wmi: &IWbemServices) -> Result<u32> {
    let row = first(wmi, "SELECT CurrentBrightness FROM WmiMonitorBrightness WHERE Active=TRUE")?;
    u32::try_from(&value(&row, w!("CurrentBrightness"))?)
}

fn set_panel(wmi: &IWbemServices, percent: u8) -> Result<()> {
    let row = first(wmi, "SELECT * FROM WmiMonitorBrightnessMethods WHERE Active=TRUE")?;
    let path = BSTR::try_from(&value(&row, w!("__PATH"))?)?;
    let args = order(wmi, percent)?;
    unsafe { wmi.ExecMethod(&path, &BSTR::from("WmiSetBrightness"), WBEM_GENERIC_FLAG_TYPE(0), None, &args, None, None) }
}

/// The parameters of `WmiSetBrightness`.
fn order(wmi: &IWbemServices, percent: u8) -> Result<IWbemClassObject> {
    unsafe {
        let (mut class, mut takes) = (None, None);
        wmi.GetObject(&BSTR::from("WmiMonitorBrightnessMethods"), WBEM_FLAG_RETURN_WBEM_COMPLETE, None, Some(&mut class), None)?;
        class.ok_or_else(Error::empty)?.GetMethod(w!("WmiSetBrightness"), 0, &mut takes, std::ptr::null_mut())?;
        let args = takes.ok_or_else(Error::empty)?.SpawnInstance(0)?;
        // Seconds, a uint32: WMI takes those as VT_I4. The brightness is a uint8 (VT_UI1).
        args.Put(w!("Timeout"), 0, &VARIANT::from(0i32), 0)?;
        args.Put(w!("Brightness"), 0, &VARIANT::from(percent), 0)?;
        Ok(args)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_and_back() {
        let r = |min, now, max| Range { min, now, max };
        assert_eq!(r(0, 53, 100).percent(), 53);
        assert_eq!([0, 53, 100, 200].map(|p| r(0, 0, 100).raw(p)), [0, 53, 100, 100]);
        // One that counts another way, and one that says a value out of its own range.
        assert_eq!((r(20, 70, 120).percent(), r(20, 0, 120).raw(50)), (50, 70));
        assert_eq!((r(0, 300, 255).percent(), r(10, 0, 255).percent()), (100, 0));
        assert_eq!((r(0, 128, 255).percent(), r(0, 0, 255).raw(50)), (50, 128));
        // Every percent comes back the same from a monitor that counts finer.
        assert!((0..=100).all(|p| { let x = r(0, 0, 255); r(0, x.raw(p), 255).percent() == p }));
    }

    #[test]
    fn only_the_newest_waits() {
        let mut w = Wanted { left: Vec::new(), busy: true };
        [10, 20, 30].into_iter().for_each(|p| w.put("a", p));
        w.put("b", 5);
        assert_eq!(w.take(), Some(("a".into(), 30)));
        // A screen dragged without rest doesn't keep the other from its turn.
        w.put("a", 40);
        assert_eq!(w.take(), Some(("b".into(), 5)));
        assert_eq!(w.take(), Some(("a".into(), 40)));
        assert!(w.busy);
        assert_eq!(w.take(), None);
        assert!(!w.busy); // the next `set` starts a thread
    }
}
