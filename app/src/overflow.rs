//! `--fake-overflow`: a made-up run of a bar wider than its monitor (`overflow`), told on stderr step by step, with what
//! its parts give up and how far along it is after each. As many apps as it takes on this monitor, whatever its width,
//! in place of the real ones; both widgets, with all they can tell, and a song, all made up. In it: more and more
//! apps come while it compresses, until there is nothing left to give and it scrolls, and go again; then the same bar when it
//! only scrolls: the wheel to both ends, an app out of sight that comes to the front, and the Start menu asked for from
//! the far end. The clicks and the wheel are messages to its own window. It ends 36 s
//! after the start.
//!
//! With `look = "windows10"` or `"windows81"` in the trial's settings it plays a flat look's own way, in 18 s: more apps
//! than fit in a row, the arrows clicked, the wheel, and an app of another row that comes to the front.
//!
//! `--fake-side` is the same made-up bar in another run: all that opens from it, one thing after another, then more apps than
//! fit. For a bar at the left or the right of the screen (`position` in the trial's settings), though it plays at any edge, in
//! any look (a flat one lies: `Settings::edge`). The icons of the tray, the sound, the outputs and the notification are made up too, and the app with a
//! preview has two windows of the run's own. It ends 49 s after the start; in Windows 10's look, 41.
use crate::bar::{Bar, Hit};
use crate::{Apps, MAIN, MEDIA, NOTES, SYSTEM, TUNED, Tuned, WM_MEDIA_READ, WM_NOTES_READ, WM_OVERFLOW, WM_QUICK_READ, WM_START, WM_STATUS_READ, fake_windows, media, notes, post, status, wins, wins_changed};
use lumbak_core::ai::Ai;
use lumbak_core::settings::{Load, LoadDisks, Overflow, Settings, Widget};
use lumbak_platform::{brightness, outputs, radios};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, PostThreadMessageW, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEHWHEEL, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_RBUTTONUP};

/// How many apps there are and which is in front, while it plays.
static APPS: Mutex<Option<(usize, usize)>> = Mutex::new(None);
/// It is `--fake-side` that plays, and the windows of its own that its first app has.
static SIDE: AtomicBool = AtomicBool::new(false);
static OURS: Mutex<Vec<isize>> = Mutex::new(Vec::new());

enum Does {
    /// The bar is this, with these apps.
    Bar(Overflow, Many),
    /// The wheel turns over the apps, a notch each time, to the right or to the left; or the one that goes sideways.
    Wheel(i32),
    Sideways(i32),
    /// A click on the arrow to the row before, or to the next (Windows 10's look).
    Turn(bool),
    /// The last app is in front.
    Last,
    /// The Windows key.
    Start,
    /// The pointer goes there, and rests; or clicks; or with the other button.
    Rest(Hit),
    Click(Hit),
    Menu(Hit),
    /// Esc: what is open goes.
    Esc,
    /// The sound is as loud as that; and a notification comes.
    Loud(f32),
    Note,
}

/// How many apps, on whatever monitor.
enum Many {
    /// They fit, with room to spare.
    Few,
    /// As many as fit by giving up that much ([`Bar::room_until`]).
    Holds(usize),
    /// And a dozen more than fit however close.
    Over,
}

/// What it says, what it does, how many times (150 ms from one to the next) and how long it is left after, ms.
const RUN: [(&str, Does, u32, u64); 15] = [
    ("compress: few apps, all fits", Does::Bar(Overflow::Compress, Many::Few), 1, 2000),
    ("more apps: the air goes", Does::Bar(Overflow::Compress, Many::Holds(0)), 1, 2000),
    ("more: the widgets are told the short way", Does::Bar(Overflow::Compress, Many::Holds(1)), 1, 2000),
    ("more: the song's words have less room", Does::Bar(Overflow::Compress, Many::Holds(2)), 1, 2000),
    ("more: the apps are closer", Does::Bar(Overflow::Compress, Many::Holds(3)), 1, 2000),
    ("more than there is room for: what is left over scrolls", Does::Bar(Overflow::Compress, Many::Over), 1, 2000),
    ("few again: all goes back", Does::Bar(Overflow::Compress, Many::Few), 1, 2000),
    ("scroll: nothing gives", Does::Bar(Overflow::Scroll, Many::Holds(3)), 1, 2000),
    ("the wheel, to the right end", Does::Wheel(-1), 14, 1200),
    ("the wheel, to the left end", Does::Wheel(1), 14, 1200),
    ("the sideways wheel, a little to the right", Does::Sideways(1), 3, 1200),
    ("the last app comes to the front", Does::Last, 1, 1800),
    ("the Windows key: the row shows where Start comes from", Does::Start, 1, 2000),
    ("and again: the row is where it was", Does::Start, 1, 1800),
    ("few again: it fits", Does::Bar(Overflow::Scroll, Many::Few), 1, 1500),
];

