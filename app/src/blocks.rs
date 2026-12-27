//! The Start menu's blocks, the loop's side (`bar/start_blocks.rs` shows them): each is told what it says once it is there, what
//! it needs from the PC is read only while it is on a screen, and an arrangement the user makes is theirs on every bar and
//! written down.
use crate::bar::{Bar, Icons, Start, Touch};
use crate::{MEDIA, Mind, NOTES, WM_MEDIA_READ, WM_NOTES_READ, ai, devices, load, mixer, post};
use lumbak_compose::Painter;
use lumbak_core::blocks::{Kind, Style};
use lumbak_core::settings::{Settings, Widget};
use lumbak_platform::{media, notes};
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP, WM_CHAR, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE};
use windows::core::Result;

/// The made-up run asks where things are.
pub const WM_BLOCKS: u32 = WM_APP + 65;

pub struct Room<'a> {
    pub painter: &'a Painter,
    pub start: &'a mut Start,
    pub icons: &'a mut Icons,
    pub mind: &'a Mind,
    pub loads: &'a mut load::Loads,
    pub ais: &'a mut ai::Ais,
    pub devices: &'a mut devices::Devices,
    pub chosen: &'a mut Settings,
    /// Where the settings are written, if anywhere.
    pub keep: Option<&'a Path>,
}

/// The widgets whose readers run for a block: they would not for the bar alone.
static LENT: Mutex<[bool; 3]> = Mutex::new([false; 3]);

/// The end of each turn of the loop: whatever opens the menu, changes its blocks or puts it away has nobody to tell.
pub fn look(bars: &mut [Bar], room: Room) -> Result<()> {
    let Room { painter, start, icons, mind, loads, ais, devices, chosen, keep } = room;
    if let Some(new) = bars.iter_mut().find_map(Bar::arranged) {
        chosen.start_blocks = new;
        if let Some(Err(e)) = keep.map(|dir| std::fs::create_dir_all(dir).and_then(|_| chosen.save(dir))) {
            eprintln!("lumbak: the settings weren't saved: {e}");
        }
        bars.iter_mut().try_for_each(|bar| bar.set(chosen))?;
    }
    let mut lines = false;
    for bar in bars.iter_mut() {
        let due = bar.blocks_look(painter, start)?;
        lines |= due.lines;
        if due.home {
            mind.home(|home| bar.blocks_say(painter, home, icons))?;
        }
        if bar.untold() {
            mind.home(|home| bar.head(painter, home, icons))?;
        }
        if due.home {
            icons.fetch(crate::icons_came);
        }
        if bar.has_mixer() {
            bar.blocks_mix(painter, mixer::playing().as_deref())?;
        }
    }
    // What the widgets' blocks are told is told by who tells the bar's widgets, and read as if the bar had them.
    // ponytail: a change of the settings while the menu is open asks for the bar's alone, until the menu opens again.
    let shown = bars.iter().map(Bar::block_widgets).fold([false; 3], |all, one| [0, 1, 2].map(|i| all[i] || one[i]));
    let mut lent = LENT.lock().unwrap_or_else(PoisonError::into_inner);
    if lines || shown != *lent {
        let mut with = chosen.clone();
        for (_, widget) in shown.iter().zip([Widget::Load, Widget::Ai, Widget::Devices]).filter(|(on, _)| **on) {
            if !with.has(widget) {
                with.turn(widget);
            }
        }
        let asked = [0, 1, 2].map(|i| shown[i] || lent[i]);
        *lent = shown;
        if asked[0] {
            loads.want(&with);
        }
        if asked[1] {
            ais.want(&with);
        }
        if asked[2] {
            devices.want(&with);
        }
    }
    Ok(())
}

// ---- Made up

/// Where each thing of the blocks is, for the run.
static PLACES: Mutex<Vec<(Touch, (f32, f32))>> = Mutex::new(Vec::new());

/// `WM_BLOCKS`: the run asked for them.
pub fn tell(bar: &Bar) {
    *PLACES.lock().unwrap_or_else(PoisonError::into_inner) = bar.touches();
}

