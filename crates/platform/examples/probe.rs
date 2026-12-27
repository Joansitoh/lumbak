//! Looks at what `lumbak-platform` sees, without touching anything:
//! `cargo run -p lumbak-platform --example probe -- wins`, or `-- watch 5` (seconds).

use lumbak_platform::wins;
use std::{collections::HashMap, time::Instant};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG, PostThreadMessageW, SetTimer, WM_APP, WM_TIMER};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("wins") => list(),
        Some("watch") => watch(args.get(1).and_then(|s| s.parse().ok()).unwrap_or(5)),
        _ => eprintln!("probe wins | watch <seconds>"),
    }
}

fn list() {
    let mut keys = HashMap::new();
    let t = Instant::now();
    let snap = wins::list_windows(&mut keys);
    let first = t.elapsed();
    let t = Instant::now();
    let snap2 = wins::list_windows(&mut keys);
    println!("{} windows, read in {first:.1?}, again in {:.1?}\n", snap2.windows.len(), t.elapsed());
    for w in &snap.windows {
        let state = if w.hwnd == snap.active { "front" } else if w.minimized { "min" } else { "" };
        println!("{:>10x} {state:5} {} | {}", w.hwnd, w.app, w.title.chars().take(40).collect::<String>());
    }
    println!();
    for b in wins::buttons(snap.windows, &[]) {
        println!("{:>3} {}", b.windows.len(), b.app);
    }
}

fn watch(seconds: u32) {
    /// As the program will: only a note for the loop, which does the reading.
    fn changed() {
        unsafe { _ = PostThreadMessageW(GetCurrentThreadId(), WM_APP, WPARAM(0), LPARAM(0)) };
    }
    let mut keys = HashMap::new();
    let mut last = wins::list_windows(&mut keys);
    let start = Instant::now();
    println!("hooks in: {}", wins::watch(changed));
    unsafe {
        let end = SetTimer(None, 0, seconds * 1000, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            if m.message == WM_TIMER && m.wParam.0 == end {
                return;
            }
            if m.message == WM_APP && m.hwnd.is_invalid() {
                let now = wins::list_windows(&mut keys);
                let front = now.windows.iter().find(|w| w.hwnd == now.active).map_or("(not in the list)", |w| &w.app);
                let what = if now == last { "same list" } else { "changed" };
                println!("{:>5} ms  {what}, {} windows, front: {front}", start.elapsed().as_millis(), now.windows.len());
                last = now;
            }
            DispatchMessageW(&m);
        }
    }
}