/// The same in a flat look: what more than fits is in other rows.
const FLAT: [(&str, Does, u32, u64); 7] = [
    ("few apps: one row, no arrows", Does::Bar(Overflow::Compress, Many::Few), 1, 2000),
    ("more than fit, three rows: the arrows come", Does::Bar(Overflow::Compress, Many::Over), 1, 2000),
    ("a click on the lower arrow: the next row", Does::Turn(true), 1, 2000),
    ("and two more: the last row, and nowhere to go", Does::Turn(true), 2, 1700),
    ("the wheel, back to the first", Does::Wheel(1), 3, 1700),
    ("the last app comes to the front: its row shows", Does::Last, 1, 2000),
    ("few again: the arrows go", Does::Bar(Overflow::Compress, Many::Few), 1, 2000),
];

/// What opens from the bar, and then what doesn't fit.
const OPENS: [(&str, Does, u32, u64); 25] = [
    ("few apps, the widgets and a song", Does::Bar(Overflow::Compress, Many::Few), 1, 1500),
    ("the volume, on the pill", Does::Loud(0.55), 1, 1600),
    ("a notification: its sender on the pill", Does::Note, 1, 2000),
    ("the quick settings", Does::Click(Hit::System), 1, 1800),
    ("the load's panel", Does::Click(Hit::Widget(Widget::Load)), 1, 1800),
    ("the hidden icons", Does::Click(Hit::Arrow), 1, 1600),
    // (Not before: while the pill has a notification, a click there is for its sender.)
    ("the pill's panel, with the calendar", Does::Click(Hit::Pill), 1, 2200),
    ("Esc", Does::Esc, 1, 900),
    ("Start", Does::Start, 1, 2200),
    ("Esc", Does::Esc, 1, 900),
    ("the clock's name", Does::Rest(Hit::Clock), 1, 1600),
    ("the first app's two windows", Does::Rest(Hit::App(0)), 1, 2600),
    ("its menu", Does::Menu(Hit::App(0)), 1, 1800),
    ("Esc", Does::Esc, 1, 700),
    ("more apps: it compresses", Does::Bar(Overflow::Compress, Many::Holds(3)), 1, 1800),
    ("more than there is room for: what is left over scrolls", Does::Bar(Overflow::Compress, Many::Over), 1, 1800),
    ("the last app comes to the front", Does::Last, 1, 1600),
    ("few again", Does::Bar(Overflow::Compress, Many::Few), 1, 1500),
    ("scroll: nothing gives", Does::Bar(Overflow::Scroll, Many::Holds(3)), 1, 1500),
    ("the wheel, to the end", Does::Wheel(-1), 14, 1000),
    ("the wheel, back to the beginning", Does::Wheel(1), 14, 1000),
    ("the Windows key: the row shows where Start comes from", Does::Start, 1, 1600),
    ("Esc", Does::Esc, 1, 900),
    ("few again: it fits", Does::Bar(Overflow::Compress, Many::Few), 1, 1000),
    ("the pointer rests on the pill", Does::Rest(Hit::Pill), 1, 500),
];

/// The same in Windows 10's look.
const FLAT_OPENS: [(&str, Does, u32, u64); 21] = [
    ("few apps and the load", Does::Bar(Overflow::Compress, Many::Few), 1, 1500),
    ("Start", Does::Click(Hit::Start), 1, 2400),
    ("Esc", Does::Esc, 1, 900),
    ("the volume", Does::Click(Hit::Sign(1)), 1, 1800),
    ("the calendar", Does::Click(Hit::Clock), 1, 2000),
    ("the Action Center", Does::Click(Hit::Notes), 1, 2400),
    ("the hidden icons", Does::Click(Hit::Arrow), 1, 1600),
    ("the load's panel", Does::Click(Hit::Widget(Widget::Load)), 1, 1800),
    ("Esc", Does::Esc, 1, 900),
    ("the clock's name", Does::Rest(Hit::Clock), 1, 1600),
    ("the first app's two windows", Does::Rest(Hit::App(0)), 1, 2600),
    ("its menu", Does::Menu(Hit::App(0)), 1, 1800),
    ("Esc", Does::Esc, 1, 700),
    ("more than fit: the arrows come", Does::Bar(Overflow::Compress, Many::Over), 1, 1800),
    ("the arrow: the next ones", Does::Turn(true), 1, 1600),
    ("and the last", Does::Turn(true), 2, 1600),
    ("the wheel, back to the first", Does::Wheel(1), 3, 1500),
    ("the last app comes to the front", Does::Last, 1, 1800),
    ("few again: the arrows go", Does::Bar(Overflow::Compress, Many::Few), 1, 1200),
    ("a notification", Does::Note, 1, 1500),
    ("the pointer rests on Start", Does::Rest(Hit::Start), 1, 800),
];

