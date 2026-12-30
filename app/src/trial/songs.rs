//! `--fake-songs`: in place of what is playing, a made-up run of songs. Nothing of the user's music is read, listened to or
//! touched. Each step is said on stderr with its time, and with how much the one before painted.
use crate::{Icon, MAIN, MEDIA, WM_MEDIA_READ, WM_SONGS, levels, media, post};
use lumbak_compose::PAINTS;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostThreadMessageW;

/// What the loop is asked with `WM_SONGS`: open the pill's panel, shut it, let go of the line; and any other number, up to
/// 100, has it in the hand at so many hundredths.
pub const OPEN: usize = 1000;
pub const SHUT: usize = 1001;
pub const DROP: usize = 1002;

/// The app that plays them, which every PC has.
const APP: &str = r"C:\Windows\explorer.exe";
/// Both its names, for two of the steps.
const LONG: (&str, &str) = ("A made-up song with quite a long name", "Nobody and some others");

/// A picture of two colours, wider than it is high as a video's.
fn picture(top: [u8; 3], foot: [u8; 3]) -> Option<Arc<Icon>> {
    let (w, h) = (128u32, 96u32);
    let mix = |a: u8, b: u8, t: u32| (a as u32 + (b as u32 * t) / w).min(255) as u8;
    let bgra = (0..w * h).flat_map(|i| {
        let (x, y) = (i % w, i / w);
        let c = if (x as i32 - 64).pow(2) + (y as i32 - 48).pow(2) < 700 { [240; 3] } else { [mix(top[0], foot[0], x), mix(top[1], foot[1], y), mix(top[2], foot[2], x)] };
        [c[2], c[1], c[0], 255]
    });
    Some(Arc::new(Icon { w, h, bgra: bgra.collect() }))
}

fn track((title, artist): (&str, &str), app: &str, playing: bool, times: Option<(u64, u64)>) -> media::Track {
    let secs = |s| Some(Duration::from_secs(s));
    media::Track { title: title.into(), artist: artist.into(), app: app.into(), playing, position: times.and_then(|t| secs(t.0)), length: times.and_then(|t| secs(t.1)), can_next: true, can_previous: true, can_seek: true, shuffle: None, repeat: None, rate: 1.0, read: Instant::now() }
}

pub fn play(track: Option<media::Track>, cover: Option<Arc<Icon>>) {
    crate::feeds::sources::no_more();
    *MEDIA.lock().unwrap_or_else(|e| e.into_inner()) = (track, cover);
    post(WM_MEDIA_READ);
}

/// The loop is asked that, with that word of its own.
pub fn ask_of(word: u32, what: usize) {
    unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), word, WPARAM(what), LPARAM(0)) };
}

/// The pill's run (32 s), and then the card's (35 s): `--fake-songs panel` plays that one alone.
pub fn pretend() {
    let panel = std::env::args().skip_while(|arg| arg != "--fake-songs").nth(1).is_some_and(|arg| arg == "panel");
    std::thread::spawn(move || {
        if !panel {
            pill();
        }
        card();
    });
}

