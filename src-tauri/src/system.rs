//! System widget numbers: CPU, memory, battery, uptime, plus (on request) GPU, temperatures,
//! network and disk. Rates come from Windows performance counters (PDH), so they need two
//! samples: the first call of a group returns None for it.
//! The dock widgets share one sampler (every 2 s, while any window watches) and its history.
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};
use windows::Wdk::Graphics::Direct3D::*;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Performance::*;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::{GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::core::{HSTRING, w};
use crate::watch::Watchers;
use tauri::{AppHandle, Emitter, Webview};

#[derive(Serialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SystemStats {
    cpu: f64,
    ram_used: u64,
    ram_total: u64,
    battery: Option<f64>,
    charging: bool,
    uptime: u64, // s
    // "gpu"
    gpu: Option<f64>,
    gpu_name: Option<String>,
    gpu_mem_used: Option<u64>,
    gpu_mem_total: Option<u64>,
    gpu_temp: Option<f64>,
    gpu_fan: Option<u32>, // rpm
    // "temp"
    cpu_temp: Option<f64>,
    // "net", bytes/s
    net_down: Option<f64>,
    net_up: Option<f64>,
    // "disk"
    disk: Option<f64>, // % active
    disk_read: Option<f64>,
    disk_write: Option<f64>,
    disk_used: Option<u64>, // C:
    disk_total: Option<u64>,
}

/// Previous (idle, kernel, user) tick counts; kernel time includes idle.
static PREV: Mutex<Option<(u64, u64, u64)>> = Mutex::new(None);

fn ticks(f: FILETIME) -> u64 {
    (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64
}

fn cpu() -> f64 {
    let (mut i, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    if unsafe { GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u)) }.is_err() {
        return 0.0;
    }
    let cur = (ticks(i), ticks(k), ticks(u));
    let Some(p) = PREV.lock().unwrap().replace(cur) else { return 0.0 };
    let total = cur.1.saturating_sub(p.1) + cur.2.saturating_sub(p.2);
    let idle = cur.0.saturating_sub(p.0).min(total);
    if total == 0 { 0.0 } else { ((total - idle) as f64 / total as f64 * 100.0).round() }
}

/* ---------------- PDH ---------------- */

struct Pdh {
    q: PDH_HQUERY,
    c: HashMap<&'static str, PDH_HCOUNTER>,
}
unsafe impl Send for Pdh {}
static PDH: Mutex<Option<Pdh>> = Mutex::new(None);

const FMT: PDH_FMT = PDH_FMT(PDH_FMT_DOUBLE.0 | 0x8000); // | PDH_FMT_NOCAP100

/// English counter paths (the localized names differ per Windows language).
const COUNTERS: &[(&str, &str)] = &[
    ("gpu", r"\GPU Engine(*)\Utilization Percentage"),
    ("gpu", r"\GPU Adapter Memory(*)\Dedicated Usage"),
    ("temp", r"\Thermal Zone Information(*)\Temperature"),
    ("net", r"\Network Interface(*)\Bytes Received/sec"),
    ("net", r"\Network Interface(*)\Bytes Sent/sec"),
    ("disk", r"\PhysicalDisk(_Total)\% Idle Time"),
    ("disk", r"\PhysicalDisk(_Total)\Disk Read Bytes/sec"),
    ("disk", r"\PhysicalDisk(_Total)\Disk Write Bytes/sec"),
];

