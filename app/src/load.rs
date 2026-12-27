//! How busy the PC is, as the load's pill tells it: read on a thread of its own while a bar shows it, and
//! kept for some minutes. (The one thing here that runs by itself: most of the numbers are what happened
//! between two reads.) With every bar out of the way or nobody at the screen the thread sleeps; with the widget
//! off, or none of its values chosen, there is no thread. What isn't shown isn't read: the graphics card's reader is
//! there only while a value of its is, the network's too, and the disk is asked now and then.
use crate::bar::{self, Bar};
use lumbak_compose::{Level, PAINTS, Painter, Result};
use lumbak_core::load::{Drive, Drives, History, Now, STEP, Thing, VALUES, drives};
use lumbak_core::settings::{Load, LoadDisks, Settings, ValueLook, Widget};
use lumbak_platform::load::{self as reads, Glance, Graphics, Network};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};
use std::sync::Mutex;
use std::thread::Thread;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WA_INACTIVE, WM_ACTIVATE, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE};

/// The values the settings want, a bit for each of `Load::ALL` and `EVERY`; and whether a bar is there to show them.
static WANTED: AtomicU8 = AtomicU8::new(0);
static SEEN: AtomicBool = AtomicBool::new(true);
/// With the disk's bit: all the drives, not only Windows'.
const EVERY: u8 = 1 << VALUES;
/// What has been read and the loop hasn't taken yet, and when.
static READ: Mutex<Option<(Duration, Now, Drives)>> = Mutex::new(None);
/// The reading thread, while there is something to read.
static READER: Mutex<Option<Thread>> = Mutex::new(None);
/// After the first counts, so long to the first numbers. (Windows adds up processor time in steps of
/// 16 ms: sooner they would be rough.)
const SOON: Duration = Duration::from_millis(500);
/// The disk fills slowly: from one look at it to the next.
const DISK: Duration = Duration::from_secs(30);

fn bit(what: Load) -> u8 {
    1 << what as u8
}

/// The numbers as last read and those before them.
pub struct Loads {
    pub history: History,
    /// How far the ring of each thing that has had one is filled, on all the bars.
    levels: Vec<(Thing, Level)>,
    since: Instant,
    /// The numbers are made up: nothing is read.
    fake: bool,
    /// Note for the loop to call `came`, with the step of the trial or 0.
    tell: fn(usize),
}

impl Loads {
    /// Start reading. `fake`: made-up numbers and a run of all the pill can do, instead.
    pub fn watch(chosen: &mut Settings, fake: bool, tell: fn(usize)) -> Result<Self> {
        let mut loads = Loads { history: History::default(), levels: Vec::new(), since: Instant::now(), fake, tell };
        if fake {
            (chosen.widgets, chosen.load_history) = (vec![Widget::Load], true);
            // Minutes that were never: nobody looked for a while, and the card came later.
            for n in (0..BEFORE).filter(|n| !(40..56).contains(n)) {
                let mut now = made_up(n);
                if n < 80 {
                    (now[Load::Gpu as usize], now[Load::Vram as usize]) = (None, None);
                }
                loads.history.tell(STEP * n, now);
            }
            loads.history.drives = drives(MADE_UP.into_iter().take(1));
            std::thread::spawn(move || pretend(tell));
            return Ok(loads);
        }
        loads.want(chosen);
        Ok(loads)
    }

    /// Made-up numbers that stay as they are, and nothing is read: for a trial of something else.
    pub fn made_up(tell: fn(usize)) -> Self {
        let mut loads = Loads { history: History::default(), levels: Vec::new(), since: Instant::now(), fake: true, tell };
        (0..BEFORE).for_each(|n| loads.history.tell(STEP * n, made_up(n)));
        loads.history.drives = drives(MADE_UP.into_iter());
        tell(0);
        loads
    }

    /// The settings are these now. (The bars hear of it with the next `came`, at once.)
    pub fn want(&mut self, chosen: &Settings) {
        if self.fake {
            return (self.tell)(0);
        }
        let mut wanted = if chosen.has(Widget::Load) { chosen.load_values.iter().fold(0, |all, what| all | bit(*what)) } else { 0 };
        if wanted & bit(Load::Disk) != 0 && chosen.load_disks == LoadDisks::All {
            wanted |= EVERY;
        }
        if WANTED.swap(wanted, Relaxed) == wanted && self.history.last() != Now::default() {
            return (self.tell)(0); // (how they look may be another)
        }
        if wanted == 0 {
            // Off, these are not the last numbers any more: they must not show when it is back.
            self.history.tell(self.since.elapsed(), Now::default());
            self.history.drives = Drives::default();
        }
        let (since, tell) = (self.since, self.tell);
        let mut reader = READER.lock().unwrap();
        match &*reader {
            Some(reader) => reader.unpark(),
            None if wanted != 0 => *reader = Some(std::thread::spawn(move || read(since, tell)).thread().clone()),
            None => {}
        }
        tell(0);
    }

