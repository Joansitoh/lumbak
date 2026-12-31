//! The trials of the window switcher: in place of the keyboard, a made-up run of keys through the same machine the hook
//! has (each is said on stderr, with what it asks). Windows never hears of any of them.
//!
//! `--fake-switch` goes over the real windows, as the settings have it ([`pretend`]); `--fake-switch-options` over
//! windows it makes itself, with one option after another, `--fake-switch-docked` docked to the bar and
//! `--fake-switch-carousel` as the carousel ([`options`]). `--fake-switch-pace` is to be measured: the look the settings have, opened, gone
//! along step by step and with Tab held down, and when each of those was (`pace`).
use crate::trial::windows::pause;
use lumbak_core::choose::List;
use lumbak_core::keys::Event;
use lumbak_core::settings::{AltTab, AltTabBehind, AltTabSize, Settings};
use lumbak_core::switch::{ALT, Ask, Switch, Takes};
use lumbak_platform::wins::Win;
use std::sync::Mutex;
use std::time::Instant;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::CreateSolidBrush;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::PCWSTR;

const LALT: u32 = 0xA4;
const TAB: u32 = 0x09;
const SHIFT: u32 = 0x10;
const ESC: u32 = 0x1B;
const BACKSPACE: u32 = 0x08;
const RIGHT: u32 = 0x27;

/// The made-up keyboard.
struct Hand {
    keys: Switch,
    takes: Takes,
    down: Vec<u32>,
    clock: Instant,
    asked: fn(Ask),
}

impl Hand {
    fn new(takes: Takes, asked: fn(Ask)) -> Hand {
        Hand { keys: Switch::NEW, takes, down: Vec::new(), clock: Instant::now(), asked }
    }

    /// A key goes down or up, and nothing more happens for `wait` ms.
    fn key(&mut self, vk: u32, up: bool, wait: u64) {
        let e = Event { vk, up, ours: false, time: self.clock.elapsed().as_millis() as u32 };
        let down = &self.down;
        let a = self.keys.key(e, self.takes, |k| down.contains(&k) || (k == ALT && down.contains(&LALT)), |k| char::from_u32(k).filter(char::is_ascii_alphanumeric));
        if !a.swallow {
            self.down.retain(|&k| k != vk);
            if !up {
                self.down.push(vk);
            }
        }
        eprintln!("step {:>5} ms: {vk:#04x} {}{}", e.time, if up { "up" } else { "down" }, a.ask.map_or(String::new(), |ask| format!(", asks {ask:?}")));
        if let Some(ask) = a.ask {
            (self.asked)(ask);
        }
        pause(wait);
    }

    fn tap(&mut self, vk: u32, wait: u64) {
        self.key(vk, false, 40);
        self.key(vk, true, wait);
    }
}

/// Held and moved along with Tab, Shift+Tab and an arrow, let go; a quick one; one put away with Esc; and Tab held down
/// until it has gone round.
pub fn pretend(takes: Takes, asked: fn(Ask), paced: bool) {
    lumbak_core::aside::spawn(move || {
        if paced {
            // (The user's own windows, of which nothing is said.)
            return pace(&|_, _| {
                let mut hand = Hand::new(takes, asked);
                hand.key(LALT, false, 40);
                hand
            });
        }
        pause(2500);
        let mut hand = Hand::new(takes, asked);
        hand.key(LALT, false, 80);
        for wait in [1000, 600, 600] {
            hand.tap(TAB, wait);
        }
        hand.key(SHIFT, false, 60);
        hand.tap(TAB, 60);
        hand.key(SHIFT, true, 700);
        hand.tap(RIGHT, 1200);
        hand.key(LALT, true, 1200);
        // A quick one: nothing shows.
        hand.key(LALT, false, 20);
        hand.key(TAB, false, 30);
        hand.key(LALT, true, 20);
        hand.key(TAB, true, 1200);
        // One put away.
        hand.key(LALT, false, 80);
        hand.tap(TAB, 900);
        hand.tap(ESC, 200);
        hand.key(LALT, true, 1000);
        // Tab held down.
        hand.key(LALT, false, 80);
        hand.key(TAB, false, 500);
        for _ in 0..30 {
            hand.key(TAB, false, 33);
        }
        hand.key(TAB, true, 700);
        hand.tap(ESC, 60);
        hand.key(LALT, true, 0);
        eprintln!("step: the end");
    });
}

