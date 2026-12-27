//! The three status icons as `lumbak-platform` reads them, without touching anything:
//! `cargo run -p lumbak-platform --example status`, or `-- watch 10` (seconds).

use lumbak_platform::status::{self, What};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Instant;
use windows::Win32::Foundation::{CloseHandle, LPARAM, WPARAM};
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, PostThreadMessageW, SetTimer, WM_APP, WM_TIMER};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => [What::Network, What::Battery, What::Sound].into_iter().for_each(show),
        Some("watch") => watch(args.get(1).and_then(|s| s.parse().ok()).unwrap_or(10)),
        _ => eprintln!("status | status watch <seconds>"),
    }
}

fn show(what: What) {
    let t = Instant::now();
    let (value, look) = match what {
        What::Network => {
            let n = status::network();
            (format!("{n:?}"), Some((status::network_glyph(&n), status::network_tooltip(&n))))
        }
        What::Battery => {
            let b = status::battery();
            (format!("{b:?}"), b.map(|b| (status::battery_glyph(&b), status::battery_tooltip(&b))))
        }
        What::Sound => {
            let s = status::sound();
            (format!("{s:?}"), s.map(|s| (status::sound_glyph(&s), status::sound_tooltip(&s))))
        }
    };
    let took = t.elapsed();
    let look = look.map_or("no icon".into(), |(glyph, tip)| format!("U+{:04X} {tip:?}", glyph as u32));
    println!("{what:?}: {value}\n    {look}, read in {took:.1?}");
}

fn watch(seconds: u32) {
    /// The thread with the loop: `changed` runs on others.
    static LOOP: AtomicU32 = AtomicU32::new(0);
    /// As the program will: only a note for the loop.
    fn changed(what: What) {
        unsafe { _ = PostThreadMessageW(LOOP.load(Relaxed), WM_APP, WPARAM(what as usize), LPARAM(0)) };
    }
    unsafe {
        LOOP.store(GetCurrentThreadId(), Relaxed);
        // Also makes this thread's message queue, before anything is posted to it.
        SetTimer(None, 0, seconds * 1000, None);
        let start = Instant::now();
        let before = threads();
        let ok = status::watch(changed);
        println!("watching: {ok}, set up in {:.1?}, threads: {before} before, {} after", start.elapsed(), threads());
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 && m.message != WM_TIMER {
            if m.message == WM_APP {
                print!("{:>5} ms  ", start.elapsed().as_millis());
                show([What::Network, What::Battery, What::Sound][m.wParam.0]);
            }
        }
        println!("{} threads at the end", threads());
    }
}

/// How many threads this process has.
fn threads() -> usize {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0).expect("the threads");
        let mut t = THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..Default::default() };
        let (mut n, mut more) = (0, Thread32First(snap, &mut t).is_ok());
        while more {
            n += (t.th32OwnerProcessID == std::process::id()) as usize;
            more = Thread32Next(snap, &mut t).is_ok();
        }
        _ = CloseHandle(snap);
        n
    }
}