impl Pdh {
    fn new() -> Option<Pdh> {
        let mut q = PDH_HQUERY::default();
        (unsafe { PdhOpenQueryW(None, 0, &mut q) } == 0).then(|| Pdh { q, c: HashMap::new() })
    }
    fn want(&mut self, groups: &[String]) {
        for (g, path) in COUNTERS {
            if groups.iter().any(|w| w == g) && !self.c.contains_key(path) {
                let mut h = PDH_HCOUNTER::default();
                if unsafe { PdhAddEnglishCounterW(self.q, &HSTRING::from(*path), 0, &mut h) } == 0 {
                    self.c.insert(path, h);
                }
            }
        }
    }
    /// Every instance of a (wildcard) counter: (instance name, value).
    fn all(&self, path: &str) -> Vec<(String, f64)> {
        let Some(&h) = self.c.get(path) else { return vec![] };
        let (mut size, mut n) = (0u32, 0u32);
        unsafe { PdhGetFormattedCounterArrayW(h, FMT, &mut size, &mut n, None) };
        if size == 0 {
            return vec![];
        }
        // u64 buffer: the items hold f64s and pointers, so it must be 8-aligned.
        let mut buf = vec![0u64; (size as usize).div_ceil(8)];
        let items = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
        if unsafe { PdhGetFormattedCounterArrayW(h, FMT, &mut size, &mut n, Some(items)) } != 0 {
            return vec![];
        }
        (0..n as usize)
            .filter_map(|i| unsafe {
                let it = &*items.add(i);
                let ok = it.FmtValue.CStatus == PDH_CSTATUS_VALID_DATA || it.FmtValue.CStatus == PDH_CSTATUS_NEW_DATA;
                ok.then(|| (it.szName.to_string().unwrap_or_default(), it.FmtValue.Anonymous.doubleValue))
            })
            .collect()
    }
    fn sum(&self, path: &str) -> Option<f64> {
        let v = self.all(path);
        (!v.is_empty()).then(|| v.iter().map(|x| x.1).sum())
    }
}

/* ---------------- GPU (D3DKMT: what Task Manager reads) ---------------- */

struct Gpu {
    handle: u32,
    /// PDH instance names contain it, e.g. "luid_0x00000000_0x0000d1f2".
    luid: String,
    mem_total: u64,
}

/// The adapter with the most dedicated memory (the discrete GPU on laptops with two).
fn main_gpu() -> Option<&'static Gpu> {
    static G: OnceLock<Option<Gpu>> = OnceLock::new();
    G.get_or_init(|| unsafe {
        let mut e = D3DKMT_ENUMADAPTERS2::default();
        if D3DKMTEnumAdapters2(&mut e).is_err() || e.NumAdapters == 0 {
            return None;
        }
        let mut list = vec![D3DKMT_ADAPTERINFO::default(); e.NumAdapters as usize];
        e.pAdapters = list.as_mut_ptr();
        if D3DKMTEnumAdapters2(&mut e).is_err() {
            return None;
        }
        list.truncate(e.NumAdapters as usize);
        list.iter()
            .map(|a| {
                let mut seg = D3DKMT_SEGMENTSIZEINFO::default();
                let mut q = D3DKMT_QUERYADAPTERINFO {
                    hAdapter: a.hAdapter,
                    Type: KMTQAITYPE_GETSEGMENTSIZE,
                    pPrivateDriverData: &mut seg as *mut _ as _,
                    PrivateDriverDataSize: size_of::<D3DKMT_SEGMENTSIZEINFO>() as u32,
                };
                let _ = D3DKMTQueryAdapterInfo(&mut q);
                Gpu {
                    handle: a.hAdapter,
                    luid: format!("luid_0x{:08x}_0x{:08x}", a.AdapterLuid.HighPart as u32, a.AdapterLuid.LowPart),
                    mem_total: seg.DedicatedVideoMemorySize,
                }
            })
            .max_by_key(|g| g.mem_total)
            .filter(|g| g.mem_total > 0)
    })
    .as_ref()
}

fn gpu_name() -> Option<String> {
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1};
    static N: OnceLock<Option<String>> = OnceLock::new();
    N.get_or_init(|| unsafe {
        let f: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let mut best: Option<(usize, String)> = None;
        let mut i = 0;
        while let Ok(a) = f.EnumAdapters1(i) {
            let d = a.GetDesc1().ok()?;
            let name = String::from_utf16_lossy(&d.Description).trim_end_matches('\0').to_string();
            if best.as_ref().is_none_or(|b| d.DedicatedVideoMemory > b.0) {
                best = Some((d.DedicatedVideoMemory, name));
            }
            i += 1;
        }
        best.map(|b| b.1)
    })
    .clone()
}

