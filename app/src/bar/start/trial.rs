//! What a trial does to the Start menu by itself: the steps of its options, and who plays the menus.
use super::*;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CHAR, WM_KEYDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL};

/// Who plays a menu, off the loop: all it does are messages to the bar's own window, and each step is said with its time. Points are
/// px of that window.
pub(super) struct Player {
    bar: isize,
    /// Where the screen's corner is on the desktop: the wheel is told by that.
    screen: (i32, i32),
    /// ms with the pointer on something before the click.
    rests: u64,
    begun: Instant,
}

impl Player {
    pub(super) fn new(bar: HWND, screen: (i32, i32), rests: u64) -> Self {
        Player { bar: bar.0 as isize, screen, rests, begun: Instant::now() }
    }

    /// It begins now.
    pub(super) fn begins(self) -> Self {
        Player { begun: Instant::now(), ..self }
    }

    pub(super) fn post(&self, message: u32, what: usize, (x, y): (f32, f32)) {
        self.post_at(message, what, (x as i32, y as i32));
    }

    fn post_at(&self, message: u32, what: usize, (x, y): (i32, i32)) {
        unsafe { _ = PostMessageW(Some(HWND(self.bar as _)), message, WPARAM(what), LPARAM((y << 16 | x & 0xFFFF) as isize)) };
    }

    pub(super) fn wait(&self, ms: u64) {
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }

    pub(super) fn step(&self, what: &str) {
        eprintln!("step {:.1} s: {what}", self.begun.elapsed().as_secs_f32());
    }

    pub(super) fn point(&self, at: (f32, f32)) {
        self.post(WM_MOUSEMOVE, 0, at);
    }

    pub(super) fn click(&self, at: (f32, f32)) {
        self.point(at);
        self.wait(self.rests);
        self.post(WM_LBUTTONUP, 0, at);
    }

    pub(super) fn wheel(&self, (x, y): (f32, f32), notches: i32) {
        self.post_at(WM_MOUSEWHEEL, ((notches * 120) << 16) as u32 as usize, (x as i32 + self.screen.0, y as i32 + self.screen.1));
    }

    pub(super) fn write(&self, what: &str) {
        what.encode_utf16().for_each(|unit| { self.post(WM_CHAR, unit.into(), (0.0, 0.0)); self.wait(90) });
    }

    pub(super) fn press(&self, key: usize, times: usize) {
        (0..times).for_each(|_| { self.post(WM_KEYDOWN, key, (0.0, 0.0)); self.wait(250) });
    }
}

impl Bar {
    pub(super) fn player(&self, rests: u64) -> Player {
        Player::new(self.screen.input(), (self.screen.rect.left, self.screen.rect.top), rests)
    }
}

/// A step of the trial of the options (`--fake-start-options`): what is changed, and whether the menu is asked for
/// then, which opens it or puts it away.
pub struct Step {
    pub says: &'static str,
    pub change: fn(&mut Settings),
    pub turns: bool,
}

/// The steps for a menu of that kind. They end as they began.
pub fn steps(kind: StartMenu) -> Vec<Step> {
    let step = |says, change: fn(&mut Settings)| Step { says, change, turns: false };
    let turn = |says, change: fn(&mut Settings)| Step { says, change, turns: true };
    let mut all = vec![
        step("the most used come", |s| s.start_used = true),
        step("the pins go (the most used may be others: then the list changes whole)", |s| s.start_pins = false),
        step("the most used go", |s| s.start_used = false),
        step("the pins come back", |s| s.start_pins = true),
        step("the user's name goes", |s| s.start_user = false),
        step("lock and power go (from its own tile, the whole foot)", |s| s.start_power = false),
    ];
    if kind == StartMenu::Pill {
        all.extend([
            step("the greeting goes", |s| s.start_greeting = false),
            step("it goes to the middle", |s| s.start_place = StartPlace::Middle),
            turn("the menu goes into its pill", |_| {}),
            turn("it opens in the middle", |_| {}),
            step("it goes back to its pill", |s| s.start_place = StartPlace::Tile),
        ]);
    }
    all.extend([
        turn("the menu goes", |_| {}),
        turn("it opens with no more than it shows now", |s| s.start_pins = false),
        step("all of it comes back", |s| (s.start_pins, s.start_user, s.start_power, s.start_greeting) = (true, true, true, true)),
    ]);
    if kind == StartMenu::Tile {
        all.extend([
            step("it goes to the middle", |s| s.start_place = StartPlace::Middle),
            turn("the menu goes into its tile", |_| {}),
            turn("it opens in the middle", |_| {}),
            step("it goes back over its tile", |s| s.start_place = StartPlace::Tile),
            turn("the menu goes, for the tile to be seen", |_| {}),
            step("the tile's mark: Windows' panes", |s| s.start_icon = StartIcon::Windows),
            step("the tile's mark: dots", |s| s.start_icon = StartIcon::Dots),
            step("the tile's mark: lumbak's", |s| s.start_icon = StartIcon::Lumbak),
            step("the tile's mark: a circle", |s| s.start_icon = StartIcon::Circle),
            step("the tile's mark: the first again", |s| s.start_icon = StartIcon::Tiles),
        ]);
    }
    all.extend([step("the key is left to Windows", |s| s.start_key = false), step("and taken again", |s| s.start_key = true)]);
    all
}
