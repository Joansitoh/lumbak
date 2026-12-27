//! What the Start menu's index costs on this PC, with no window:
//! `cargo run --release -p lumbak-platform --example search`, or `-- calc vsc` to see what those find.

use lumbak_core::search::{Index, Started};
use lumbak_platform::programs;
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

fn main() {
    let typed: Vec<String> = std::env::args().skip(1).collect();
    let timed = |what: &str, t: Instant| eprintln!("{what}: {:.1} ms", t.elapsed().as_secs_f64() * 1000.0);
    let before = own();
    let t = Instant::now();
    programs::stamp();
    timed("has anything changed", t);
    let t = Instant::now();
    programs::read(false);
    timed("read, the first time", t);
    let t = Instant::now();
    programs::read(false);
    timed("read, again", t);
    let t = Instant::now();
    let items = programs::read(true);
    timed("read with the folders", t);
    let t = Instant::now();
    let index = Index::new(items);
    timed("index", t);
    eprintln!("the shell and the index together: {:.1} MB more than at the start", own() - before);
    eprintln!("{} of the apps are in a folder", index.apps().iter().filter(|e| !e.folder.is_empty()).count());
    eprintln!("{} apps, {} settings, {:.1} KB", index.apps().len(), index.entries().len() - index.apps().len(), index.bytes() as f64 / 1024.0);

    let mut started = Started::default();
    index.entries().iter().take(200).for_each(|e| started.add(&e.name, &e.key));
    if !typed.is_empty() {
        for typed in typed {
            let found: Vec<&str> = index.search(&typed, &Started::default(), 8).into_iter().map(|i| &*index.entries()[i].name).collect();
            println!("{typed}: {found:?}");
        }
        return;
    }
    // Each length: the starts of every name, with 200 things started before.
    for letters in [1, 2, 5, 13] {
        let words: Vec<String> = index.entries().iter().map(|e| e.name.chars().take(letters).collect()).collect();
        let mut took: Vec<Duration> = words
            .iter()
            .map(|w| {
                let t = Instant::now();
                std::hint::black_box(index.search(w, &started, 8));
                t.elapsed()
            })
            .collect();
        took.sort();
        println!("{letters} letters: {:.0?} in the middle, {:.0?} at worst", took[took.len() / 2], took[took.len() - 1]);
    }
}
