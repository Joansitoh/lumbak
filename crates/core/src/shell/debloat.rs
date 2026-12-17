//! Debloat: while lumbak runs, Windows' own Start (when lumbak's replaces it), search, widgets
//! and Copilot sit in efficiency mode, Task Manager's (lowest priority, EcoQoS, their memory the
//! first to go) with their memory given back, and Windows' search can leave Bing out. All of it
//! goes back when lumbak quits. Stopping them is no use: Explorer starts Start's and search's
//! hosts again within 3 s. In efficiency mode they stay, still work, and cost next to nothing; a
//! crash leaves nothing broken (Bing's values are put back on the next start or quit).
//!
//! One thread waits on the processes it lightened (no polling): when one ends (Explorer
//! restarted, an update), it looks again 3 s later and lightens the new one.

use std::sync::Mutex;
use std::time::Duration;
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, REG_DWORD};
use windows::Win32::System::Threading::{
    CreateEventW, IDLE_PRIORITY_CLASS, INFINITE, MEMORY_PRIORITY_INFORMATION, MEMORY_PRIORITY_NORMAL, MEMORY_PRIORITY_VERY_LOW,
    NORMAL_PRIORITY_CLASS, OpenProcess, PROCESS_POWER_THROTTLING_CURRENT_VERSION, PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
    PROCESS_POWER_THROTTLING_STATE, PROCESS_SET_INFORMATION, PROCESS_SET_QUOTA, PROCESS_TERMINATE, ProcessMemoryPriority,
    ProcessPowerThrottling, SetEvent, SetPriorityClass, SetProcessInformation, SetProcessWorkingSetSize, PROCESS_SYNCHRONIZE,
    TerminateProcess, WaitForMultipleObjects,
};
use windows::core::HSTRING;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Opts {
    pub start: bool,
    pub search: bool,
    pub widgets: bool,
    pub copilot: bool,
    pub bing: bool,
}

/// Each switch's processes (their children too: the web views they draw with).
const GROUPS: [&[&str]; 4] = [&["StartMenuExperienceHost.exe"], &["SearchHost.exe"], &["Widgets.exe", "WidgetService.exe"], &["Copilot.exe"]];

/// What `s` asks for. Windows' Start only while lumbak's replaces it (else it's the one opened).
pub fn opts(s: &crate::settings::Settings) -> Opts {
    Opts { start: s.debloat_start && s.start_menu != "windows", search: s.debloat_search, widgets: s.debloat_widgets, copilot: s.debloat_copilot, bing: s.debloat_bing }
}

fn wants(o: &Opts) -> [bool; 4] {
    [o.start, o.search, o.widgets, o.copilot]
}

/// None: nothing asked yet, or put back (quitting).
static WANT: Mutex<Option<Opts>> = Mutex::new(None);
/// Wakes the thread for a new `WANT` (a HANDLE, as isize: shared between threads).
static WAKE: Mutex<isize> = Mutex::new(0);

/// Do what `o` asks from now on (startup, settings changed).
pub fn set(o: Opts) {
    *WANT.lock().unwrap() = Some(o);
    bing(o.bing);
    let mut wake = WAKE.lock().unwrap();
    if *wake == 0 {
        let Ok(e) = (unsafe { CreateEventW(None, false, false, None) }) else { return };
        *wake = e.0 as isize;
        std::thread::spawn(watch);
    }
    unsafe { _ = SetEvent(HANDLE(*wake as _)) };
}

/// Everything back as Windows had it (quitting, a crash, `--restore-taskbar`). Quick: a few
/// calls per process and the registry.
pub fn restore() {
    let mut want = WANT.lock().unwrap(); // held: the thread can't lighten one again meanwhile
    *want = None;
    for g in GROUPS {
        for pid in pids(g) {
            lighten(pid, false);
        }
    }
    bing(false);
}