fn run(flat: bool) -> &'static [(&'static str, Does, u32, u64)] {
    match (SIDE.load(Relaxed), flat) {
        (false, false) => &RUN,
        (false, true) => &FLAT,
        (true, false) => &OPENS,
        (true, true) => &FLAT_OPENS,
    }
}

/// What the system says, made up: the sound's volume; and, for the panels, where it can go and the rest.
fn hear(volume: f32) {
    let sound = status::Sound { volume, muted: false };
    *SYSTEM.lock().unwrap_or_else(PoisonError::into_inner) = (format!("\u{E701}{}\u{E83F}", status::sound_glyph(&sound)), Some(sound), "Made-up network".into());
    post(WM_STATUS_READ);
}

fn tuned() {
    let outputs = ["Speakers (Made up)", "Headphones (Made up)"].into_iter().enumerate().map(|(n, name)| outputs::Output { id: n.to_string(), name: name.into(), is_default: n == 0 }).collect();
    let screens = vec![brightness::Screen { id: "0".into(), name: "Made-up screen".into(), internal: false, percent: Some(70) }];
    let radios = radios::Radios { wifi: Some(radios::State::On), bluetooth: Some(radios::State::Off) };
    *TUNED.lock().unwrap_or_else(PoisonError::into_inner) = Some(Tuned { outputs, screens, radios, devices: Vec::new(), quiet: Some(false), dark: Some(true), mode: None, awake: false, read: true });
    post(WM_QUICK_READ);
}

/// The options it plays with, and its thread. `side`: it is `--fake-side`.
pub fn begin(chosen: &mut Settings, side: bool) {
    SIDE.store(side, Relaxed);
    let flat = crate::is_flat(chosen);
    // (All they can tell is half of the monitor: in Windows 10's look it would only take the apps' room.)
    // (Nor the peripherals: here no device is asked.)
    chosen.widgets = Widget::ALL.map(|w| w.0).into_iter().filter(|w| if flat { *w == Widget::Load } else { !matches!(w, Widget::Devices | Widget::Talk) }).collect();
    if !flat {
        chosen.load_values = Load::ALL.map(|l| l.0).to_vec();
        chosen.load_disks = LoadDisks::All;
    }
    (chosen.ai_providers, chosen.ai_panel) = (vec![Ai::CLAUDE, Ai::CODEX], Vec::new());
    chosen.overflow = Overflow::Compress;
    *APPS.lock().unwrap_or_else(|e| e.into_inner()) = Some((8, 0));
    std::thread::spawn(move || {
        let track = media::Track { title: "A made-up song with quite a long name".into(), artist: "Nobody and some others".into(), app: r"C:\Windows\explorer.exe".into(), playing: true, position: None, length: None, can_next: true, can_previous: true, can_seek: true, shuffle: None, repeat: None, rate: 1.0, read: Instant::now() };
        *MEDIA.lock().unwrap_or_else(|e| e.into_inner()) = (Some(track), None);
        // (Its own windows live on this thread, which has to look after them while it waits.)
        let nap = |ms| if side { fake_windows::pause(ms) } else { std::thread::sleep(Duration::from_millis(ms)) };
        nap(1000);
        post(WM_MEDIA_READ);
        if side {
            hear(0.30);
            tuned();
            *NOTES.lock().unwrap_or_else(PoisonError::into_inner) = Some(Vec::new());
            post(WM_NOTES_READ);
            *OURS.lock().unwrap_or_else(PoisonError::into_inner) = [1, 2].map(|n| fake_windows::window(n).0 as isize).to_vec();
        }
        nap(2000); // the widgets have come
        let from = Instant::now();
        let run = run(flat);
        for (n, (what, _, times, wait)) in run.iter().enumerate() {
            eprintln!("overflow {n} at {:.1} s: {what}", 3.0 + from.elapsed().as_secs_f32());
            for _ in 0..*times {
                unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_OVERFLOW, WPARAM(n), LPARAM(0)) };
                nap(150);
            }
            nap(*wait);
            unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_OVERFLOW, WPARAM(run.len()), LPARAM(0)) };
        }
        eprintln!("overflow: done");
    });
}