// ---- The options, one after another

/// The options and the windows the switcher opens with next.
static PLAY: Mutex<Option<(Settings, Vec<Win>)>> = Mutex::new(None);

pub fn now() -> Option<(Settings, Vec<Win>)> {
    PLAY.lock().unwrap().clone()
}

/// That trial is being played.
pub fn on() -> bool {
    PLAY.lock().unwrap().is_some()
}

/// Say what there is to choose after a key, in that trial.
pub fn report(list: Option<&List>) {
    if !on() {
        return;
    }
    match list {
        Some(list) => eprintln!("  {} to choose{}: {}", list.cards().len(), if list.typed().is_empty() { String::new() } else { format!(" for {:?}", list.typed()) }, list.cards().enumerate().map(|(n, c)| if n == list.at() { format!("[{}]", list.title(c)) } else { list.title(c) }).collect::<Vec<_>>().join(", ")),
        None => eprintln!("  away"),
    }
}

/// Each window's title, its app (one that every Windows has, for its icon and its name), its size, and whether it is said
/// to be minimised. The first one is the window in front.
const WINDOWS: [(&str, &str, (i32, i32), bool); 8] = [
    ("Trip to Lisbon", r"notepad.exe", (900, 600), false),
    ("Weekly report", r"explorer.exe", (1100, 640), false),
    ("Shopping list", r"notepad.exe", (520, 700), false),
    ("Lisbon photos", r"explorer.exe", (1000, 700), true),
    ("Budget", r"regedit.exe", (800, 600), false),
    ("Letters", r"System32\charmap.exe", (480, 560), false),
    ("Music for the trip", r"explorer.exe", (1200, 560), true),
    ("Notes", r"notepad.exe", (760, 480), false),
];

unsafe extern "system" fn made_up(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(h, msg, w, l) }
}

/// Window number `n`, on the monitor at `corner`, under all the others: only its live picture is meant to be seen. (A tool's
/// window has no button on the bar that runs.)
fn window(n: usize, corner: (i32, i32)) -> HWND {
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (title, _, (w, h), _) = WINDOWS[n];
    let (class, title) = (wide(&format!("lumbak2-switch-{n}")), wide(title));
    unsafe {
        let tint = COLORREF([0x0080_5030, 0x0030_7050, 0x0040_40A0, 0x0070_3080][n % 4]);
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(made_up), lpszClassName: PCWSTR(class.as_ptr()), hbrBackground: CreateSolidBrush(tint), hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), ..Default::default() });
        let made = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, PCWSTR(class.as_ptr()), PCWSTR(title.as_ptr()), WS_OVERLAPPEDWINDOW, corner.0 + 80, corner.1 + 80, w, h, None, None, None, None).unwrap_or_default();
        _ = SetWindowPos(made, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
        made
    }
}

/// What [`options`] plays.
#[derive(Clone, Copy, PartialEq)]
pub enum Run {
    Options,
    Docked,
    Carousel,
    Pace,
}

