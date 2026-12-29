//! What is playing as `lumbak-platform` reads it, and a line at each change, without touching anything:
//! `cargo run -p lumbak-platform --example media`, or `-- 60` (seconds; 20 by default). It ends with what the whole
//! run cost, and what its last 10 s did: at rest if no line came in them.

use lumbak_platform::media;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::Arc;
use std::time::Instant;
use windows::Win32::Foundation::{CloseHandle, HANDLE, LPARAM, WPARAM};
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::Threading::{GetCurrentProcess, GetCurrentThreadId};
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, PM_REMOVE, PeekMessageW, PostThreadMessageW, SetTimer, WM_APP, WM_TIMER};

/// The thread with the loop: `changed` runs on others.
static LOOP: AtomicU32 = AtomicU32::new(0);
/// How often `changed` was called.
static TOLD: AtomicU32 = AtomicU32::new(0);

/// As the program will: only a note for the loop.
fn changed() {
    TOLD.fetch_add(1, Relaxed);
    unsafe { _ = PostThreadMessageW(LOOP.load(Relaxed), WM_APP, WPARAM(0), LPARAM(0)) };
}

fn main() {
    let seconds: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(20).max(11);
    show();
    let same = media::cover(media::SHOWN, 64).zip(media::cover(media::SHOWN, 64)).map(|(a, b)| Arc::ptr_eq(&a, &b));
    println!("the same picture twice without watching: {same:?}");
    unsafe {
        LOOP.store(GetCurrentThreadId(), Relaxed);
        // Also makes this thread's message queue, before anything is posted to it.
        SetTimer(None, 0, (seconds - 10) * 1000, None);
        let start = Instant::now();
        println!("watching: {}, set up in {:.1?}", media::watch(changed), start.elapsed());
        show(); // the first reading that is kept
        show();
        let (mut rest, mut m) = (None, MSG::default());
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            if m.message == WM_APP {
                // Once for all that wait.
                while PeekMessageW(&mut m, None, WM_APP, WM_APP, PM_REMOVE).as_bool() {}
                print!("{:>6} ms, told {} times: ", start.elapsed().as_millis(), TOLD.load(Relaxed));
                show();
            } else if m.message == WM_TIMER {
                let now = (cycles(), TOLD.load(Relaxed));
                let Some((before, told)) = rest.replace(now) else {
                    println!("--- the last 10 s");
                    SetTimer(None, m.wParam.0, 10_000, None);
                    continue;
                };
                println!("last 10 s: {:.2} Mcycles, told {} times", (now.0 - before) as f64 / 1e6, now.1 - told);
                break;
            }
        }
    }
    println!("{} threads, {:.1} MB private", threads(), private() as f64 / 1048576.0);
}

fn show() {
    let t = Instant::now();
    let (all, at) = media::sources();
    let track = media::now(media::SHOWN);
    let read = t.elapsed();
    let t = Instant::now();
    let cover = media::cover(media::SHOWN, 40).map(|c| (c.w, c.h));
    let drawn = t.elapsed();
    match track {
        Some(t) => println!("{t:?}"),
        None => println!("nothing"),
    }
    println!("    source {} of {}", at + 1, all.len());
    println!("    read in {read:.1?}; cover {cover:?} in {drawn:.1?}");
}

fn cycles() -> u64 {
    // Declared here: `windows` has it behind a feature nothing else needs.
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn QueryProcessCycleTime(process: HANDLE, cycles: *mut u64) -> i32;
    }
    let mut c = 0;
    unsafe { QueryProcessCycleTime(GetCurrentProcess(), &mut c) };
    c
}

fn private() -> usize {
    let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
    let size = size_of_val(&m) as u32;
    unsafe { _ = GetProcessMemoryInfo(GetCurrentProcess(), &raw mut m as *mut PROCESS_MEMORY_COUNTERS, size) };
    m.PrivateUsage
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