/// What the run does, by messages to the bar's own window. (Which keys are down can't be posted: those with Ctrl and Shift are
/// left out.)
enum Does {
    Click(Touch),
    /// From that to so far from there, px at 100 %.
    Drag(Touch, (f32, f32)),
    Type(&'static str),
    Key(usize),
}

/// `--fake-blocks`: the menu is open, as it comes. Each step says what it does and when on stderr.
pub fn pretend(bar: HWND, scale: f32) {
    use Does::*;
    let note = |id: u32| notes::Note { id, app: String::new(), app_name: "Trial".into(), title: format!("Made-up notification {id}"), text: "Nothing of the user's".into(), when: std::time::SystemTime::now(), extra: Default::default() };
    *NOTES.lock().unwrap_or_else(PoisonError::into_inner) = Some((1..5).map(note).collect());
    let song = media::Track {
        title: "Made-up song".into(),
        artist: "Nobody".into(),
        app: String::new(),
        playing: true,
        position: Some(Duration::from_secs(42)),
        length: Some(Duration::from_secs(215)),
        can_next: true,
        can_previous: true,
        can_seek: true,
        rate: 1.0,
        read: Instant::now(),
    };
    *MEDIA.lock().unwrap_or_else(PoisonError::into_inner) = (Some(song), None);
    post(WM_NOTES_READ);
    post(WM_MEDIA_READ);
    let bar = bar.0 as isize;
    std::thread::spawn(move || {
        let steps: [(&str, Does, u64); 19] = [
            ("the pencil: the menu as it comes, in blocks", Click(Touch::Edit), 2000),
            ("a ready-made one: balanced", Click(Touch::Style(Some(Style::Balanced))), 2200),
            ("the volume mixer comes", Click(Touch::Add(Kind::Mixer)), 1800),
            ("the music is dragged to the top", Drag(Touch::Hold(Kind::Playing), (60.0, -260.0)), 1500),
            ("the calendar is dragged to the left", Drag(Touch::Hold(Kind::Calendar), (-480.0, 40.0)), 1500),
            ("the pins are larger by their corner", Drag(Touch::Corner(Kind::Pins), (-120.0, 100.0)), 1500),
            ("the date is taken out", Click(Touch::Out(Kind::Date)), 1500),
            ("the system's load comes", Click(Touch::Add(Kind::Load)), 1800),
            ("undone", Click(Touch::Undo), 1800),
            ("another: leisure", Click(Touch::Style(Some(Style::Leisure))), 2200),
            ("an arrow, for the ring", Key(0x28), 500),
            ("and another", Key(0x27), 900),
            ("done", Click(Touch::Done), 2200),
            ("something is typed: what it finds takes the blocks' place", Type("ca"), 1600),
            ("and is rubbed out: they are back", Type("\u{8}\u{8}"), 1800),
            ("the pencil again", Click(Touch::Edit), 1200),
            ("as it comes", Click(Touch::Style(None)), 1800),
            ("done: the menu is as it was", Click(Touch::Done), 2500),
            ("Esc", Key(0x1B), 0),
        ];
        let begun = Instant::now();
        let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
        let send = |message, what: usize, (x, y): (f32, f32)| unsafe { _ = PostMessageW(Some(HWND(bar as _)), message, WPARAM(what), LPARAM(((y as i32) << 16 | x as i32 & 0xFFFF) as isize)) };
        let find = |of: Touch| {
            post(WM_BLOCKS);
            wait(120);
            PLACES.lock().unwrap_or_else(PoisonError::into_inner).iter().find(|p| p.0 == of).map(|p| p.1)
        };
        wait(2500);
        for (what, does, after) in steps {
            let say = |more: &str| eprintln!("step {:.1} s: {what}{more}", begun.elapsed().as_secs_f32());
            match does {
                Click(on) => match find(on) {
                    Some(at) => {
                        say("");
                        send(WM_MOUSEMOVE, 0, at);
                        wait(200);
                        send(WM_LBUTTONDOWN, 1, at);
                        wait(60);
                        send(WM_LBUTTONUP, 0, at);
                    }
                    None => say(": it is not there"),
                },
                Drag(on, (dx, dy)) => match find(on) {
                    Some((x, y)) => {
                        say("");
                        let at = |part: f32| (x + dx * scale * part, y + dy * scale * part);
                        send(WM_MOUSEMOVE, 0, at(0.0));
                        wait(200);
                        send(WM_LBUTTONDOWN, 1, at(0.0));
                        for n in 1..=60 {
                            // (Slow at both ends, as a hand.)
                            let part = n as f32 / 60.0;
                            send(WM_MOUSEMOVE, 1, at(part * part * (3.0 - 2.0 * part)));
                            wait(16);
                        }
                        wait(350);
                        send(WM_LBUTTONUP, 0, at(1.0));
                    }
                    None => say(": it is not there"),
                },
                Type(text) => {
                    say("");
                    for unit in text.encode_utf16() {
                        send(WM_CHAR, unit.into(), (0.0, 0.0));
                        wait(180);
                    }
                }
                Key(key) => {
                    say("");
                    send(WM_KEYDOWN, key, (0.0, 0.0));
                }
            }
            wait(after);
        }
        eprintln!("step {:.1} s: the run is over", begun.elapsed().as_secs_f32());
    });
}