/// The run. `chosen` are the settings it starts from: their kind of switcher is the one the first steps have. `monitors`
/// are the bars': the last two windows go on the first that the pointer isn't on.
pub fn options(chosen: Settings, monitors: Vec<RECT>, run: Run, asked: fn(Ask)) {
    lumbak_core::aside::spawn(move || {
        let mut p = POINT::default();
        _ = unsafe { GetCursorPos(&mut p) };
        let pointed = |r: &&RECT| p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom;
        let here = monitors.iter().find(pointed).or(monitors.first()).map_or((0, 0), |r| (r.left, r.top));
        let other = monitors.iter().map(|r| (r.left, r.top)).find(|corner| *corner != here);
        if other.is_none() {
            eprintln!("one monitor: \"only this monitor's\" will leave nothing out");
        }
        let made: Vec<HWND> = (0..WINDOWS.len()).map(|n| window(n, if n >= WINDOWS.len() - 2 { other.unwrap_or(here) } else { here })).collect();
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let windows: Vec<Win> = made.iter().zip(WINDOWS).map(|(h, (title, app, _, minimized))| Win { hwnd: h.0 as isize, title: title.into(), app: format!(r"{root}\{app}"), minimized }).collect();

        // Everything off but what a step is about.
        let plain = Settings { alt_tab_keys: false, alt_tab_search: false, alt_tab_minimized: true, alt_tab_here: false, alt_tab_apps: false, alt_tab_size: AltTabSize::Medium, alt_tab_behind: AltTabBehind::Nothing, alt_tab_docked: run == Run::Docked, ..chosen };
        // Alt goes down with these settings; it is let go or put away by the step.
        let with = |what: &str, change: &dyn Fn(&mut Settings)| {
            let mut s = plain.clone();
            change(&mut s);
            eprintln!("-- {what}");
            let mut hand = Hand::new(Takes::new(&s), asked);
            *PLAY.lock().unwrap() = Some((s, windows.clone()));
            hand.key(LALT, false, 40);
            hand
        };
        let end = |mut hand: Hand| {
            hand.tap(ESC, 40);
            hand.key(LALT, true, 450);
        };
        let over = || {
            *PLAY.lock().unwrap() = None;
            made.iter().for_each(|h| unsafe { _ = DestroyWindow(*h) });
            eprintln!("step: the end");
        };
        pause(1500);
        if run == Run::Carousel {
            carousel(&windows, &with);
            return over();
        }
        if run == Run::Pace {
            pace(&with);
            return over();
        }
        if run == Run::Docked {
            let mut hand = with("docked, in pictures: out of the bar and back into it", &|s| (s.alt_tab, s.alt_tab_keys) = (AltTab::Pictures, true));
            hand.tap(TAB, 1200);
            hand.tap(TAB, 500);
            end(hand);
            for style in [AltTab::Pictures, AltTab::Icons, AltTab::List] {
                let mut hand = with(&format!("the search makes it smaller, and gives its size back: {style:?}"), &|s| (s.alt_tab, s.alt_tab_search, s.alt_tab_keys) = (style, true, true));
                hand.tap(TAB, 900);
                for letter in "LIS".bytes() {
                    hand.tap(letter as u32, 450);
                }
                for _ in 0..3 {
                    hand.tap(BACKSPACE, 300);
                }
                hand.key(LALT, true, 550);
            }
            let mut hand = with("as big as it gets, over a darker screen", &|s| (s.alt_tab, s.alt_tab_size, s.alt_tab_behind) = (AltTab::Pictures, AltTabSize::Large, AltTabBehind::Dim));
            hand.tap(TAB, 1200);
            end(hand);
            let mut hand = with("a quick one: nothing shows", &|_| {});
            hand.key(TAB, false, 10);
            hand.key(LALT, true, 10);
            hand.key(TAB, true, 700);
            let mut hand = with("away, and again before it has gone", &|s| s.alt_tab = AltTab::Icons);
            hand.tap(TAB, 500);
            hand.tap(ESC, 20);
            hand.key(LALT, true, 40);
            let mut hand = with("(again)", &|s| s.alt_tab = AltTab::Icons);
            hand.tap(TAB, 900);
            end(hand);
            return over();
        }
        let mut hand = with("nothing on", &|_| {});
        hand.tap(TAB, 1000);
        end(hand);
        let mut hand = with("alt_tab_keys: what each key does, along its foot", &|s| (s.alt_tab_keys, s.alt_tab_search) = (true, true));
        hand.tap(TAB, 1500);
        hand.tap(TAB, 500);
        end(hand);
        let mut hand = with("alt_tab_search: letters find a window by its title or its app", &|s| (s.alt_tab_keys, s.alt_tab_search) = (true, true));
        hand.tap(TAB, 900);
        for letter in "LIS".bytes() {
            hand.tap(letter as u32, 550);
        }
        hand.tap(b'X' as u32, 1000); // nothing is called that
        for _ in 0..4 {
            hand.tap(BACKSPACE, 400);
        }
        hand.tap(b'B' as u32, 700);
        hand.key(LALT, true, 500);
        let mut hand = with("alt_tab_minimized = false: the two minimised ones are left out", &|s| s.alt_tab_minimized = false);
        hand.tap(TAB, 1200);
        end(hand);
        let mut hand = with("alt_tab_here: only those of the pointer's monitor", &|s| s.alt_tab_here = true);
        hand.tap(TAB, 1200);
        end(hand);
        let mut hand = with("alt_tab_apps: one for each app", &|s| s.alt_tab_apps = true);
        hand.tap(TAB, 1200);
        end(hand);
        for style in [AltTab::Pictures, AltTab::Icons, AltTab::List] {
            for size in [AltTabSize::Small, AltTabSize::Large] {
                let mut hand = with(&format!("alt_tab_size: {style:?}, {size:?}"), &|s| (s.alt_tab, s.alt_tab_size, s.alt_tab_keys) = (style, size, true));
                hand.tap(TAB, 650);
                end(hand);
            }
        }
        for style in [AltTab::Icons, AltTab::List] {
            let mut hand = with(&format!("alt_tab_search, in {style:?}"), &|s| (s.alt_tab, s.alt_tab_search, s.alt_tab_keys) = (style, true, true));
            hand.tap(TAB, 500);
            hand.tap(b'T' as u32, 600);
            hand.tap(b'R' as u32, 600);
            hand.tap(BACKSPACE, 600);
            end(hand);
        }
        let mut hand = with("alt_tab_behind = \"dim\": the screen behind it goes darker", &|s| (s.alt_tab_behind, s.alt_tab_keys) = (AltTabBehind::Dim, true));
        hand.tap(TAB, 1500);
        end(hand);
        over();
    });
}