fn gpu_perf(g: &Gpu) -> Option<D3DKMT_ADAPTER_PERFDATA> {
    let mut p = D3DKMT_ADAPTER_PERFDATA::default();
    let mut q = D3DKMT_QUERYADAPTERINFO {
        hAdapter: g.handle,
        Type: KMTQAITYPE_ADAPTERPERFDATA,
        pPrivateDriverData: &mut p as *mut _ as _,
        PrivateDriverDataSize: size_of::<D3DKMT_ADAPTER_PERFDATA>() as u32,
    };
    unsafe { D3DKMTQueryAdapterInfo(&mut q) }.is_ok().then_some(p)
}

/// Task Manager's GPU %: per engine, add up every process; the busiest engine wins.
fn gpu_usage(items: &[(String, f64)], luid: &str) -> Option<f64> {
    let mut per_engine: HashMap<&str, f64> = HashMap::new();
    for (name, v) in items {
        let name_l = name.as_str();
        if let Some(at) = name_l.to_ascii_lowercase().find(luid) {
            *per_engine.entry(&name_l[at..]).or_default() += v;
        }
    }
    per_engine.into_values().reduce(f64::max).map(|v| v.clamp(0., 100.).round())
}

/// ACPI thermal zones in Kelvin. ponytail: the only CPU temperature Windows exposes without a
/// kernel driver. Boards without a real sensor report a fixed 27.85 °C or nonsense below 20 °C: dropped.
fn cpu_temp(items: &[(String, f64)]) -> Option<f64> {
    items
        .iter()
        .map(|(_, k)| k - 273.15)
        .filter(|c| *c > 20. && *c < 125. && (c - 27.85).abs() > 0.05)
        .reduce(f64::max)
        .map(|c| (c * 10.).round() / 10.)
}

fn collect(want: &[String]) -> SystemStats {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    let _ = unsafe { GlobalMemoryStatusEx(&mut m) };
    let mut b = SYSTEM_POWER_STATUS::default();
    let has_batt = unsafe { GetSystemPowerStatus(&mut b) }.is_ok()
        && b.BatteryFlag != 128
        && b.BatteryFlag != 255
        && b.BatteryLifePercent <= 100;
    let mut s = SystemStats {
        cpu: cpu(),
        ram_used: m.ullTotalPhys.saturating_sub(m.ullAvailPhys),
        ram_total: m.ullTotalPhys,
        battery: has_batt.then(|| b.BatteryLifePercent as f64),
        charging: has_batt && b.ACLineStatus == 1,
        uptime: unsafe { GetTickCount64() } / 1000,
        ..Default::default()
    };
    let has = |g: &str| want.iter().any(|w| w == g);

    let mut lock = PDH.lock().unwrap();
    if lock.is_none() {
        *lock = Pdh::new();
    }
    if let Some(p) = lock.as_mut() {
        p.want(want);
        unsafe { PdhCollectQueryData(p.q) };
        if has("gpu") {
            if let Some(g) = main_gpu() {
                s.gpu = gpu_usage(&p.all(COUNTERS[0].1), &g.luid);
                s.gpu_mem_total = Some(g.mem_total);
                s.gpu_mem_used = p
                    .all(COUNTERS[1].1)
                    .into_iter()
                    .find(|(n, _)| n.to_ascii_lowercase().contains(&g.luid))
                    .map(|(_, v)| v as u64);
                if let Some(perf) = gpu_perf(g) {
                    s.gpu_temp = (perf.Temperature > 0).then(|| perf.Temperature as f64 / 10.);
                    s.gpu_fan = (perf.FanRPM > 0).then_some(perf.FanRPM);
                }
            }
            s.gpu_name = gpu_name();
        }
        if has("temp") {
            s.cpu_temp = cpu_temp(&p.all(COUNTERS[2].1));
        }
        if has("net") {
            s.net_down = p.sum(COUNTERS[3].1);
            s.net_up = p.sum(COUNTERS[4].1);
        }
        if has("disk") {
            s.disk = p.sum(COUNTERS[5].1).map(|idle| (100. - idle).clamp(0., 100.).round());
            s.disk_read = p.sum(COUNTERS[6].1);
            s.disk_write = p.sum(COUNTERS[7].1);
        }
    }
    drop(lock);

    if has("disk") {
        let (mut free, mut total) = (0u64, 0u64);
        if unsafe { GetDiskFreeSpaceExW(w!("C:\\"), None, Some(&mut total), Some(&mut free)) }.is_ok() {
            s.disk_used = Some(total - free);
            s.disk_total = Some(total);
        }
    }
    s
}