/// The loop was told: that step, or what there is to say after it. Whether the settings are others.
pub fn step(n: usize, chosen: &mut Settings, bars: &[Bar]) -> bool {
    let Some(bar) = bars.first() else { return false };
    let Some((_, does, ..)) = run(bar.flat()).get(n) else {
        eprintln!("  {}", bar.fitted());
        return false;
    };
    let mut apps = APPS.lock().unwrap_or_else(|e| e.into_inner());
    let (many, _) = apps.unwrap_or_default();
    let turn = |message, notches: i32| {
        // Over the app in the middle of the screen. (The wheel says where in px of the desktop.)
        let at = bar.central().map_or(0, |(x, y)| (((y as i32) << 16) | (x as i32 & 0xFFFF)) as isize);
        unsafe { _ = PostMessageW(Some(bar.screen.input()), message, WPARAM(((notches * 120) << 16) as u32 as usize), LPARAM(at)) };
    };
    match does {
        Does::Bar(overflow, many) => {
            let many = match many {
                Many::Few => bar.room_until(0).div_ceil(2),
                Many::Holds(stage) => bar.room_until(*stage),
                Many::Over if bar.flat() => bar.room_until(0) * 5 / 2,
                Many::Over => bar.room_until(3) + 12,
            };
            *apps = Some((many, 0));
            wins_changed();
            let other = chosen.overflow != *overflow;
            chosen.overflow = *overflow;
            return other;
        }
        Does::Last => {
            *apps = Some((many, many.saturating_sub(1)));
            wins_changed();
        }
        Does::Wheel(notches) => turn(WM_MOUSEWHEEL, *notches),
        Does::Sideways(notches) => turn(WM_MOUSEHWHEEL, *notches),
        Does::Turn(next) => {
            let Some((x, y)) = bar.turn_at(*next) else { return false };
            let at = ((y as isize) << 16) | (x as isize & 0xFFFF);
            for (message, held) in [(WM_MOUSEMOVE, 0), (WM_LBUTTONDOWN, 1), (WM_LBUTTONUP, 0)] {
                unsafe { _ = PostMessageW(Some(bar.screen.input()), message, WPARAM(held), LPARAM(at)) };
            }
        }
        Does::Start => post(WM_START),
        Does::Rest(on) => point(bar, *on, &[(WM_MOUSEMOVE, 0)]),
        Does::Click(on) => point(bar, *on, &[(WM_MOUSEMOVE, 0), (WM_LBUTTONDOWN, 1), (WM_LBUTTONUP, 0)]),
        Does::Menu(on) => point(bar, *on, &[(WM_MOUSEMOVE, 0), (WM_RBUTTONUP, 0)]),
        Does::Esc => _ = unsafe { PostMessageW(Some(bar.screen.input()), WM_KEYDOWN, WPARAM(0x1B), LPARAM(0)) },
        Does::Loud(volume) => hear(*volume),
        Does::Note => {
            let note = notes::Note { id: 1, app: r"C:\Windows\explorer.exe".into(), app_name: "Explorer".into(), title: "A made-up notification".into(), text: "Nothing of the user's".into(), when: std::time::SystemTime::now(), extra: Default::default() };
            *NOTES.lock().unwrap_or_else(PoisonError::into_inner) = Some(vec![note]);
            post(WM_NOTES_READ);
        }
    }
    false
}

/// The made-up pointer, over that thing of the bar.
fn point(bar: &Bar, on: Hit, does: &[(u32, usize)]) {
    let Some((x, y)) = bar.point_of(on) else { return eprintln!("  it is not on this bar") };
    let at = ((y as isize) << 16) | (x as isize & 0xFFFF);
    for &(message, held) in does {
        unsafe { _ = PostMessageW(Some(bar.screen.input()), message, WPARAM(held), LPARAM(at)) };
    }
}

/// The apps are the made-up ones while it plays. Some of Windows' own, for their icons, and then only letters.
pub fn fill(apps: &mut Apps) {
    let Some((many, front)) = *APPS.lock().unwrap_or_else(|e| e.into_inner()) else { return };
    let real = ["notepad", "mspaint", "charmap", "mstsc", "taskmgr", "perfmon", "cleanmgr", "dfrgui", "msinfo32", "write", "odbcad32", "magnify", "narrator", "osk", "SndVol", "cmd", "control", "eventvwr", "mmc", "wscript"];
    let ours = OURS.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let button = |n: usize| {
        let app = real.get(n).map_or(format!(r"C:\Made up\{}{n}.exe", (b'A' + (n % 26) as u8) as char), |name| format!(r"C:\Windows\System32\{name}.exe"));
        let window = |hwnd: isize| wins::Win { hwnd, title: format!("Made-up window {n}"), app: app.clone(), minimized: false };
        let windows: Vec<wins::Win> = if n == 0 && !ours.is_empty() { ours.iter().map(|w| window(*w)).collect() } else { vec![window(n as isize + 1)] };
        wins::Button { app, recent: windows[0].hwnd, windows }
    };
    apps.list = (0..many).map(button).collect();
    apps.front = apps.list.get(front).map_or(0, |b| b.recent);
    apps.each.clear();
}
