//! The battery of the devices connected to this PC, as the peripherals' widget tells it: asked on a thread of its own while
//! the widget is on. That thread sleeps but when a bar is seen and two minutes have gone (Windows says nothing when a battery
//! changes, and one goes down a percent in minutes), when a device is plugged in or out, which Windows does tell, and when
//! the pointer comes to the pill or its panel opens. With the widget off there is no thread, and no device is asked.
use crate::bar::Bar;
use lumbak_compose::{PAINTS, Painter, Result};
use lumbak_core::devices::{Device, Kind, ordered};
use lumbak_core::settings::{Settings, Widget};
use lumbak_platform::devices as reads;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Mutex;
use std::thread::Thread;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, PostThreadMessageW, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_QUIT};

/// They are asked again after this long, while somebody sees the bar; and when the user looks at them, but if they said it a
/// moment ago.
const EVERY: Duration = Duration::from_secs(120);
const FRESH: Duration = Duration::from_secs(5);
/// A device comes in parts, one after another: so long after the first of them.
const SETTLES: Duration = Duration::from_millis(300);

/// The widget is on; a bar is seen.
static WANTED: AtomicBool = AtomicBool::new(false);
static SEEN: AtomicBool = AtomicBool::new(true);
/// Something was plugged in or out; and the user is looking: ask again.
static PLUGGED: AtomicBool = AtomicBool::new(false);
static LOOKED: AtomicBool = AtomicBool::new(false);
/// The pointer is on the pill.
static NEAR: AtomicBool = AtomicBool::new(false);
/// What has been read and the loop hasn't taken yet.
static READ: Mutex<Option<Vec<Device>>> = Mutex::new(None);
/// The thread that asks, while there is one.
static READER: Mutex<Option<Thread>> = Mutex::new(None);
/// They have been asked, and there is none.
static NONE: AtomicBool = AtomicBool::new(false);

pub struct Devices {
    /// As last read, the one with least battery first.
    found: Vec<Device>,
    /// They are the user's own: else made up, and nothing is asked.
    real: bool,
    /// Note for the loop to call `came`, with the step of the trial or 0.
    tell: fn(usize),
}

fn wake() {
    READER.lock().unwrap().iter().for_each(Thread::unpark);
}

/// Whether anybody sees a bar. Asked at every turn of the loop.
pub fn seen(now: bool) {
    if SEEN.swap(now, Relaxed) != now {
        wake();
    }
}

/// The pointer is on the pill, or isn't: as it comes, they are asked again.
pub fn near(now: bool) {
    if !NEAR.swap(now, Relaxed) && now {
        look();
    }
}

pub fn look() {
    LOOKED.store(true, Relaxed);
    wake();
}

/// There is no device to tell of, as far as is known.
pub fn none() -> bool {
    NONE.load(Relaxed)
}

impl Devices {
    /// `real`: the user's own; else made-up ones. `fake`: a run of all that the widget can show, instead.
    pub fn watch(chosen: &mut Settings, real: bool, fake: bool, tell: fn(usize)) -> Self {
        if fake {
            let fresh = Settings::default();
            chosen.widgets = vec![Widget::Devices];
            (chosen.devices_kinds, chosen.devices_many, chosen.devices_numbers, chosen.devices_low, chosen.devices_only_low) = (fresh.devices_kinds, fresh.devices_many, fresh.devices_numbers, fresh.devices_low, fresh.devices_only_low);
            lumbak_core::aside::spawn(move || pretend(tell));
        }
        let mut devices = Devices { found: if real { Vec::new() } else { made_up() }, real, tell };
        devices.want(chosen);
        devices
    }

