//! How busy the PC is, as `lumbak-platform` reads it: a line every 2 s for 20 s, the disks, the busiest programs.
//! `cargo run -p lumbak-platform --example load`, or `-- cost` for what each call costs.

use lumbak_platform::load::{self, Load, Reader, Since};
use std::hint::black_box;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, MODULEENTRY32W, Module32FirstW, Module32NextW, TH32CS_SNAPMODULE, TH32CS_SNAPTHREAD, THREADENTRY32,
    Thread32First, Thread32Next,
};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::Win32::System::WindowsProgramming::QueryProcessCycleTime;

fn main() {
    println!("{} threads before anything", threads());
    if std::env::args().nth(1).as_deref() == Some("cost") { cost() } else { show() }
    process();
}

fn show() {
    let mut since = Since::default();
    load::busiest(false, 0, &mut since);
    let mut reader = Reader::new();
    let mut spent = 0;
    for _ in 0..10 {
        std::thread::sleep(Duration::from_secs(2));
        let before = cycles();
        let l = reader.read();
        spent += cycles() - before;
        line(&l);
    }
    println!("{:.2} Mcycles/s for one read every 2 s\n", spent as f64 / 20e6);
    for d in load::disks() {
        println!("{} {:?} {:.1} GB free of {:.1}", d.name, d.label, gb(d.free), gb(d.total));
    }
    let programs = [false, true].map(|by_memory| {
        let list = load::busiest(by_memory, 5, &mut since);
        std::thread::sleep(Duration::from_secs(1)); // the next list is of this second
        list
    });
    for (by, list) in ["processor", "memory"].iter().zip(programs) {
        println!("\nby {by}");
        for b in list {
            println!("  {:<28} {:>5.1} % {:>7.0} MB  {}", b.name, b.cpu * 100., b.memory as f64 / 1048576., b.app);
        }
    }
}

fn line(l: &Load) {
    let at = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();
    let gpu = l.gpu.map_or("-".into(), |g| format!("{:.1} %", g * 100.));
    let card = l.gpu_memory.map_or("-".into(), |(used, total)| format!("{:.2} of {:.2} GB", gb(used), gb(total)));
    let (cpu, used, total) = (l.cpu * 100., gb(l.memory.0), gb(l.memory.1));
    println!("{at} cpu {cpu:.1} %  memory {used:.2} of {total:.2} GB  gpu {gpu}  its memory {card}  down {} up {} B/s", l.down, l.up);
}

fn cost() {
    let (before, t) = (cycles(), Instant::now());
    let mut reader = Reader::new();
    println!("new, the first: {:.1?}, {:.2} Mcycles", t.elapsed(), (cycles() - before) as f64 / 1e6);
    measure("new, again", 20, || _ = black_box(Reader::new()));
    measure("read", 200, || _ = black_box(reader.read()));
    let mut since = Since::default();
    measure("busiest 5", 50, || _ = black_box(load::busiest(false, 5, &mut since)));
    measure("disks", 20, || _ = black_box(load::disks()));
}

fn measure(what: &str, times: usize, mut f: impl FnMut()) {
    let (mut took, mut spent): (Vec<_>, Vec<_>) = (0..times)
        .map(|_| {
            let (before, t) = (cycles(), Instant::now());
            f();
            (t.elapsed(), (cycles() - before) as f64 / 1e6)
        })
        .unzip();
    took.sort();
    spent.sort_by(f64::total_cmp);
    let (mid, last) = (times / 2, times - 1);
    println!(
        "{what} x {times}: median {:.0?}, worst {:.0?}; median {:.2} Mcycles, worst {:.2}",
        took[mid], took[last], spent[mid], spent[last]
    );
}

/// How many threads this process has (a console program starts with some of Windows' own, which load its libraries).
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

/// This process: threads, private memory, and the libraries in it, to see that no graphics driver is.
fn process() {
    unsafe {
        let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
        let size = size_of_val(&m) as u32;
        _ = GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut m).cast::<PROCESS_MEMORY_COUNTERS>(), size);
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE, 0).expect("the libraries");
        let mut e = MODULEENTRY32W { dwSize: size_of::<MODULEENTRY32W>() as u32, ..Default::default() };
        let (mut modules, mut more) = (vec![], Module32FirstW(snap, &mut e).is_ok());
        while more {
            modules.push(String::from_utf16_lossy(&e.szModule).split('\0').next().unwrap().to_lowercase());
            more = Module32NextW(snap, &mut e).is_ok();
        }
        _ = CloseHandle(snap);
        let drivers: Vec<_> = modules.iter().filter(|m| ["ati", "amd", "nv", "ig"].iter().any(|v| m.starts_with(v))).collect();
        println!("\n{} threads, {:.1} MB private, graphics drivers loaded: {drivers:?}", threads(), m.PrivateUsage as f64 / 1048576.);
        println!("{} modules: {}", modules.len(), modules.join(" "));
    }
}

fn cycles() -> u64 {
    let mut c = 0;
    _ = unsafe { QueryProcessCycleTime(GetCurrentProcess(), &mut c) };
    c
}

fn gb(bytes: u64) -> f64 {
    bytes as f64 / 1073741824.
}
