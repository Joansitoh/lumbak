//! `--fake-task-view`: the task view over windows it makes itself, some of them minimised, and two made-up desktops: it
//! opens, is gone about with the keys and with a made-up pointer, searches, has a window close, turns round halfway, and
//! chooses one. What is asked of it comes by messages to our own loop and to the bar's own window: no real key nor pointer,
//! and no window but these is shown, brought nor closed. When each step was goes to stderr (`pace <what> <from> <to>`, ms of
//! the clock on the wall, to be put beside when each frame was shown). Some 20 s, and it ends by itself.
use crate::*;
use crate::trial::windows::{pause, window};
use lumbak_core::switch::Ask;
use lumbak_core::task_view::Id;
use lumbak_platform::desks::{Desk, Desks, Key};
use std::cell::RefCell;
use std::sync::mpsc::{Receiver, channel};
use switch::view::Door;

/// Each window's size, in parts of a monitor's hundred, and whether it is minimised.
const WINDOWS: [(i32, i32, bool); 12] =
    [(70, 74, false), (38, 80, false), (60, 50, false), (30, 34, false), (80, 82, false), (44, 60, true), (26, 70, false), (66, 40, false), (50, 62, false), (34, 34, true), (58, 72, false), (40, 44, false)];

thread_local! {
    /// The desktops there are said to be: of the thread that shows them, which is the one that types too.
    static DESKS: RefCell<Desks> = RefCell::new(made(&[Some("Work"), None], 0));
}

/// In place of Windows: its keys do to those what Windows' own would to the real ones.
pub const DOOR: Door = Door { desks: || DESKS.with_borrow(Desks::clone), look: |_, _, _| None, press, carry, windows: || wins::list_windows(&mut HashMap::new()).windows };

/// So many, with those names.
pub fn made(names: &[Option<&str>], now: usize) -> Desks {
    Desks { all: names.iter().enumerate().map(|(n, name)| Desk { id: [n as u8 + 1; 16], name: name.map(Into::into), wall: None }).collect(), now }
}

fn carry(window: isize, to: Option<Id>) -> Option<Receiver<bool>> {
    eprintln!("would take: window {window:#x} to {}", if to.is_some() { "another desktop" } else { "a new one" });
    if to.is_none() {
        let now = DESKS.with_borrow(|desks| desks.now);
        press(Key::New);
        DESKS.with_borrow_mut(|desks| desks.now = now);
    }
    let (tell, told) = channel();
    tell.send(true).ok()?;
    Some(told)
}

fn press(key: Key) {
    eprintln!("would type: {key:?}");
    DESKS.with_borrow_mut(|desks| {
        let last = desks.all.len() - 1;
        match key {
            Key::Go(by) => desks.now = desks.now.saturating_add_signed(by as isize).min(last),
            Key::New => {
                let id = [desks.all.iter().map(|desk| desk.id[0]).max().unwrap_or(0) + 1; 16];
                desks.all.push(Desk { id, ..Desk::default() });
                desks.now = last + 1;
            }
            Key::Close if last > 0 => {
                desks.all.remove(desks.now);
                desks.now = desks.now.saturating_sub(1);
            }
            Key::Close => {}
        }
    });
}

/// For a test: these are the ones there are.
#[cfg(test)]
pub fn put(desks: Desks) {
    DESKS.set(desks);
}

/// `--fake-charms`: they come and go, and a made-up pointer goes down them.
pub fn charms(bar: isize, r: RECT) {
    std::thread::spawn(move || {
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        pause(3000);
        post(WM_CHARMS);
        pause(900);
        for n in 0..=60 {
            unsafe { _ = PostMessageW(Some(HWND(bar as _)), WM_MOUSEMOVE, WPARAM(0), LPARAM(((h * (34 + n / 2) / 100) as isize) << 16 | (w - 50) as isize)) };
            pause(16);
        }
        pause(900);
        for wait in [120, 1200, 1000] {
            post(WM_CHARMS);
            pause(wait);
        }
        unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
    });
}