    /// The settings are these now. (The bars hear of it with the next `came`, at once.)
    pub fn want(&mut self, chosen: &Settings) {
        let wanted = chosen.has(Widget::Devices);
        if self.real && WANTED.swap(wanted, Relaxed) != wanted {
            // Numbers of before it was turned off must not pass for those of now: they go, and if the thread that asked for
            // them is still there, it asks again.
            self.found.clear();
            NONE.store(false, Relaxed);
            PLUGGED.store(wanted, Relaxed);
            let (mut reader, tell) = (READER.lock().unwrap(), self.tell);
            match &*reader {
                Some(reader) => reader.unpark(),
                None if wanted => *reader = Some(lumbak_core::aside::spawn(move || read(tell)).thread().clone()),
                None => {}
            }
        }
        (self.tell)(0);
    }

    /// The panel is to open on that bar: with what is known, and they are asked again.
    pub fn opens(&mut self, bar: &mut Bar, painter: &Painter) -> Result<()> {
        look();
        bar.batteries(painter, &self.found)
    }

    /// The loop was told: they have been read, or the settings are others. Every bar shows it. Whether the settings' page has
    /// something else to say.
    pub fn came(&mut self, step: usize, chosen: &mut Settings, bars: &mut [Bar], painter: &Painter) -> Result<bool> {
        let was = none();
        if let Some(found) = READ.lock().unwrap().take().filter(|_| WANTED.load(Relaxed)) {
            NONE.store(found.is_empty(), Relaxed);
            self.found = found;
        }
        let step = step.checked_sub(1).and_then(|n| RUN.get(n));
        if let Some((_, does, ..)) = step {
            does(chosen, &mut self.found);
            self.found = ordered(std::mem::take(&mut self.found));
            bars.iter_mut().try_for_each(|bar| bar.set(chosen))?;
        }
        bars.iter_mut().try_for_each(|bar| bar.devices(painter, &self.found))?;
        if let (Some((.., posts, _)), Some(bar)) = (step, bars.first()) {
            // By messages to our own window, on the pill and nowhere else.
            let (h, (x, y)) = (bar.screen.input(), bar.widget_foot(Widget::Devices));
            let post = |message, w: usize, l: isize| unsafe { _ = PostMessageW(Some(h), message, WPARAM(w), LPARAM(l)) };
            match posts {
                Posts::Nothing => {}
                Posts::Click => [WM_LBUTTONDOWN, WM_LBUTTONUP].into_iter().for_each(|m| post(m, 0, (y as isize) << 16 | x as isize)),
                Posts::Esc => post(WM_KEYDOWN, 0x1B, 0),
            }
        }
        Ok(none() != was || step.is_some())
    }
}

/// The thread that asks. It ends when nobody wants it.
fn read(tell: fn(usize)) {
    // (On a thread of Windows': it only leaves word. Letting go of it waits for one in there, so never with `READER` held.)
    let watch = reads::watch(|| {
        PLUGGED.store(true, Relaxed);
        wake();
    });
    let mut last: Option<Instant> = None;
    loop {
        if !WANTED.load(Relaxed) {
            // (Looked at again with `READER` held: `want` may have asked for something since, of this thread.)
            let mut reader = READER.lock().unwrap();
            if !WANTED.load(Relaxed) {
                *reader = None;
                break;
            }
        }
        let seen = SEEN.load(Relaxed);
        // (The very first, whoever sees it: a hidden bar has its pill in the row when it comes.)
        let due = last.is_none_or(|at| seen && (PLUGGED.load(Relaxed) || at.elapsed() >= EVERY || LOOKED.swap(false, Relaxed) && at.elapsed() >= FRESH));
        if due {
            if last.is_some() && PLUGGED.load(Relaxed) {
                std::thread::sleep(SETTLES);
            }
            PLUGGED.store(false, Relaxed);
            let found = reads::read();
            *READ.lock().unwrap() = Some(found);
            last = Some(Instant::now());
            tell(0);
            continue;
        }
        match last.filter(|_| seen) {
            Some(at) => std::thread::park_timeout(EVERY.saturating_sub(at.elapsed())),
            None => std::thread::park(),
        }
    }
    drop(watch);
}

fn device(name: &str, kind: Kind, battery: Option<u8>) -> Device {
    Device { name: name.to_string(), kind, battery, charging: false, approx: false }
}

