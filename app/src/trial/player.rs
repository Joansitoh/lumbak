//! `--fake-player`: three made-up sources on the card of what is playing, which goes from one to another; and then the big player, with
//! made-up songs. It opens from the pill's panel, goes through what it can show, and all is as before: the clicks are posted to it, and no player, no sound and no server is asked anything.
use crate::feeds::lyrics::Said;
use crate::trial::songs::play;
use crate::{Icon, WM_PLAYER, media};
use lumbak_compose::PAINTS;
use lumbak_core::lyrics::{Line, Lyrics};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

/// What the loop does at each: the pill's panel opens, or shuts; or a click on something in it.
pub const OPEN: usize = 0;
pub const SHUT: usize = 1;
/// (And from here on, what is clicked.)
pub const CLICKS: usize = 2;
pub const SPOTS: [crate::Spot; 9] = [crate::Spot::Player, crate::Spot::Shuffle, crate::Spot::Repeat, crate::Spot::Back, crate::Spot::Lyrics, crate::Spot::Verses, crate::Spot::Source(0), crate::Spot::Source(1), crate::Spot::Source(2)];
/// (The line in the hand, at so many hundredths; and let go.)
pub const HOLD: usize = 100;
pub const DROP: usize = 201;
/// (And its card in the hand, from here so many hundredths of its width, with 100 in its place: less is to the right.)
pub const CARD: usize = 300;

/// The first of the made-up apps of the mixer (`mixer::made_up`), so that it has a volume.
const APP: &str = r"shell:AppsFolder\MSEdge";

/// The song with no picture, which has no lyrics either; and the one whose words are timed.
const BARE: &str = "Without a picture";
pub const FIRST: &str = "A made-up song";
const LONG: &str = "Another one, with a name so long that it has no room at all";

/// In place of what a server would say of that song: lines from its first minute on.
pub fn lyrics(title: &str) -> Said {
    let texts = ["Here is a line that nobody wrote", "and here comes another", "a longer one, for it to go on to a second line and see how it stands", "then a short one", "and it goes on", "with nothing to say", "until the last"];
    let line = |n: usize| {
        let (text, at) = (texts[n % texts.len()], Duration::from_millis(60_000 + 1_400 * n as u64));
        let begins = text.split(' ').scan(0, |from, word| Some(std::mem::replace(from, *from + word.len() + 1)));
        let words = begins.enumerate().map(|(i, from)| (at + Duration::from_millis(90 * i as u64), from));
        Line { at, text: text.into(), words: if title == FIRST { words.collect() } else { Vec::new() } }
    };
    Said::Here(Arc::new(if title == BARE { Lyrics::Missing } else { Lyrics::Timed((0..40).map(line).collect()) }))
}

/// A disc over the dusk of two colours.
pub fn picture(top: [f32; 3], foot: [f32; 3]) -> Option<Arc<Icon>> {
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

/// A song that is at that second.
pub fn playing(title: &str, at: u64, playing: bool) -> media::Track {
    let secs = |s| Some(Duration::from_secs(s));
    media::Track { title: title.into(), artist: "Nobody and some others".into(), app: APP.into(), playing, position: secs(at), length: secs(214), can_next: true, can_previous: true, can_seek: true, shuffle: Some(false), repeat: Some(media::Repeat::Off), rate: 1.0, read: Instant::now() }
}

pub fn pretend() {
    lumbak_core::aside::spawn(|| {
        let from = Instant::now();
        let ask = |what: usize| crate::post_with(WM_PLAYER, what, 0);
        let step = |what: &str, wait: u64, does: &dyn Fn()| {
            let painted = PAINTS.load(Relaxed);
            eprintln!("player at {:.1} s: {what}", from.elapsed().as_secs_f32());
            does();
            std::thread::sleep(Duration::from_millis(wait));
            eprintln!("  painted {}", PAINTS.load(Relaxed) - painted);
        };
        let song = |title: &str, at: u64, on: bool, cover: &Option<Arc<Icon>>| play(Some(playing(title, at, on)), cover.clone());
        let click = |n: usize| ask(CLICKS + n);
        let (dusk, sea) = (picture([236.0, 120.0, 60.0], [90.0, 30.0, 60.0]), picture([40.0, 130.0, 190.0], [10.0, 50.0, 90.0]));
        // Of apps every PC has. Nobody's covers: a dark one, a light one, and none.
        let of = |app: &str, title: &str, at: u64, on: bool, cover: &Option<Arc<Icon>>| (media::Track { app: app.into(), ..playing(title, at, on) }, cover.clone());
        let pale = picture([250.0, 240.0, 205.0], [245.0, 200.0, 180.0]);
        let three = || vec![of(APP, FIRST, 72, true, &dusk), of(r"C:\Windows\explorer.exe", "A light one", 20, true, &pale), of(r"C:\Windows\System32\notepad.exe", BARE, 30, false, &None)];
        step("three that have something to play, and the panel opens", 1400, &|| {
            crate::feeds::sources::made_up(three(), 0);
            ask(OPEN);
        });
        step("a click on the next one's dot", 1000, &|| click(7));
        step("and on the last one's", 1000, &|| click(8));
        step("back to the first, two away", 1000, &|| click(6));
        step("the card in the hand, and let go halfway: the next", 1000, &|| {
            for by in (0..=50).step_by(4) {
                ask(CARD + 100 + by);
                std::thread::sleep(Duration::from_millis(16));
            }
            ask(DROP);
        });
        step("not far enough: back to its place", 1000, &|| {
            for by in (0..=20).step_by(4) {
                ask(CARD + 100 + by);
                std::thread::sleep(Duration::from_millis(30));
            }
            std::thread::sleep(Duration::from_millis(120));
            ask(DROP);
        });
        step("which shuts", 700, &|| ask(SHUT));
        step("a song, and the panel opens", 1200, &|| {
            song(FIRST, 72, true, &dusk);
            ask(OPEN);
        });
        step("a click on its card: the big player", 1600, &|| click(0));
        step("in no order, and again", 900, &|| {
            click(1);
            click(2);
        });
        step("its lyrics: the cover goes to its corner", 3000, &|| click(4));
        step("a click on a line", 800, &|| click(5));
        step("another song crosses it", 1700, &|| song(LONG, 63, true, &sea));
        step("paused", 600, &|| song(LONG, 65, false, &sea));
        step("and with no picture and no lyrics: its app's icon", 1000, &|| song(BARE, 30, true, &None));
        step("back to its cover", 1000, &|| click(4));
        step("the line in the hand", 500, &|| {
            for at in (15..=70).step_by(5) {
                ask(HOLD + at);
                std::thread::sleep(Duration::from_millis(30));
            }
            ask(DROP);
        });
        step("back to the panel", 1000, &|| click(3));
        step("which shuts, and nothing plays", 800, &|| {
            ask(SHUT);
            play(None, None);
        });
        eprintln!("player at {:.1} s: done", from.elapsed().as_secs_f32());
    });
}