    /// The loop was told: new numbers, or other settings. Every bar shows them.
    pub fn came(&mut self, step: usize, chosen: &mut Settings, bars: &mut [Bar], painter: &Painter) -> Result<()> {
        if let Some((at, now, drives)) = READ.lock().unwrap().take() {
            self.history.tell(at, now);
            self.history.drives = drives;
        }
        let step = step.checked_sub(1).and_then(|n| RUN.get(n));
        if let Some((values, look, does, _)) = step {
            (chosen.load_values, chosen.load_look) = (values.to_vec(), *look);
            if matches!(does, Does::Turn) {
                chosen.turn(Widget::Load);
            }
            bars.iter_mut().try_for_each(|bar| bar.set(chosen))?;
        }
        if chosen.has(Widget::Load) && chosen.load_look == ValueLook::Rings {
            for (thing, part) in self.history.told(&chosen.load_values).into_iter().filter(|(thing, _)| !thing.load.is_rate()) {
                bar::go(&mut self.levels, painter, thing, part as f32 / 100.0)?;
            }
        }
        bars.iter_mut().try_for_each(|bar| bar.busy(painter, &self.history, &self.levels))?;
        if let (Some((.., does, _)), Some(bar)) = (step, bars.first()) {
            // By messages to our own window, on the pill and nowhere else.
            let (h, (x, y)) = (bar.screen.input(), bar.widget_foot(Widget::Load));
            let at = (y as isize) << 16 | x as isize;
            let button = bar.head_button().map_or(at, |(_, b)| ((b.y + b.h / 2.0) as isize) << 16 | (b.x + b.w / 2.0) as isize);
            let post = |message, w: usize, l: isize| unsafe { _ = PostMessageW(Some(h), message, WPARAM(w), LPARAM(l)) };
            match does {
                Does::Nothing | Does::Drives(_) | Does::Turn => {}
                Does::Click => [WM_LBUTTONDOWN, WM_LBUTTONUP].into_iter().for_each(|m| post(m, 0, at)),
                Does::Point => post(WM_MOUSEMOVE, 0, button),
                Does::Tasks => [WM_LBUTTONDOWN, WM_LBUTTONUP].into_iter().for_each(|m| post(m, 0, button)),
                Does::Esc => post(WM_KEYDOWN, 0x1B, 0),
                Does::Elsewhere => post(WM_ACTIVATE, WA_INACTIVE as usize, 0),
            }
        }
        Ok(())
    }
}

/// Whether anybody sees a bar. Asked at every turn of the loop.
pub fn seen(now: bool) {
    if SEEN.swap(now, Relaxed) != now {
        READER.lock().unwrap().iter().for_each(Thread::unpark);
    }
}

