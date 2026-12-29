//! The colour of what is on or chosen, as the settings have it: lumbak's own, Windows', or one of the user's. It is made
//! into three marks at the start and when it changes ([`follow`]), and to ask for it is one read.
//!
//! What the compositor draws (`Tint::Live`) follows by itself: the painter is told. What is painted asks [`now`], and is
//! painted again by whoever keeps it, only if it was of another: it keeps the colour beside what it says.
use crate::{MAIN, WM_PLAY_ACCENT};
use lumbak_compose::{Accent, PAINTS, Painter, Result, Tint};
use lumbak_core::accent::{self as rules, DARK, OWN};
use lumbak_core::icon_look::{Rgb, mixed};
use lumbak_core::settings::Settings;
use lumbak_platform::colours::{self, Colours};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::{Duration, Instant};
use windows::UI::Color;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostThreadMessageW;

pub use lumbak_core::accent::{SIGNS, WORDS};

/// The islands' and all that is ours, in full.
pub const LIVE: Tint = faint(255);

/// As much of it as that.
pub const fn faint(part: u8) -> Tint {
    Tint::Live(Accent::Own, part)
}

/// In the order of [`Accent`]; and whether Windows wants what is glass solid (0 or 1), for a flat bar.
type Marks = [AtomicU32; 4];

/// Until the settings are read: ours, and Windows 10's blue.
const fn first() -> Marks {
    let [r, g, b] = OWN;
    [AtomicU32::new(u32::from_be_bytes([0, r, g, b])), AtomicU32::new(0x0078D7), AtomicU32::new(0x76B9ED), AtomicU32::new(0)]
}

#[cfg(not(test))]
fn marks<T>(ask: impl FnOnce(&Marks) -> T) -> T {
    static NOW: Marks = first();
    ask(&NOW)
}

/// The tests run at once, each in its thread: the accent one chooses is only its own.
#[cfg(test)]
fn marks<T>(ask: impl FnOnce(&Marks) -> T) -> T {
    thread_local!(static NOW: Marks = const { first() });
    NOW.with(ask)
}

pub fn colour([r, g, b]: Rgb) -> Color {
    Color { A: 255, R: r, G: g, B: b }
}

pub fn rgb() -> Rgb {
    of(Accent::Own)
}

fn of(which: Accent) -> Rgb {
    let [_, r, g, b] = marks(|m| m[which as usize].load(Relaxed)).to_be_bytes();
    [r, g, b]
}

/// What a flat bar goes by: Windows' colours, or the user's in place of the two.
pub fn colours() -> Colours {
    Colours { light: of(Accent::Light), accent: of(Accent::Filled), solid: marks(|m| m[3].load(Relaxed)) != 0 }
}

pub fn now() -> Color {
    shade(Accent::Own)
}

pub fn shade(which: Accent) -> Color {
    colour(of(which))
}

/// What to write with on `on`, which is an accent.
pub fn ink(on: Color, least: f32) -> Color {
    colour(rules::ink([on.R, on.G, on.B], least))
}

/// White doesn't show on it: words over it are dark.
pub fn is_light() -> bool {
    rules::ink(rgb(), WORDS) == DARK
}

/// It is this one now, for the painter to be told (`Painter::recolour`). While it is still being chosen (not the `last`)
/// what is painted, and the icons, go on with the one before.
///
/// A flat bar goes by Windows' colours, as Windows 10's and Windows 7's do, unless the user has one of their own.
pub fn follow(chosen: rules::Accent, last: bool) -> [Color; 3] {
    let windows = colours::read();
    let (filled, light) = if let rules::Accent::Fixed(own) = chosen { rules::shades(own) } else { (windows.accent, windows.light) };
    let shades = [chosen.colour(windows.accent), filled, light];
    if last {
        marks(|m| m.iter().zip(shades).for_each(|(mark, [r, g, b])| mark.store(u32::from_be_bytes([0, r, g, b]), Relaxed)));
        marks(|m| m[3].store(u32::from(windows.solid), Relaxed));
    }
    shades.map(colour)
}

/// As with Windows' transparency off, for the test that asks.
#[cfg(test)]
pub fn no_glass() {
    marks(|m| m[3].store(1, Relaxed));
}

