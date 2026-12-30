//! What the program no longer uses goes back to Windows. A heap keeps what is freed for whoever asks next, which after a menu full of
//! icons is nobody for hours.
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::ProcessStatus::K32EmptyWorkingSet;
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::Win32::System::Memory::{GetProcessHeaps, HEAP_FLAGS, HEAP_INFORMATION_CLASS, HEAP_SUMMARY, HeapCompact, HeapSetInformation, HeapSummary};

/// `HeapOptimizeResources`, of Windows 8.1 on, and what it is asked with (`HEAP_OPTIMIZE_RESOURCES_INFORMATION`): its version and no flags.
const OPTIMIZE: HEAP_INFORMATION_CLASS = HEAP_INFORMATION_CLASS(3);
const HOW: [u32; 2] = [1, 0];

/// All of the process's heaps, Windows' own parts' too.
fn heaps() -> Vec<HANDLE> {
    let mut all = vec![HANDLE::default(); 64];
    let n = unsafe { GetProcessHeaps(&mut all) } as usize;
    all.truncate(n);
    all
}

/// Give back what is free. It takes a few ms: for when nothing moves.
pub fn give_back() {
    // (What each heap keeps at hand by size, and then the free blocks that are together.)
    _ = unsafe { HeapSetInformation(None, OPTIMIZE, Some(HOW.as_ptr().cast()), size_of_val(&HOW)) };
    heaps().into_iter().for_each(|heap| _ = unsafe { HeapCompact(heap, HEAP_FLAGS(0)) });
}

/// Of all the heaps, how much is in use and how much Windows has given them, MB.
pub fn heaps_have() -> (f32, f32) {
    let mb = |bytes: usize| bytes as f32 / 1_048_576.0;
    heaps().into_iter().fold((0.0, 0.0), |(used, given), heap| {
        let mut s = HEAP_SUMMARY { cb: size_of::<HEAP_SUMMARY>() as u32, ..Default::default() };
        _ = unsafe { HeapSummary(heap, 0, &mut s) };
        (used + mb(s.cbAllocated), given + mb(s.cbCommitted))
    })
}

/// What is held and not used now is Windows' to give to others, all of ours; what is asked for again is there in a moment. For when
/// nothing is open, and not each time.
pub fn rest() {
    _ = unsafe { K32EmptyWorkingSet(GetCurrentProcess()) };
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Many small things made and let go: what is left of them goes back.
    #[test]
    fn what_was_freed_goes_back() {
        let all: Vec<Vec<u8>> = (0..60_000).map(|n| vec![1; 200 + n % 800]).collect();
        let full = heaps_have().1;
        drop(all);
        give_back();
        assert!(heaps_have().1 < full - 20.0, "{full} and then {}", heaps_have().1);
    }
}