fn watch() {
    let mut was = [false; 4];
    loop {
        let want_now = WANT.lock().unwrap();
        let Some(o) = *want_now else { return };
        let want = wants(&o);
        let mut roots = Vec::new();
        for (i, g) in GROUPS.iter().enumerate() {
            if want[i] || was[i] {
                for pid in pids(g) {
                    lighten(pid, want[i]);
                }
            }
            if want[i] {
                roots.extend(procs().into_iter().filter(|p| g.iter().any(|n| p.2.eq_ignore_ascii_case(n))).map(|p| p.0));
            }
        }
        was = want;
        drop(want_now);
        let mut handles = vec![HANDLE(*WAKE.lock().unwrap() as _)];
        handles.extend(roots.iter().take(63).filter_map(|&pid| unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid).ok() }));
        let r = unsafe { WaitForMultipleObjects(&handles, false, INFINITE) };
        for h in &handles[1..] {
            unsafe { _ = CloseHandle(*h) };
        }
        if r != WAIT_OBJECT_0 {
            std::thread::sleep(Duration::from_secs(3)); // one ended: Explorer starts it again
        }
    }
}

/// (pid, parent, exe name) of every process.
fn procs() -> Vec<(u32, u32, String)> {
    let mut out = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut ok = Process32FirstW(snap, &mut e).is_ok();
        while ok {
            let n = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
            out.push((e.th32ProcessID, e.th32ParentProcessID, String::from_utf16_lossy(&e.szExeFile[..n])));
            ok = Process32NextW(snap, &mut e).is_ok();
        }
        _ = CloseHandle(snap);
    }
    out
}

/// The processes named `names` and everything they started (their web views' processes).
/// ponytail: by parent pid alone; a pid reused after its parent died could pull in a stranger
/// (only into efficiency mode). Check creation times if that ever shows.
fn pids(names: &[&str]) -> Vec<u32> {
    let all = procs();
    let mut out: Vec<u32> = all.iter().filter(|p| names.iter().any(|n| p.2.eq_ignore_ascii_case(n))).map(|p| p.0).collect();
    loop {
        let more: Vec<u32> = all.iter().filter(|p| out.contains(&p.1) && !out.contains(&p.0) && p.0 != 0).map(|p| p.0).collect();
        if more.is_empty() {
            return out;
        }
        out.extend(more);
    }
}

/// Into efficiency mode with its memory given back, or out of it.
fn lighten(pid: u32, on: bool) {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_SET_INFORMATION | PROCESS_SET_QUOTA, false, pid) else { return };
        let speed = if on { PROCESS_POWER_THROTTLING_EXECUTION_SPEED } else { 0 };
        let eco = PROCESS_POWER_THROTTLING_STATE { Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION, ControlMask: speed, StateMask: speed };
        _ = SetProcessInformation(h, ProcessPowerThrottling, &eco as *const _ as _, size_of_val(&eco) as u32);
        let mem = MEMORY_PRIORITY_INFORMATION { MemoryPriority: if on { MEMORY_PRIORITY_VERY_LOW } else { MEMORY_PRIORITY_NORMAL } };
        _ = SetProcessInformation(h, ProcessMemoryPriority, &mem as *const _ as _, size_of_val(&mem) as u32);
        _ = SetPriorityClass(h, if on { IDLE_PRIORITY_CLASS } else { NORMAL_PRIORITY_CLASS });
        if on {
            _ = SetProcessWorkingSetSize(h, usize::MAX, usize::MAX); // its pages out of RAM
        }
        _ = CloseHandle(h);
    }
}

/// One switch's processes now, in MB, as Task Manager shows them: `full`, their private memory
/// (its "Commit size": what they'd take in RAM, awake); `ram`, what of it is in RAM ("Memory").
/// `rested`: lumbak has them in efficiency mode (then `full - ram` is what it freed).
#[derive(Clone, Copy, Debug, Default, serde::Serialize)]
pub struct Use {
    pub running: bool,
    pub rested: bool,
    pub full: u32,
    pub ram: u32,
}

impl Use {
    /// What lumbak frees now.
    pub fn freed(&self) -> u32 {
        if self.rested { self.full.saturating_sub(self.ram) } else { 0 }
    }
}

