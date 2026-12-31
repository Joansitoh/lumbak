//! `--fake-float`: the big player leaves its bar and goes back, by itself, with a made-up song. The clicks and the drag are
//! posted to it, and no player, no sound and no server is asked anything.
use crate::bar::Bar;
use crate::trial::player::{FIRST, picture, playing};
use crate::trial::songs::play;
use crate::{Event, Spot, WM_FAKE_FLOAT, WM_PLAYER};
use lumbak_compose::PAINTS;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

/// What is clicked, by its place here.
const SPOTS: [Spot; 4] = [Spot::Player, Spot::Pin, Spot::Lyrics, Spot::Back];
/// From here on it is the hand: the button goes down on its cover; and it is so many steps from there; and it comes up.
const DOWN: usize = 100;
const STEPS: usize = 24;
const UP: usize = DOWN + STEPS + 1;

/// What the pointer does at that step, on the bar that has the player.
pub fn does(step: usize, bar: &Bar) -> Option<Event> {
    let h = bar.screen.input();
    if let Some(spot) = SPOTS.get(step) {
        let (x, y) = bar.middle_of(*spot)?;
        return Some(Event::Click(h, x, y));
    }
    // (The hand stays where it took it: each step is so much from there.)
    let at = bar.at();
    let on = (at.x + at.w / 2.0, at.y + 90.0 * bar.screen.scale);
    Some(match step {
        DOWN => Event::Press(h, on.0, on.1),
        UP => Event::Click(h, on.0, on.1),
        _ => Event::Move(h, on.0 - 14.0 * bar.screen.scale, on.1 - 6.0 * bar.screen.scale),
    })
}

pub fn pretend() {
    lumbak_core::aside::spawn(|| {
        let from = Instant::now();
        let step = |what: &str, wait: u64, does: &dyn Fn()| {
            let painted = PAINTS.load(Relaxed);
            eprintln!("float at {:.1} s: {what}", from.elapsed().as_secs_f32());
            does();
            std::thread::sleep(Duration::from_millis(wait));
            eprintln!("  painted {}", PAINTS.load(Relaxed) - painted);
        };
        let click = |spot: Spot| SPOTS.iter().position(|s| *s == spot).into_iter().for_each(|n| crate::post_with(WM_FAKE_FLOAT, n, 0));
        let song = |on: bool| play(Some(playing(FIRST, 72 + from.elapsed().as_secs(), on)), picture([236.0, 120.0, 60.0], [90.0, 30.0, 60.0]));
        step("a song, and the panel opens", 1200, &|| {
            song(true);
            crate::post_with(WM_PLAYER, crate::trial::player::OPEN, 0);
        });
        step("a click on its card: the big player", 1400, &|| click(Spot::Player));
        step("its pin: it goes, and comes free on the screen; its pill is one again", 1800, &|| click(Spot::Pin));
        step("dragged by its cover", 1000, &|| {
            for n in DOWN..=UP {
                crate::post_with(WM_FAKE_FLOAT, n, 0);
                std::thread::sleep(Duration::from_millis(16));
            }
        });
        step("its lyrics", 2600, &|| click(Spot::Lyrics));
        step("asked for again: it shows where it is", 1200, &|| {
            crate::post_with(WM_PLAYER, crate::trial::player::OPEN, 0);
            std::thread::sleep(Duration::from_millis(600));
            crate::post_with(WM_PLAYER, crate::trial::player::CLICKS, 0);
        });
        step("the panel shuts, and it stays", 700, &|| crate::post_with(WM_PLAYER, crate::trial::player::SHUT, 0));
        step("paused", 600, &|| song(false));
        step("back to its cover", 900, &|| click(Spot::Back));
        step("its pin again: back into the bar, open", 1700, &|| click(Spot::Pin));
        step("the panel shuts, and nothing plays", 800, &|| {
            crate::post_with(WM_PLAYER, crate::trial::player::SHUT, 0);
            play(None, None);
        });
        eprintln!("float at {:.1} s: done", from.elapsed().as_secs_f32());
    });
}
