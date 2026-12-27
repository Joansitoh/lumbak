//! `--fake-player`: the big player by itself, with made-up songs. It opens from the pill's panel, goes through what it can
//! show, and all is as before: the clicks are posted to it, and no player, no sound and no server is asked anything.
use crate::songs::{ask_of, play};
use crate::{Icon, WM_PLAYER, media};
use lumbak_compose::PAINTS;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

/// What the loop does at each: the pill's panel opens, or shuts; or a click on something in it.
pub const OPEN: usize = 0;
pub const SHUT: usize = 1;
/// (And from here on, what is clicked.)
pub const CLICKS: usize = 2;
pub const SPOTS: [crate::Spot; 4] = [crate::Spot::Player, crate::Spot::Shuffle, crate::Spot::Repeat, crate::Spot::Back];
/// (The line in the hand, at so many hundredths; and let go.)
pub const HOLD: usize = 100;
pub const DROP: usize = 201;

/// The first of the made-up apps of the mixer (`mixer::made_up`), so that it has a volume.
const APP: &str = r"shell:AppsFolder\MSEdge";

/// A disc over the dusk of two colours.
fn picture(top: [f32; 3], foot: [f32; 3]) -> Option<Arc<Icon>> {
    const SIDE: u32 = 480;
    let of = |i: u32| {
        let (x, y) = ((i % SIDE) as f32 / SIDE as f32, (i / SIDE) as f32 / SIDE as f32);
        let disc = (((0.24 - (x - 0.58).hypot(y - 0.4)) * 90.0).clamp(0.0, 1.0)) * 0.75;
        let c: [f32; 3] = std::array::from_fn(|n| {
            let ground = top[n] + (foot[n] - top[n]) * y;
            ground + (250.0 - ground) * disc
        });
        [c[2] as u8, c[1] as u8, c[0] as u8, 255]
    };
    Some(Arc::new(Icon { w: SIDE, h: SIDE, bgra: (0..SIDE * SIDE).flat_map(of).collect() }))
}

pub fn pretend() {
    std::thread::spawn(|| {
        let from = Instant::now();
        let ask = |what: usize| ask_of(WM_PLAYER, what);
        let step = |what: &str, wait: u64, does: &dyn Fn()| {
            let painted = PAINTS.load(Relaxed);
            eprintln!("player at {:.1} s: {what}", from.elapsed().as_secs_f32());
            does();
            std::thread::sleep(Duration::from_millis(wait));
            eprintln!("  painted {}", PAINTS.load(Relaxed) - painted);
        };
        let song = |title: &str, at: u64, playing: bool, cover: &Option<Arc<Icon>>| {
            let secs = |s| Some(Duration::from_secs(s));
            let track = media::Track { title: title.into(), artist: "Nobody and some others".into(), app: APP.into(), playing, position: secs(at), length: secs(214), can_next: true, can_previous: true, can_seek: true, shuffle: Some(false), repeat: Some(media::Repeat::Off), rate: 1.0, read: Instant::now() };
            play(Some(track), cover.clone());
        };
        let click = |n: usize| ask(CLICKS + n);
        let (dusk, sea) = (picture([236.0, 120.0, 60.0], [90.0, 30.0, 60.0]), picture([40.0, 130.0, 190.0], [10.0, 50.0, 90.0]));
        step("a song, and the panel opens", 1200, &|| {
            song("A made-up song", 72, true, &dusk);
            ask(OPEN);
        });
        step("a click on its card: the big player", 2600, &|| click(0));
        step("in no order, and again", 900, &|| {
            click(1);
            click(2);
        });
        step("another song crosses it", 1800, &|| song("Another one, with a name so long that it has no room at all", 0, true, &sea));
        step("paused", 900, &|| song("Another one, with a name so long that it has no room at all", 2, false, &sea));
        step("and with no picture: its app's icon", 1500, &|| song("Without a picture", 30, true, &None));
        step("the line in the hand", 900, &|| {
            for at in (15..=70).step_by(5) {
                ask(HOLD + at);
                std::thread::sleep(Duration::from_millis(30));
            }
            ask(DROP);
        });
        step("back to the panel", 1200, &|| click(3));
        step("which shuts, and nothing plays", 800, &|| {
            ask(SHUT);
            play(None, None);
        });
        eprintln!("player at {:.1} s: done", from.elapsed().as_secs_f32());
    });
}