/// A song with its picture; another that comes through it, with a longer name; one with no picture, which has its player's
/// icon instead; its picture, late; paused and playing again; the shortest name; two at once; and none.
fn pill() {
    let (red, green, violet) = (picture([190, 30, 40], [60, 90, 20]), picture([10, 120, 90], [20, 100, 120]), picture([80, 40, 200], [150, 40, 20]));
    // The song and who sings it, its picture, whether it plays, ms to the next.
    let steps = [
        (None, None, false, 2500),
        (Some(("Made-up song", "Nobody")), red, true, 9000),
        (Some(LONG), green, true, 3000),
        (Some(("Without a picture", "Nobody")), None, true, 2500),
        (Some(("Without a picture", "Nobody")), violet.clone(), true, 2500),
        (Some(("Without a picture", "Nobody")), violet.clone(), false, 2500),
        (Some(("Without a picture", "Nobody")), violet, true, 2500),
        (Some(("Hi", "")), None, true, 2500),
        (Some(("One", "Nobody")), picture([200, 160, 20], [20, 40, 90]), true, 90),
        (Some(("Two", "Nobody")), picture([20, 60, 160], [90, 90, 40]), true, 2500),
        (None, None, false, 0),
    ];
    for (n, (song, cover, playing, wait)) in steps.into_iter().enumerate() {
        let (painted, told) = (PAINTS.load(Relaxed), levels::BEATS.load(Relaxed));
        eprintln!("song {n}: {song:?}, plays: {playing}");
        play(song.map(|song| track(song, APP, playing, None)), cover);
        // What a change of song takes is painted by then; after it, only the waves move.
        let settled = wait.min(600);
        std::thread::sleep(Duration::from_millis(settled));
        let still = PAINTS.load(Relaxed);
        std::thread::sleep(Duration::from_millis(wait - settled));
        eprintln!("  painted {} for it and {} after; waves told {} times in {wait} ms", still - painted, PAINTS.load(Relaxed) - still, levels::BEATS.load(Relaxed) - told);
    }
}

/// The panel opens by itself, and its card goes through all it can show.
fn card() {
    let from = Instant::now();
    let ask = |what: usize| ask_of(WM_SONGS, what);
    let step = |what: &str, wait: u64, does: &dyn Fn()| {
        let painted = PAINTS.load(Relaxed);
        eprintln!("card at {:.1} s: {what}", from.elapsed().as_secs_f32());
        does();
        std::thread::sleep(Duration::from_millis(wait.min(600)));
        let still = PAINTS.load(Relaxed);
        std::thread::sleep(Duration::from_millis(wait.saturating_sub(600)));
        eprintln!("  painted {} for it and {} after", still - painted, PAINTS.load(Relaxed) - still);
    };
    let (red, green, gold) = (picture([190, 30, 40], [60, 90, 20]), picture([10, 120, 90], [20, 100, 120]), picture([200, 160, 20], [20, 40, 90]));
    step("nothing plays", 1500, &|| play(None, None));
    step("the panel opens with no card", 1500, &|| ask(OPEN));
    step("a song with its cover: the card comes, and the panel grows", 4000, &|| play(Some(track(("Made-up song", "Nobody"), APP, true, Some((72, 225)))), red.clone()));
    step("another over it, over an hour long, its names cut", 3000, &|| play(Some(track(("A made-up song with quite a long name that has no room", LONG.1), APP, true, Some((3538, 3723)))), green.clone()));
    step("one with no cover: its app's icon", 3000, &|| play(Some(track(("Without a cover", "Nobody"), APP, true, Some((5, 250)))), None));
    step("with neither: a note; and no artist", 2500, &|| play(Some(track(("Without an app either", ""), "", true, Some((30, 250)))), None));
    step("with no length: no line, and the buttons take its room", 2500, &|| play(Some(track(("A made-up station", "Live"), APP, true, None)), gold.clone()));
    let song = |playing, at| play(Some(track(("Made-up song", "Nobody"), APP, playing, Some((at, 225)))), red.clone());
    step("with a length again", 2500, &|| song(true, 100));
    step("paused", 2000, &|| song(false, 102));
    step("playing again", 1500, &|| song(true, 102));
    step("the line in the hand, from 45 to 85 hundredths", 1200, &|| {
        for at in (45..=85).step_by(2) {
            ask(at);
            std::thread::sleep(Duration::from_millis(30));
        }
    });
    step("let go: it plays on from there", 2500, &|| ask(DROP));
    step("a seek of the player's own, to 3 s before the end", 4500, &|| song(true, 222));
    step("nothing plays: the card goes", 1500, &|| play(None, None));
    step("the panel shuts", 800, &|| ask(SHUT));
    eprintln!("card at {:.1} s: done", from.elapsed().as_secs_f32());
}
