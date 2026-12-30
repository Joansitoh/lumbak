//! How often Windows draws while something of ours moves. On a screen with a dynamic refresh rate (most new laptops) the desktop is
//! drawn 60 times a second until a program asks for more, however fast the screen is: that is asked for as something begins to move,
//! and let go of once nothing has for a while. On any other screen, and before Windows 11, nothing changes.
use std::cell::Cell;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};
use windows::core::{BOOL, HRESULT, s, w};

/// The longest that a movement of ours is seen to take, ms.
const LASTS: u32 = 600;

type Boost = unsafe extern "system" fn(BOOL) -> HRESULT;

thread_local! {
    /// When something was last told to move, while more is asked for.
    static MOVED: Cell<Option<Instant>> = const { Cell::new(None) };
}

fn boost(on: bool) -> bool {
    static BOOST: OnceLock<Option<Boost>> = OnceLock::new();
    // (By name: linked, the program would not start on Windows 10.)
    let boost = BOOST.get_or_init(|| unsafe {
        let dll = LoadLibraryExW(w!("dcomp.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        GetProcAddress(dll, s!("DCompositionBoostCompositorClock")).map(|f| std::mem::transmute::<unsafe extern "system" fn() -> isize, Boost>(f))
    });
    boost.is_some_and(|boost| unsafe { boost(on.into()) }.is_ok())
}

/// Something begins to move, on a thread with a loop of messages.
pub(crate) fn stir() {
    if MOVED.replace(Some(Instant::now())).is_none() && !(boost(true) && unsafe { SetTimer(None, 0, LASTS, Some(over)) } != 0) {
        MOVED.set(None);
    }
}

unsafe extern "system" fn over(_: HWND, _: u32, timer: usize, _: u32) {
    if MOVED.get().is_some_and(|at| at.elapsed() < Duration::from_millis(LASTS.into())) {
        return; // it rings again
    }
    MOVED.set(None);
    _ = unsafe { KillTimer(None, timer) };
    boost(false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG};

    /// Asked for once however much moves, and let go of when all of it has ended.
    #[test]
    fn it_is_asked_for_while_something_moves() {
        (0..3).for_each(|_| stir());
        let begun = Instant::now();
        let mut m = MSG::default();
        while MOVED.get().is_some() && unsafe { GetMessageW(&mut m, None, 0, 0) }.as_bool() {
            unsafe { DispatchMessageW(&m) };
        }
        assert!(MOVED.get().is_none() && begun.elapsed() < Duration::from_secs(3));
    }
}
