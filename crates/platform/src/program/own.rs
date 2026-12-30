//! What our own process uses.
use lumbak_core::own::Read;
use std::time::Duration;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Diagnostics::ProcessSnapshotting::{HPSS, PSS_CAPTURE_THREADS, PSS_QUERY_THREAD_INFORMATION, PSS_THREAD_INFORMATION, PssCaptureSnapshot, PssFreeSnapshot, PssQuerySnapshot};
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::Threading::{ALL_PROCESSOR_GROUPS, GetActiveProcessorCount, GetCurrentProcess, GetProcessTimes};
use windows::Win32::System::WindowsProgramming::QueryUnbiasedInterruptTime;

/// All of it now: two calls into Windows and a look at a clock, and nothing allocated.
// ponytail: Windows adds up processor time in steps of 16 ms, so over two seconds the share goes by steps of some
// hundredths of 1 %. Cycles (`QueryProcessCycleTime`) are exact, if a finer number is ever told.
pub fn read() -> Read {
    let (mut made, mut ended, mut kernel, mut user) = Default::default();
    let mut memory = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    let mut at = 0;
    // (None of them fails for a process that asks about itself.)
    unsafe {
        let own = GetCurrentProcess();
        _ = GetProcessTimes(own, &mut made, &mut ended, &mut kernel, &mut user);
        _ = K32GetProcessMemoryInfo(own, (&raw mut memory).cast(), memory.cb);
        _ = QueryUnbiasedInterruptTime(&mut at);
    }
    let ticks = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
    let time = |ticks: u64| Duration::from_nanos(ticks * 100);
    Read { at: time(at), used: time(ticks(kernel) + ticks(user)), memory: memory.PrivateUsage as u64, peak: memory.PeakPagefileUsage as u64 }
}

/// How many processors there are to share.
pub fn processors() -> u32 {
    unsafe { GetActiveProcessorCount(ALL_PROCESSOR_GROUPS) }
}

/// How many threads there are in it, Windows' own among them; 0 if it can't be told. 0.2 ms, most of what is asked
/// here: only for whoever is looking. (The list of processes says it too, after going through all of them: 6 ms.)
pub fn threads() -> u32 {
    let mut found = PSS_THREAD_INFORMATION::default();
    unsafe {
        let (own, mut snapshot) = (GetCurrentProcess(), HPSS::default());
        if PssCaptureSnapshot(own, PSS_CAPTURE_THREADS, None, &mut snapshot) == 0 {
            _ = PssQuerySnapshot(snapshot, PSS_QUERY_THREAD_INFORMATION, (&raw mut found).cast(), size_of::<PSS_THREAD_INFORMATION>() as u32);
            _ = PssFreeSnapshot(own, snapshot);
        }
    }
    found.ThreadsCaptured
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reads_itself() {
        let before = read();
        let start = std::time::Instant::now();
        while start.elapsed() < Duration::from_millis(100) {
            std::hint::spin_loop();
        }
        let now = read();
        assert!(now.at > before.at && now.used > before.used, "{before:?} {now:?}");
        assert!(now.memory > 0 && now.peak >= now.memory && processors() > 0);
    }

    #[test]
    fn a_thread_more_is_told() {
        // (The other tests have theirs, which come and go: enough of ours that they don't matter.)
        let (end, wait) = std::sync::mpsc::channel::<()>();
        let wait = std::sync::Mutex::new(wait);
        std::thread::scope(|s| {
            (0..40).for_each(|_| _ = s.spawn(|| _ = wait.lock().unwrap().recv()));
            assert!(threads() >= 40);
            drop(end);
        });
    }
}
