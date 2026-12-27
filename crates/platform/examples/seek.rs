//! What it costs to look for files in Windows' index and for the settings inside a page, with no window:
//! `cargo run --release -p lumbak-platform --example seek`. It asks for words that nobody has in a name, and says only
//! times, how many and memory: never what is found.

use lumbak_core::search::Started;
use lumbak_platform::seek::{Options, Seeker};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::Threading::GetCurrentProcess;

/// The memory of this process that is only its own, in MB.
fn own() -> f64 {
    let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
    let size = size_of_val(&m) as u32;
    _ = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut m as *mut _ as *mut PROCESS_MEMORY_COUNTERS, size) };
    m.PrivateUsage as f64 / 1048576.0
}

static TOLD: OnceLock<Mutex<Sender<Instant>>> = OnceLock::new();

fn main() {
    let (to, told): (_, Receiver<Instant>) = channel();
    _ = TOLD.set(Mutex::new(to));
    eprintln!("at rest: {:.1} MB of its own", own());
    for turn in 1..=3 {
        let seeker = Seeker::new(Options { windows: true }, Started::default(), || _ = TOLD.get().unwrap().lock().unwrap().send(Instant::now()));
        for typed in ["zqxj", "zqxjk", "zqxjkv", "settings", "a"] {
            let begun = Instant::now();
            seeker.ask(typed);
            let mut said = Vec::new();
            while let Ok(at) = told.recv_timeout(Duration::from_secs(5)) {
                let Some(found) = seeker.found() else { continue };
                said.push(format!("{:.0} ms: {} settings, {} files", (at - begun).as_secs_f64() * 1e3, found.settings.len(), found.files.len()));
                if !found.more {
                    break;
                }
            }
            eprintln!("  \"{typed}\": {}", said.join("; "));
        }
        eprintln!("menu {turn} open: {:.1} MB", own());
        drop(seeker);
        std::thread::sleep(Duration::from_millis(500));
        eprintln!("menu {turn} closed: {:.1} MB", own());
    }
}