/// The accent and the dye of our glass are as `chosen` has them, on all there is on the screen. (`last`: as in [`follow`]. The
/// dye may be of the accent, and nothing of it is painted.)
pub fn tell(painter: &Painter, chosen: &Settings, last: bool) -> Result<()> {
    let shades = follow(chosen.accent, last);
    painter.recolour(shades)?;
    painter.blur(chosen.bar_blur)?;
    painter.dye(chosen.dye([shades[0].R, shades[0].G, shades[0].B]))
}

/// The three of them.
pub fn all() -> [Rgb; 3] {
    [Accent::Own, Accent::Filled, Accent::Light].map(of)
}

// ---- The made-up run

/// What `WM_PLAY_ACCENT` asks of the loop.
pub enum Ask {
    /// It is this one; and whether that is the last word, or the hand is still picking it.
    Is(rules::Accent, bool),
    /// The status pill's panel opens, or shuts.
    Panel(bool),
}

pub fn asked(what: usize, colour: isize) -> Ask {
    let [_, r, g, b] = (colour as u32).to_be_bytes();
    match what {
        0 => Ask::Is(rules::Accent::Own, true),
        1 => Ask::Is(rules::Accent::Windows, true),
        2 | 3 => Ask::Is(rules::Accent::Fixed([r, g, b]), what == 2),
        _ => Ask::Panel(what == 4),
    }
}

/// The status pill's panel opens, or shuts, for a play: as this one's.
pub fn panel(opens: bool) {
    unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_PLAY_ACCENT, WPARAM(if opens { 4 } else { 5 }), LPARAM(0)) };
}

/// `--fake-accent`: from one to another by itself, with the panel open for some of them.
pub fn pretend() {
    std::thread::spawn(|| {
        let from = Instant::now();
        let ask = |what: usize, [r, g, b]: Rgb| unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_PLAY_ACCENT, WPARAM(what), LPARAM(u32::from_be_bytes([0, r, g, b]) as isize)) };
        let step = |said: &str, wait: u64, what: usize, colour: Rgb| {
            let painted = PAINTS.load(Relaxed);
            eprintln!("accent at {:.1} s: {said}", from.elapsed().as_secs_f32());
            ask(what, colour);
            std::thread::sleep(Duration::from_millis(wait));
            eprintln!("  painted {} for it", PAINTS.load(Relaxed) - painted);
        };
        let (none, [sky, .., coral, _, _]) = ([0; 3], rules::PRESETS);
        step("lumbak's own", 2000, 0, none);
        step("Windows' own", 1800, 1, none);
        step("the panel opens", 1500, 4, none);
        step("a ready one, blue", 1500, 2, sky);
        step("another, coral", 1500, 2, coral);
        eprintln!("accent at {:.1} s: one picked by hand, around the hues for 2 s; what is painted waits", from.elapsed().as_secs_f32());
        let (hues, painted) = (60, PAINTS.load(Relaxed));
        let hue = |n: u32| mixed((n as f32 / hues as f32, 0.6, 0.9));
        for n in 0..hues {
            ask(3, hue(n));
            std::thread::sleep(Duration::from_millis(33));
        }
        eprintln!("  painted {} for it", PAINTS.load(Relaxed) - painted);
        step("let go: a violet", 1500, 2, hue(46));
        step("a light one: what is written on it is dark", 2500, 2, [255, 226, 110]);
        step("the panel shuts", 1200, 5, none);
        step("lumbak's own again", 1500, 0, none);
        eprintln!("accent at {:.1} s: done", from.elapsed().as_secs_f32());
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rules::WHITE;

    #[test]
    fn what_is_painted_waits_for_the_hand_to_let_go() {
        assert_eq!((rgb(), is_light(), ink(now(), SIGNS)), (OWN, false, colour(DARK)));
        let yellow = [255, 230, 0];
        assert_eq!(follow(rules::Accent::Fixed(yellow), false)[0], colour(yellow));
        assert_eq!(rgb(), OWN);
        let told = follow(rules::Accent::Fixed(yellow), true);
        assert_eq!((told[0], is_light(), ink(now(), WORDS)), (now(), true, colour(DARK)));
        assert_eq!((told[1], ink(told[1], WORDS)), (shade(Accent::Filled), colour(WHITE)));
        let windows = colours::read();
        assert_eq!(follow(rules::Accent::Own, true), [colour(OWN), colour(windows.accent), colour(windows.light)]);
        assert_eq!(super::colours(), windows);
        assert_eq!(follow(rules::Accent::Windows, true)[0], colour(windows.accent));
    }
}