/// Alt goes down for a step called that, with the settings changed so.
type With<'a> = dyn Fn(&str, &dyn Fn(&mut Settings)) -> Hand + 'a;

/// Twice, in some 11 s: it opens, goes on five times, with Tab held down, and is let go. When each was goes to stderr, ms of the clock on the wall, to be
/// put beside when each frame was shown.
fn pace(with: &With) {
    // (What the program does as it starts is not of this.)
    std::thread::sleep(std::time::Duration::from_secs(4));
    let now = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |t| t.as_secs_f64() * 1e3 % 1e8);
    let told = |what: &str, from: f64| eprintln!("pace {what} {from:.1} {:.1}", now());
    for _ in 0..2 {
        let mut hand = with("to be measured", &|_| {});
        let at = now();
        hand.tap(TAB, 560);
        told("open", at);
        for _ in 0..5 {
            let at = now();
            hand.tap(TAB, 290);
            told("step", at);
        }
        let at = now();
        for _ in 0..25 {
            hand.key(TAB, false, 33);
        }
        hand.key(TAB, true, 380);
        told("held", at);
        let at = now();
        hand.key(LALT, true, 320);
        told("away", at);
    }
}

/// The carousel, in some 15 s: forwards, backwards and round the end, Tab held down, what is typed, over a darker screen with
/// more windows than there are dots, and out of the bar.
fn carousel(windows: &[Win], with: &With) {
    let whole = |s: &mut Settings| (s.alt_tab, s.alt_tab_keys, s.alt_tab_search) = (AltTab::Carousel, true, true);
    let mut hand = with("the carousel: on, and back past the first", &whole);
    for wait in [900, 500, 500] {
        hand.tap(TAB, wait);
    }
    hand.key(SHIFT, false, 40);
    for _ in 0..4 {
        hand.tap(TAB, 350);
    }
    hand.key(SHIFT, true, 200);
    hand.key(LALT, true, 500);
    let mut hand = with("typed: two are left, none, and all again", &whole);
    hand.tap(TAB, 500);
    for letter in "LISX".bytes() {
        hand.tap(letter as u32, 350);
    }
    for _ in 0..4 {
        hand.tap(BACKSPACE, 250);
    }
    hand.tap(ESC, 40);
    hand.key(LALT, true, 400);
    // More windows than there are: these have no picture, and are seen as their icon.
    let mut hand = with("twenty-four of them, over a darker screen, with Tab held down", &|s| {
        whole(s);
        s.alt_tab_behind = AltTabBehind::Dim;
    });
    if let Some((_, play)) = PLAY.lock().unwrap().as_mut() {
        play.extend((0..16).map(|n| Win { hwnd: -1000 - n, title: format!("Draft {}", n + 1), ..windows[n as usize % windows.len()].clone() }));
    }
    hand.key(TAB, false, 500);
    for _ in 0..30 {
        hand.key(TAB, false, 33);
    }
    hand.key(TAB, true, 700);
    hand.key(LALT, true, 500);
    let mut hand = with("out of the bar and back into it", &|s| {
        whole(s);
        s.alt_tab_docked = true;
    });
    hand.tap(TAB, 800);
    hand.tap(TAB, 500);
    hand.tap(ESC, 40);
    hand.key(LALT, true, 450);
}