/// Over the bars' monitors, each with the window that takes its pointer.
pub fn begin(bars: Vec<(isize, RECT)>) {
    std::thread::spawn(move || {
        let now = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |t| t.as_secs_f64() * 1e3 % 1e8);
        let step = |what: &str, wait: u64, does: &dyn Fn()| {
            let from = now();
            does();
            pause(wait);
            eprintln!("pace {what} {from:.1} {:.1}", now());
        };
        let turn = || post(WM_VIEW);
        let asks = |ask: Ask| unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_VIEW, WPARAM(1 + ask.number()), LPARAM(0)) };
        let made: Vec<HWND> = WINDOWS
            .iter()
            .enumerate()
            .map(|(n, &(w, h, minimized))| {
                let (made, r) = (window(n), bars[n % bars.len()].1);
                let (wide, high) = ((r.right - r.left) / 100, (r.bottom - r.top) / 100);
                let (w, h) = (w * wide, h * high);
                let (x, y) = ((n as i32 * 37 % 60 * wide).min(r.right - r.left - w), (n as i32 * 23 % 50 * high).min(r.bottom - r.top - h));
                unsafe {
                    _ = SetWindowPos(made, None, r.left + x, r.top + y, w, h, SWP_NOACTIVATE | SWP_NOZORDER);
                    if minimized {
                        _ = ShowWindow(made, SW_SHOWMINNOACTIVE);
                    }
                }
                made
            })
            .collect();
        // (What the program does as it starts is not of this.)
        pause(3500);
        // (`--fake-task-view pace`: to be measured, only this.)
        if std::env::args().skip_while(|arg| arg != "--fake-task-view").nth(1).is_some_and(|arg| arg == "pace") {
            for _ in 0..6 {
                step("open", 750, &turn);
                step("away", 550, &turn);
            }
            unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
            return;
        }
        step("open", 900, &turn);
        for ask in [Ask::Right, Ask::Right, Ask::Down, Ask::Next, Ask::Back] {
            step("move", 260, &|| asks(ask));
        }
        let pointer = |message: u32, x: i32, y: i32| unsafe { _ = PostMessageW(Some(HWND(bars[0].0 as _)), message, WPARAM(0), LPARAM((y as isize) << 16 | x as isize)) };
        let (w, h) = (bars[0].1.right - bars[0].1.left, bars[0].1.bottom - bars[0].1.top);
        step("pointer", 300, &|| {
            for n in 0..=60 {
                pointer(WM_MOUSEMOVE, w * (15 + n) / 100, h * (30 + n / 2) / 100);
                pause(8);
            }
        });
        // One to the second desktop's card, in the middle of the strip, and another to that of a new one, beside it.
        for (x, y, to) in [(w * 30 / 100, h * 30 / 100, w / 2), (w * 60 / 100, h * 30 / 100, w / 2 + w / 10)] {
            step("drag", 2200, &|| {
                pointer(WM_MOUSEMOVE, x - 1, y);
                pointer(WM_MOUSEMOVE, x, y);
                pointer(WM_LBUTTONDOWN, x, y);
                for n in 0..=70 {
                    pointer(WM_MOUSEMOVE, x + (to - x) * n / 70, y + (h * 79 / 100 - y) * n / 70);
                    pause(8);
                }
                pause(200);
                pointer(WM_LBUTTONUP, to, h * 79 / 100);
            });
        }
        for letter in "up 1".chars() {
            step("type", 330, &|| asks(Ask::Type(letter)));
        }
        for _ in 0..4 {
            step("erase", 200, &|| asks(Ask::Erase));
        }
        step("close", 700, &|| unsafe { _ = DestroyWindow(made[0]) });
        step("away", 600, &turn);
        step("again", 160, &turn);
        step("and away", 120, &turn);
        step("and back", 800, &turn);
        // (The corner over the strip: nothing is there.)
        step("beside", 700, &|| [WM_LBUTTONDOWN, WM_LBUTTONUP].into_iter().for_each(|message| pointer(message, w / 100, h / 100)));
        step("open", 800, &turn);
        step("move", 260, &|| asks(Ask::Next));
        step("choose", 900, &|| asks(Ask::Pick));
        made.iter().skip(1).for_each(|h| unsafe { _ = DestroyWindow(*h) });
        pause(200);
        eprintln!("step: the end");
        unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
    });
}
