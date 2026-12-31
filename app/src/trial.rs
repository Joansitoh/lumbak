//! What is made up to try the program with (`--fake-…`): nothing real is read or touched. None of it is in what ships (`cfg(trials)`).
//! Which there are and what each asks of the loop, in `plays`; what begins them, in `start`; and a step of theirs, in `steps`.

pub mod calls;
pub mod float;
pub mod full;
pub mod joined;
pub mod messages;
pub mod notes;
pub mod overflow;
pub mod pill;
pub mod player;
pub mod plays;
pub mod songs;
pub mod stacks;
pub mod start;
pub mod steps;
pub mod switch;
pub mod task_view;
pub mod vault;
pub mod windows;

use std::sync::atomic::Ordering::Relaxed;
use ::windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use ::windows::Win32::UI::WindowsAndMessaging::{PostMessageW, PostThreadMessageW, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_QUIT};

/// What a trial's hand does, as a message to one of our own windows and nowhere else: the real pointer isn't touched.
pub fn send(to: HWND, message: u32, what: usize, (x, y): (f32, f32)) {
    let at = LPARAM((y as i32 as isize) << 16 | (x as i32 as isize & 0xFFFF));
    unsafe { _ = PostMessageW(Some(to), message, WPARAM(what), at) };
}

/// The steps of a trial one after another, by their numbers from 1, each said on stderr with what was painted before it; and then this copy ends.
pub fn steps_of(name: &str, steps: impl Iterator<Item = (String, u64)>, tell: fn(usize)) {
    let from = std::time::Instant::now();
    for (i, (what, wait)) in steps.enumerate() {
        eprintln!("{name} {i} at {:.1} s: {what}; {} paints so far", from.elapsed().as_secs_f32(), lumbak_compose::PAINTS.load(Relaxed));
        tell(i + 1);
        std::thread::sleep(std::time::Duration::from_millis(wait));
    }
    unsafe { _ = PostThreadMessageW(crate::MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
}

pub fn click(to: HWND, at: (f32, f32)) {
    send(to, WM_LBUTTONDOWN, 1, at);
    send(to, WM_LBUTTONUP, 0, at);
}