/// Some there may be: one of each kind, and one that says nothing of its battery.
pub fn made_up() -> Vec<Device> {
    ordered(vec![
        device("A made-up mouse", Kind::Mouse, Some(64)),
        device("A made-up keyboard", Kind::Keyboard, Some(88)),
        device("A made-up headset with quite a long name for a line", Kind::Audio, Some(37)),
        Device { approx: true, ..device("A made-up controller", Kind::Gamepad, Some(50)) },
        device("A made-up mouse with a cable", Kind::Mouse, None),
    ])
}

/// What the trial posts to our own window at each step, once the devices are those.
#[derive(Debug)]
enum Posts {
    Nothing,
    Click,
    Esc,
}

type Step = (&'static str, fn(&mut Settings, &mut Vec<Device>), Posts, u64);

/// The battery of the first of that kind is that.
fn set(found: &mut [Device], kind: Kind, battery: u8, charging: bool) {
    if let Some(device) = found.iter_mut().find(|d| d.kind == kind) {
        (device.battery, device.charging) = (Some(battery), charging);
    }
}

/// The trial: what is seen, what is done, and ms to the next. (18 s in all.)
const RUN: [Step; 15] = [
    ("the one with least battery", |_, _| {}, Posts::Nothing, 1500),
    ("another number", |_, f| set(f, Kind::Audio, 34, false), Posts::Nothing, 900),
    ("three of them", |s, _| s.devices_many = 3, Posts::Nothing, 1500),
    ("one is low, and goes first", |_, f| set(f, Kind::Mouse, 12, false), Posts::Nothing, 1500),
    ("the panel", |_, _| {}, Posts::Click, 2000),
    ("it charges", |_, f| set(f, Kind::Mouse, 13, true), Posts::Nothing, 1500),
    ("one is unplugged", |_, f| f.retain(|d| d.kind != Kind::Keyboard), Posts::Nothing, 1200),
    ("the panel shuts", |_, _| {}, Posts::Esc, 1200),
    ("four, one of them more or less", |s, _| s.devices_many = 4, Posts::Nothing, 1200),
    ("no numbers", |s, _| s.devices_numbers = false, Posts::Nothing, 1200),
    ("only when one is low: none is", |s, _| (s.devices_numbers, s.devices_only_low) = (true, true), Posts::Nothing, 1200),
    ("the headset is", |_, f| set(f, Kind::Audio, 9, false), Posts::Nothing, 1200),
    ("only the mice, whatever they have", |s, _| (s.devices_only_low, s.devices_kinds) = (false, vec![Kind::Mouse]), Posts::Nothing, 900),
    ("the widget off", |s, _| s.turn(Widget::Devices), Posts::Nothing, 700),
    ("and on", |s, _| s.turn(Widget::Devices), Posts::Nothing, 1000),
];

/// The trial's thread: the steps of `RUN` one after another, each said on stderr with what was painted before it; and then
/// this copy ends.
fn pretend(tell: fn(usize)) {
    let from = Instant::now();
    for (i, (what, _, posts, wait)) in RUN.iter().enumerate() {
        eprintln!("devices {i} at {:.1} s: {what}, {posts:?}; {} paints so far", from.elapsed().as_secs_f32(), PAINTS.load(Relaxed));
        tell(i + 1);
        std::thread::sleep(Duration::from_millis(*wait));
    }
    unsafe { _ = PostThreadMessageW(crate::MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No real device is asked for, nor any thread made, but for the user's own copy.
    #[test]
    fn made_up_ones_ask_nobody() {
        let mut chosen = Settings { widgets: vec![Widget::Devices], ..Settings::default() };
        let mut devices = Devices::watch(&mut chosen, false, false, |_| {});
        devices.want(&chosen);
        assert!(!WANTED.load(Relaxed) && READER.lock().unwrap().is_none() && devices.found.len() == 5);
    }

    #[test]
    fn the_trial_ends_in_time() {
        assert!(RUN.iter().map(|step| step.3).sum::<u64>() < 19_000);
    }
}
