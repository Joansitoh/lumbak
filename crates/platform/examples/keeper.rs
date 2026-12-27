//! What the search in the user's own folders costs, with no window and nothing of theirs:
//! `cargo run --release -p lumbak-platform --example keeper -- <an empty folder>`. It writes there a list of 500 000 made-up
//! names, which is what a whole disk has, and looks for some; and some thousands of files, to see how fast they are listed.

use lumbak_core::files::Search;
use lumbak_core::listing;
use lumbak_platform::keeper::{Keeper, View};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::Threading::GetCurrentProcess;

/// The memory of this process that is only its own, and all that it has at hand, in MB.
fn own() -> String {
    let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
    let size = size_of_val(&m) as u32;
    _ = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut m as *mut _ as *mut PROCESS_MEMORY_COUNTERS, size) };
    format!("{:.2} MB private, {:.1} MB working set", m.PrivateUsage as f64 / 1048576.0, m.WorkingSetSize as f64 / 1048576.0)
}

const WORDS: [&str; 16] = ["report", "holiday", "invoice", "photo", "draft", "final", "music", "budget", "notes", "España", "backup", "project", "letter", "summary", "plan", "index"];

fn main() {
    let Some(top) = std::env::args().nth(1).map(PathBuf::from) else { return eprintln!("which folder?") };
    let (data, files) = (top.join("data"), top.join("files"));
    std::fs::create_dir_all(&data).unwrap();
    // The list of a whole disk.
    {
        let mut list = listing::head(0, 0).into_bytes();
        let mut n = 0usize;
        for folder in 0..50_000 {
            listing::write_folder(&mut list, &format!(r"D:\Made up\{}\{} {folder}", WORDS[folder / 7 % 16], WORDS[folder % 16]));
            for _ in 0..10 {
                n += 1;
                listing::write_name(&mut list, &format!("{} {} {n:06}.{}", WORDS[n * 7 % 16], WORDS[n / 16 % 16], ["docx", "jpg", "txt", "pdf"][n % 4]), false, (n * 7919 % 400_000) as u32);
            }
        }
        std::fs::write(data.join("files.list"), &list).unwrap();
        println!("{n} names: a file of {:.1} MB", list.len() as f64 / 1048576.0);
    }
    println!("before:  {}", own());
    let list = View::open(&data).unwrap();
    let mut worst = Duration::ZERO;
    for typed in ["re", "rep", "repo", "report", "report 12", "españa", "zqxj", "final holiday 4"] {
        let mut times: Vec<Duration> = (0..15)
            .map(|_| {
                let begun = Instant::now();
                listing::find(&list, typed, 64, &|| false);
                begun.elapsed()
            })
            .collect();
        let first = times[0];
        times.sort();
        // (The first of all brings the list in.)
        worst = worst.max(times[13]);
        println!("  \"{typed}\": {:.1} ms ({:.1} the first time)", times[7].as_secs_f64() * 1e3, first.as_secs_f64() * 1e3);
    }
    println!("  the slowest of all, but for each one's worst: {:.1} ms", worst.as_secs_f64() * 1e3);
    println!("during:  {}", own());
    drop(list);
    println!("after:   {}", own());
    // A walk, by the thread that keeps the list.
    let _ = std::fs::remove_file(data.join("files.list"));
    for folder in 0..200 {
        let folder = files.join(format!("{} {folder}", WORDS[folder % 16]));
        std::fs::create_dir_all(&folder).unwrap();
        (0..50).for_each(|n| std::fs::write(folder.join(format!("{} {n}.txt", WORDS[n % 16])), "").unwrap());
    }
    let search = Search { folders: vec![files.to_string_lossy().replace('/', "\\")], ..Search::default() };
    let begun = Instant::now();
    let keeper = Keeper::new(&data, &search);
    while View::open(&data).is_none() {
        std::thread::sleep(Duration::from_millis(1));
    }
    let took = begun.elapsed();
    let names = View::open(&data).unwrap().split(|b| *b == b'\n').filter(|line| line.len() > 3 && line[0] != b'\\' && line[0] != b'*').count();
    println!("{names} names walked in {:.0} ms: {:.1} s for 500 000, if Windows has them at hand", took.as_secs_f64() * 1e3, took.as_secs_f64() * 500_000.0 / names as f64);
    std::thread::sleep(Duration::from_millis(3500));
    println!("kept, at rest: {}", own());
    drop(keeper);
    std::thread::sleep(Duration::from_millis(300));
    println!("no folder:     {}", own());
    _ = std::fs::remove_dir_all(&files);
    _ = std::fs::remove_dir_all(&data);
}
