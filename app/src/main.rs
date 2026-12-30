//! lumbak: a taskbar for Windows. The loop and its state are in `run`; what is drawn, in `bar`; what a press or a drag does, in `acts`; what is
//! asked and heard on other threads, in `feeds`. What it can be started with, in `run/args.rs`.
//!
//! On each monitor, a pill with the pinned and the open apps (a click
//! starts one, brings it to the front, goes to its next window or minimises it; a right click opens
//! its menu), one with the tray's icons and the network, sound and battery (Quick Settings), and
//! the clock (the notification centre). Before them, the pill: what is going on right now, the most
//! pressing thing only (the volume while it changes; else a greeting).
#![windows_subsystem = "windows"]

#[macro_use]
mod run;
mod accent;
mod acts;
mod bar;
mod feeds;
mod lang;
mod lumbi;
mod names;
mod pad;
mod program;
mod switch;
mod trial;

use names::*;

/// When Windows handed the process over, in ms since it was made: before it, only Windows loading the file and its libraries.
pub static ENTERED: std::sync::OnceLock<f64> = std::sync::OnceLock::new();

pub fn main() {
    _ = ENTERED.set(since_start());
    // (Run by who thinks for Lumbi: it passes its tools on, and is nothing else.)
    if let [_, what, pipe] = &std::env::args().collect::<Vec<_>>()[..] && what == lumbak_platform::brain::TOOLS {
        return lumbak_platform::brain::relay(pipe);
    }
    // Before anything else: this process may have been started to be the guard, to put an update in place, to be the helper for administrators' windows, to write down what is said, or to install or remove it.
    if std::env::args().nth(1).is_some_and(|arg| arg == lumbak_platform::update::READY) {
        return;
    }
    if let Some(code) = taskbar::guard_main().or_else(update::swap_main).or_else(lumbak_platform::admin::main).or_else(lumbak_platform::here::main).or_else(install::main) {
        std::process::exit(code);
    }
    if let Err(e) = run() {
        eprintln!("lumbak: {e}");
        give_back();
        std::process::exit(taskbar::FELL as i32); // (the guard starts another)
    }
}
