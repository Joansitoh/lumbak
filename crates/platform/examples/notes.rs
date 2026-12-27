//! The notifications Windows holds, as `lumbak-platform` reads them, and a line for each that arrives or goes:
//! `cargo run -p lumbak-platform --example notes`, or `-- 60` for that many seconds (20).
//!
//! They are private: it prints who sent them and how long their texts are, never the texts.

use lumbak_platform::notes::{self, Note};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Instant;
use windows::Win32::Foundation::{CloseHandle, LPARAM, WPARAM};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, PostThreadMessageW, SetTimer, WM_APP, WM_TIMER};

/// The thread with the loop: `changed` runs on others.
static LOOP: AtomicU32 = AtomicU32::new(0);

/// As the program will: only a note for the loop.
fn changed() {
    unsafe { _ = PostThreadMessageW(LOOP.load(Relaxed), WM_APP, WPARAM(0), LPARAM(0)) };
}

fn main() {
    let seconds = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(20);
    // This thread has no COM, then one that is an apartment: both ways a worker may come.
    let t = Instant::now();
    let first = notes::list();
    println!("first read in {:.1?}", t.elapsed());
    std::thread::spawn(|| {
        unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let t = Instant::now();
        println!("again, from an apartment: {:?} in {:.1?}", notes::list().map(|l| l.len()), t.elapsed());
    })
    .join()
    .unwrap();
    let Some(mut known) = first else { return println!("Windows doesn't let desktop apps read notifications") };
    println!("{} held, do not disturb: {}", known.len(), notes::quiet());
    known.iter().for_each(|n| show(' ', n));

    unsafe {
        LOOP.store(GetCurrentThreadId(), Relaxed);
        // Also makes this thread's message queue, before anything is posted to it.
        SetTimer(None, 0, seconds * 1000, None);
        let start = Instant::now();
        println!("watching: {}, set up in {:.1?}, {} threads", notes::watch(changed), start.elapsed(), threads());
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 && m.message != WM_TIMER {
            if m.message != WM_APP {
                continue;
            }
            let at = start.elapsed().as_millis();
            let t = Instant::now();
            let Some(now) = notes::list() else { continue };
            println!("{at:>6} ms  told; {} held, read in {:.1?}, do not disturb: {}", now.len(), t.elapsed(), notes::quiet());
            now.iter().filter(|n| known.iter().all(|k| k.id != n.id)).for_each(|n| show('+', n));
            known.iter().filter(|k| now.iter().all(|n| k.id != n.id)).for_each(|n| show('-', n));
            known = now;
        }
        println!("{} threads at the end", threads());
    }
}

fn show(sign: char, n: &Note) {
    let age = n.when.elapsed().map_or(0, |d| d.as_secs() / 60);
    println!("  {sign} {:?} {} title {} text {} chars, {age} min ago", n.app_name, n.app, n.title.chars().count(), n.text.chars().count());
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