/// Each switch's processes now (`Opts`' order: Start, search, widgets, Copilot). ~1 ms.
pub fn usage() -> [Use; 4] {
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX2};
    use windows::Win32::System::Threading::{GetPriorityClass, PROCESS_QUERY_LIMITED_INFORMATION};
    GROUPS.map(|g| {
        let mut u = Use::default();
        for pid in pids(g) {
            unsafe {
                let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { continue };
                let mut m = PROCESS_MEMORY_COUNTERS_EX2 { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32, ..Default::default() };
                if GetProcessMemoryInfo(h, &mut m as *mut _ as *mut PROCESS_MEMORY_COUNTERS, m.cb).is_ok() {
                    // The group's own process decides (its web views inherit its priority).
                    if !u.running {
                        u.rested = GetPriorityClass(h) == IDLE_PRIORITY_CLASS.0;
                    }
                    u.running = true;
                    u.full += (m.PrivateUsage >> 20) as u32;
                    u.ram += (m.PrivateWorkingSetSize >> 20) as u32;
                }
                _ = CloseHandle(h);
            }
        }
        u
    })
}

/* ---------------- Bing in Windows' search ---------------- */

/// Windows 10's switch, and the policy Windows 11's search reads.
const VALUES: [(&str, &str, u32); 2] = [
    (r"Software\Microsoft\Windows\CurrentVersion\Search", "BingSearchEnabled", 0),
    (r"Software\Policies\Microsoft\Windows\Explorer", "DisableSearchBoxSuggestions", 1),
];

/// What the values were before lumbak changed them ("-": none), so a crash can't keep them.
fn state_file() -> std::path::PathBuf {
    std::env::temp_dir().join("lumbak-bing-state")
}

fn get(key: &str, name: &str) -> Option<u32> {
    let (mut v, mut n) = (0u32, 4u32);
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name), RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)) };
    r.is_ok().then_some(v)
}

fn put(key: &str, name: &str, v: Option<u32>) {
    unsafe {
        match v {
            Some(v) => _ = RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name), REG_DWORD.0, Some(&v as *const _ as _), 4),
            None => _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name)),
        }
    }
}

/// Bing out of Windows' search (`off`), or back as it was. Windows' search reads these when it
/// starts: it's restarted (Explorer starts it again at once) only if something changed.
fn bing(off: bool) {
    let file = state_file();
    let changed = if off {
        if !file.exists() {
            let was: Vec<String> = VALUES.iter().map(|(k, n, _)| get(k, n).map_or("-".into(), |v| v.to_string())).collect();
            if std::fs::write(&file, was.join(",")).is_err() {
                return; // nowhere to keep them: don't change them
            }
        }
        let mut changed = false;
        for (k, n, v) in VALUES {
            if get(k, n) != Some(v) {
                put(k, n, Some(v));
                changed = true;
            }
        }
        changed
    } else {
        let Ok(was) = std::fs::read_to_string(&file) else { return };
        for ((k, n, _), w) in VALUES.iter().zip(was.split(',')) {
            put(k, n, w.parse().ok());
        }
        _ = std::fs::remove_file(&file);
        true
    };
    if changed {
        for p in procs().into_iter().filter(|p| p.2.eq_ignore_ascii_case("SearchHost.exe")) {
            unsafe {
                if let Ok(h) = OpenProcess(PROCESS_TERMINATE, false, p.0) {
                    _ = TerminateProcess(h, 0);
                    _ = CloseHandle(h);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lightens this machine's Windows search for a moment and puts it back. `cargo test -p lumbak-core debloat -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn lightens_and_restores() {
        let p = pids(GROUPS[1]);
        assert!(!p.is_empty(), "Windows' search isn't running");
        for &pid in &p {
            lighten(pid, true);
        }
        println!("lightened {} processes of SearchHost", p.len());
        for &pid in &p {
            lighten(pid, false);
        }
    }
}