/// The reading thread. It ends when nothing is wanted.
fn read(since: Instant, tell: fn(usize)) {
    let of = |part: f32| (part * 100.0).round().clamp(0.0, 100.0) as u32;
    let share = |(used, total): (u64, u64)| of(used as f32 / total.max(1) as f32);
    let rate = |bytes: u64| u32::try_from(bytes).unwrap_or(u32::MAX);
    let mut glance = Glance::new();
    // The card's reader, and whether it is asked how busy it is or only for its memory.
    let mut graphics: Option<(bool, Graphics)> = None;
    let mut network: Option<Network> = None;
    // When they were asked, whether it was all of them, and what they said.
    let mut disk: Option<(Instant, bool, Drives)> = None;
    let (mut last, mut wait, mut told) = (Instant::now(), Some(SOON), false);
    loop {
        match wait {
            Some(wait) => std::thread::park_timeout(wait),
            None => std::thread::park(),
        }
        let wanted = WANTED.load(Relaxed);
        if wanted == 0 {
            // (Looked at again with `READER` held: `want` may have asked for something since, of this thread.)
            let mut reader = READER.lock().unwrap();
            if WANTED.load(Relaxed) == 0 {
                *reader = None;
                return;
            }
            continue;
        }
        let card = (wanted & (bit(Load::Gpu) | bit(Load::Vram)) != 0).then_some(wanted & bit(Load::Gpu) != 0);
        let every = wanted & EVERY != 0;
        let net = wanted & (bit(Load::Down) | bit(Load::Up)) != 0;
        // Until somebody looks. (But for the very first: a hidden bar has its pill in the row when it comes.)
        if told && !SEEN.load(Relaxed) {
            wait = None;
            continue;
        }
        let gone = last.elapsed();
        let long = gone > STEP * 3;
        let (other_card, other_net) = (long || graphics.as_ref().map(|g| g.0) != card, long || network.is_some() != net);
        if other_card || other_net {
            // Count from now: else the first numbers would be of all the time nobody looked.
            if other_card {
                graphics = card.map(|busy| (busy, Graphics::new(busy)));
            }
            if other_net {
                network = net.then(Network::new);
            }
            if long {
                glance = Glance::new();
            }
            (last, wait) = (Instant::now(), Some(SOON));
            continue;
        }
        if gone < SOON {
            wait = Some(SOON - gone);
            continue;
        }
        let ((cpu, memory), (gpu, vram)) = (glance.read(), graphics.as_mut().map_or((None, None), |g| g.1.read()));
        let (down, up) = network.as_mut().and_then(Network::read).unzip();
        if wanted & bit(Load::Disk) == 0 {
            disk = None;
        } else if disk.is_none_or(|(at, was, _)| was != every || at.elapsed() >= DISK) {
            let ask = |letter| reads::space(letter).map(|(free, total)| Drive { letter, free, total });
            let found = if every { drives(reads::fixed_drives().filter_map(ask)) } else { drives(ask(reads::system_drive()).into_iter()) };
            disk = Some((Instant::now(), every, found));
        }
        let now = [Some(of(cpu)), Some(share(memory)), gpu.map(of), vram.map(share), None, down.map(rate), up.map(rate)];
        *READ.lock().unwrap() = Some((since.elapsed(), now, disk.map_or_else(Drives::default, |d| d.2)));
        (last, wait, told) = (Instant::now(), Some(STEP), true);
        tell(0);
    }
}

/// What the trial does to the pill at each step, once its values are those.
#[derive(Debug)]
enum Does {
    Nothing,
    Click,
    /// So many drives there are from here on.
    Drives(usize),
    /// The pointer rests on the panel's button; and a click there.
    Point,
    Tasks,
    Esc,
    /// A click on another window takes the keyboard from ours.
    Elsewhere,
    /// The widget is turned off, or on again.
    Turn,
}