/// `want`: extra groups to read — "gpu", "temp", "net", "disk".
#[tauri::command]
pub async fn system_stats(want: Option<Vec<String>>) -> SystemStats {
    tauri::async_runtime::spawn_blocking(move || collect(&want.unwrap_or_default())).await.unwrap_or_default()
}

/// A sampler tick; `seq` lets a window that just subscribed drop what it already has.
#[derive(Serialize, Clone)]
pub struct Sample {
    seq: u64,
    #[serde(flatten)]
    stats: SystemStats,
}
/// The last 60 samples (two minutes), what system/View.svelte's SLOTS charts.
static HISTORY: Mutex<VecDeque<Sample>> = Mutex::new(VecDeque::new());
static WATCHERS: Watchers<()> = Watchers::new();

fn sampler(app: AppHandle) {
    let want = ["gpu", "temp", "net", "disk"].map(String::from);
    loop {
        let mut to: Vec<String> = WATCHERS.list(&app).into_iter().map(|w| w.0).collect();
        if to.is_empty() {
            if WATCHERS.done() {
                return;
            }
            continue; // someone subscribed just now
        }
        let stats = collect(&want);
        let sample = {
            let mut h = HISTORY.lock().unwrap();
            let seq = h.back().map_or(0, |s| s.seq + 1);
            if h.len() == 60 {
                h.pop_front();
            }
            h.push_back(Sample { seq, stats });
            h.back().unwrap().clone()
        };
        to.sort();
        to.dedup();
        for label in to {
            _ = app.emit_to(&label, "system", sample.clone());
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
}

/// Start receiving "system" samples (`id`: unique in this page); returns the history so far.
#[tauri::command]
pub fn system_watch(app: AppHandle, webview: Webview, id: u32) -> Vec<Sample> {
    if WATCHERS.add(webview.label(), id, ()) {
        std::thread::spawn(move || sampler(app));
    }
    HISTORY.lock().unwrap().iter().cloned().collect()
}

#[tauri::command]
pub fn system_unwatch(webview: Webview, id: u32) {
    WATCHERS.remove(webview.label(), id);
}

pub fn forget(label: &str) {
    WATCHERS.forget(label);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gpu_busiest_engine() {
        let l = "luid_0x00000000_0x0000d1f2";
        let it = |n: &str, v| (n.to_string(), v);
        let items = [
            it("pid_1_luid_0x00000000_0x0000D1F2_phys_0_eng_0_engtype_3D", 30.),
            it("pid_2_luid_0x00000000_0x0000D1F2_phys_0_eng_0_engtype_3D", 25.),
            it("pid_2_luid_0x00000000_0x0000D1F2_phys_0_eng_3_engtype_VideoDecode", 40.),
            it("pid_3_luid_0x00000000_0x0000AAAA_phys_0_eng_0_engtype_3D", 99.), // other GPU
        ];
        assert_eq!(gpu_usage(&items, l), Some(55.));
        assert_eq!(gpu_usage(&[], l), None);
    }
    #[test]
    fn thermal_zones() {
        assert_eq!(cpu_temp(&[("a".into(), 301.0)]), None); // the fake 27.85 °C
        assert_eq!(cpu_temp(&[("a".into(), 330.15), ("b".into(), 320.15)]), Some(57.0));
    }
    #[test]
    #[ignore]
    fn probe() {
        let w: Vec<String> = ["gpu", "temp", "net", "disk"].map(String::from).to_vec();
        collect(&w);
        std::thread::sleep(std::time::Duration::from_secs(1));
        let s = collect(&w);
        println!("PROBE {}", serde_json::to_string(&s).unwrap());
    }
}