const BEFORE: u32 = 150;
type Step = (&'static [Load], ValueLook, Does, u64);
/// The trial: the values shown, how, what is done, and ms to the next.
const RUN: [Step; 34] = {
    use Load::{Cpu, Disk, Down, Gpu, Ram, Up, Vram};
    use ValueLook::{Charts, Numbers, Rings};
    const EACH: &[Load] = &[Cpu, Ram, Gpu, Vram, Disk, Down, Up];
    [
        (&[Cpu, Ram], Numbers, Does::Nothing, 2500),
        (&[Cpu, Ram, Gpu, Vram], Numbers, Does::Nothing, 1500),
        (&[Cpu, Ram, Gpu, Vram], Rings, Does::Nothing, 3000),
        (&[Cpu, Gpu, Vram], Rings, Does::Nothing, 1500),
        (&[Vram, Cpu, Gpu], Rings, Does::Nothing, 1500),
        (&[Cpu, Ram, Gpu, Vram], Rings, Does::Nothing, 1500),
        (&[Cpu, Ram, Gpu, Vram], Rings, Does::Click, 3500),
        (&[Cpu, Ram, Gpu, Vram], Rings, Does::Point, 2500),
        (&[Cpu, Ram, Gpu, Vram], Rings, Does::Tasks, 1500),
        (&[Cpu, Ram, Gpu, Vram], Rings, Does::Click, 1500),
        (&[Cpu, Ram], Rings, Does::Nothing, 1500), // (not by hand: the settings put the panel away)
        (&[Cpu, Ram, Gpu, Vram], Rings, Does::Nothing, 1500),
        (&[Cpu, Ram, Gpu, Vram], Rings, Does::Click, 1500),
        (&[Cpu, Ram], Numbers, Does::Click, 1500),
        (&[Cpu, Ram], Numbers, Does::Esc, 1500),
        (&[Cpu, Ram], Numbers, Does::Click, 120), // turns around halfway
        (&[Cpu, Ram], Numbers, Does::Elsewhere, 120),
        (&[Cpu, Ram], Numbers, Does::Click, 1500),
        (&[Cpu, Down, Up], Numbers, Does::Nothing, 4000), // both ways of the network, in one
        (&[Cpu, Down], Numbers, Does::Nothing, 1500), // and one alone
        (&[Cpu, Ram, Down, Up], Charts, Does::Nothing, 6000), // a small chart by each, which runs
        (EACH, Charts, Does::Nothing, 3000), // (a drive has none)
        (&[Cpu, Ram], Charts, Does::Click, 2000),
        (&[Cpu, Ram], Charts, Does::Esc, 1500),
        (EACH, Numbers, Does::Nothing, 1200),
        (EACH, Numbers, Does::Drives(3), 1800),
        (EACH, Rings, Does::Nothing, 1500),
        (EACH, Rings, Does::Click, 2500),
        (EACH, Rings, Does::Drives(2), 2000),
        (EACH, Rings, Does::Esc, 800),
        (&[], Numbers, Does::Nothing, 1500),
        (&[Gpu], Rings, Does::Nothing, 1500),
        (&[Gpu], Rings, Does::Turn, 1300), // the widget off
        (&[Gpu], Rings, Does::Turn, 0), // and on
    ]
};

/// The drives there may be: 66, 41 and 98 % used.
const MADE_UP: [Drive; 3] = [
    Drive { letter: 'C', free: 312 << 30, total: 931 << 30 },
    Drive { letter: 'D', free: 1099 << 30, total: 1863 << 30 },
    Drive { letter: 'E', free: 9 << 30, total: 465 << 30 },
];

/// Numbers that go up and down, each its own way; the rates from some KB/s to hundreds of MB/s and back, to see every
/// way of writing them in one place.
fn made_up(n: u32) -> Now {
    let swing = |middle: f32, by: f32, pace: f32| middle + by * (n as f32 * pace).sin() + by * 0.5 * (n as f32 * pace * 3.7).cos();
    let wave = |middle, by, pace| Some(swing(middle, by, pace).clamp(0.0, 100.0) as u32);
    let rate = |middle, by, pace| Some(10f32.powf(swing(middle, by, pace)) as u32);
    [wave(28.0, 20.0, 0.21), wave(49.0, 3.0, 0.05), wave(50.0, 40.0, 0.09), wave(17.0, 4.0, 0.03), None, rate(6.3, 1.4, 0.6), rate(5.0, 1.2, 0.45)]
}

/// The trial's thread: the steps of `RUN` one after another, each said on stderr with what was painted in the
/// one before, and new numbers every second.
fn pretend(tell: fn(usize)) {
    let (mut n, mut many, from) = (BEFORE, 1, Instant::now());
    let mut read = |many: usize| {
        *READ.lock().unwrap() = Some((STEP * n, made_up(n), drives(MADE_UP.into_iter().take(many))));
        n += 1;
    };
    for (i, step @ (.., does, wait)) in RUN.iter().enumerate() {
        eprintln!("load {i} at {:.1} s: {step:?}; {} paints so far", from.elapsed().as_secs_f32(), PAINTS.load(Relaxed));
        if let Does::Drives(now) = does {
            many = *now;
            read(many);
        }
        tell(i + 1);
        let mut left = *wait;
        while left > 0 {
            let some = left.min(1000);
            std::thread::sleep(Duration::from_millis(some));
            left -= some;
            if some == 1000 {
                read(many);
                tell(0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_a_reading_thread_only_while_there_is_something_to_read() {
        let there = || READER.lock().unwrap().is_some();
        let ends = || (0..500).any(|_| {
            std::thread::sleep(Duration::from_millis(10));
            !there()
        });
        let (mut off, on) = (Settings { widgets: Vec::new(), ..Settings::default() }, Settings::default());
        let mut loads = Loads::watch(&mut off, false, |_| {}).unwrap();
        assert!(!there());
        loads.want(&on);
        assert!(there());
        loads.want(&off);
        assert!(ends(), "it goes on with the widget off");
        // And with no value chosen; asked for again at once, it is there.
        loads.want(&on);
        loads.want(&Settings { load_values: Vec::new(), ..Settings::default() });
        loads.want(&on);
        assert!(there() && !(0..20).any(|_| {
            std::thread::sleep(Duration::from_millis(5));
            !there()
        }));
        loads.want(&off);
        assert!(ends());
    }
}
