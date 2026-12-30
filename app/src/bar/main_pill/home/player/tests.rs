use crate::bar::seen::{SIZE, Seen};
use super::*;
use crate::feeds::lyrics::Said;
use lumbak_core::lyrics::{Line, Lyrics};
use lumbak_core::settings::{Look, Settings};
use std::time::Duration;

/// A picture of a red kind, brighter in the middle.
fn picture(side: u32) -> Arc<Icon> {
    let half = side as f32 / 2.0;
    let of = |i: u32| {
        let far = ((i % side) as f32 - half).hypot((i / side) as f32 - half) / half;
        let part = |v: f32| (v * (1.2 - 0.6 * far)).clamp(0.0, 255.0) as u8;
        [part(40.0), part(70.0), part(200.0), 255]
    };
    Arc::new(Icon { w: side, h: side, bgra: (0..side * side).flat_map(of).collect() })
}

fn track(title: &str, playing: bool) -> Track {
    Track { title: title.into(), artist: "Nobody and some others".into(), app: "made up".into(), playing }
}

fn all() -> Now {
    Now { cover: Some(picture(64)), previous: true, next: true, shuffle: Some(true), repeat: Some(Repeat::Off), sound: Some((3, 0.6, false)), lyrics: None }
}

fn at(secs: u64, rate: f64) -> Option<Played> {
    Played::new(Duration::from_secs(secs), Instant::now(), Duration::from_secs(200), rate, true)
}

fn day<'a>(track: Option<&'a Track>, played: Option<Played>) -> Home<'a> {
    Home { among: None, greeting: "Hello", date: "Today", time: "12:34", today: Date { year: 2026, month: 12, day: 26 }, shown: (2026, 12), month: "December 2026", days: ["M"; 7], track, cover: None, own: None, played, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None }
}

/// The panel open on a bar that isn't there, and the player in its place.
fn opened(look: Look, position: Edge, scale: f32, now: Now) -> Result<Seen> {
    let mut t = Seen::with(Settings { look, position, ..Settings::default() }, scale)?;
    let one = track("A made-up song", true);
    let home = day(Some(&one), at(50, 1.0));
    t.bar.say(&Face::Media(one.clone()), &mut Icons::new(), None)?;
    t.bar.head(&t.painter, &home, &mut Icons::new())?;
    t.bar.open(Some(Panel::Home))?;
    t.bar.play_big(&t.painter, &home, now, &mut Icons::new())?;
    Ok(t)
}

fn tell(t: &mut Seen, home: &Home, now: Now) -> Result<usize> {
    t.bar.hear(now);
    t.bar.head(&t.painter, home, &mut Icons::new())?;
    Ok(t.bar.home.parts.iter().filter(|p| p.new).count())
}

/// On every edge, in both looks, it is whole on the screen, all it has is in it, and a click lands where it is seen;
/// and the panel comes back as it was.
#[test]
fn it_takes_the_place_of_the_panel_and_gives_it_back() -> Result<()> {
    for (look, position) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
        let mut t = opened(look, position, 1.0, all())?;
        let on = t.bar.panel_at(Panel::Home);
        assert!(t.bar.playing() && on.x >= 0.0 && on.y >= 0.0 && on.x + on.w <= SIZE.0 as f32 && on.y + on.h <= SIZE.1 as f32, "{look:?} {position:?} {on:?}");
        for spot in [Spot::Back, Spot::Previous, Spot::Play, Spot::Next, Spot::Seek, Spot::Hush(3), Spot::App(3), Spot::Shuffle, Spot::Outputs, Spot::Repeat] {
            let s = t.bar.spots.iter().find(|s| s.1 == spot).unwrap_or_else(|| panic!("{spot:?}")).0;
            assert!(s.x >= 0.0 && s.y >= 0.0 && s.x + s.w <= on.w && s.y + s.h <= on.h, "{spot:?} {s:?} in {on:?}");
            assert!(t.bar.beneath(on.x + s.x + s.w / 2.0, on.y + s.y + s.h / 2.0) == Some(Hit::Home(spot)), "{look:?} {position:?} {spot:?}");
        }
        assert!(t.bar.beneath(on.x + on.w / 2.0, on.y + 80.0) == Some(Hit::Home(Spot::Bring)));
        if (look, position) == (Look::Islands, Edge::Bottom) {
            t.seen("player")?;
        }
        t.bar.shrink()?;
        let one = track("A made-up song", true);
        assert_eq!(tell(&mut t, &day(Some(&one), at(50, 1.0)), Now::default())?, 0, "the panel is as it was");
        assert!(!t.bar.playing() && t.bar.home_size().0 == t.bar.home_wide().0);
    }
    Ok(())
}

/// Playing on, pausing and another volume paint next to nothing; and it goes with the panel, with nothing left counting.
#[test]
fn only_what_is_another_is_painted() -> Result<()> {
    let mut t = opened(Look::Islands, Edge::Bottom, 1.0, all())?;
    let (one, two) = (track("A made-up song", true), track("Another", true));
    let mut now = all();
    now.cover = t.bar.player.as_ref().and_then(|p| p.now.cover.clone());
    assert_eq!(tell(&mut t, &day(Some(&one), at(90, 1.0)), now.clone())?, 0);
    assert!(t.bar.home.timer != 0);
    assert_eq!(tell(&mut t, &day(Some(&one), at(90, 1.0)), Now { sound: Some((3, 0.2, false)), ..now.clone() })?, 0);
    assert_eq!(tell(&mut t, &day(Some(&track("A made-up song", false)), at(91, 0.0)), now.clone())?, 1);
    assert!(t.bar.home.timer == 0);
    assert_eq!(tell(&mut t, &day(Some(&two), at(0, 1.0)), Now { shuffle: Some(false), ..now })?, 3);
    t.bar.open(None)?;
    assert!(!t.bar.playing() && t.bar.home.timer == 0 && !t.bar.mixing());
    Ok(())
}

/// Only what the player can do is there to press; and with nothing playing it says so and there is nothing.
#[test]
fn what_a_player_cannot_do_is_not_there() -> Result<()> {
    let mut t = opened(Look::Islands, Edge::Bottom, 1.5, Now { previous: false, next: true, ..Now::default() })?;
    let has = |t: &Seen, spot| t.bar.spots.iter().any(|s| s.1 == spot);
    assert!([Spot::Previous, Spot::Shuffle, Spot::Repeat].into_iter().all(|s| !has(&t, s)) && has(&t, Spot::Next) && has(&t, Spot::Outputs));
    t.seen("player-little")?;
    tell(&mut t, &day(None, None), Now::default())?;
    assert!(![Spot::Play, Spot::Seek, Spot::Bring].into_iter().any(|s| has(&t, s)) && has(&t, Spot::Back));
    t.seen("player-nothing")?;
    Ok(())
}

/// Its app's own button, inside its margins: only it is painted when it is drawn otherwise.
#[test]
fn the_like_is_beside_the_players_buttons() -> Result<()> {
    use crate::trial::calls::like;
    let mut t = opened(Look::Islands, Edge::Bottom, 1.0, all())?;
    let (one, mut now) = (track("A made-up song", true), all());
    now.cover = t.bar.player.as_ref().and_then(|p| p.now.cover.clone());
    let own = |liked, on| Button { id: 1, tip: String::new(), picture: Some(like(liked)), on, answers: on, dismisses: false, like: Some(liked) };
    for (own, name) in [(own(false, true), "player-like"), (own(true, true), "player-liked"), (own(false, false), "player-like-dim")] {
        assert_eq!(tell(&mut t, &Home { own: Some(&own), ..day(Some(&one), at(50, 0.0)) }, now.clone())?, 1);
        let at = |spot| t.bar.spots.iter().find(|s| s.1 == spot).unwrap().0;
        let (like, next) = (at(Spot::Own), at(Spot::Next));
        assert!(like.x >= next.x + next.w && like.y == next.y && like.x + like.w <= WIDE - EDGE, "{like:?}");
        crate::bar::seen::looked_at(&t, name)?;
    }
    tell(&mut t, &day(Some(&one), at(50, 0.0)), now)?;
    assert!(!t.bar.spots.iter().any(|s| s.1 == Spot::Own));
    Ok(())
}

/// Its app's volume is a slider: taken, it goes with the pointer.
#[test]
fn the_volume_is_dragged() -> Result<()> {
    let mut t = opened(Look::Islands, Edge::Bottom, 1.0, all())?;
    let line = t.bar.line_of(Spot::App(3)).unwrap();
    assert_eq!(t.bar.grab(line.x + line.w / 2.0, line.y + 5.0)?, Some((Spot::App(3), 0.5)));
    assert_eq!(t.bar.drag(line.x + 2.0 * line.w, 0.0)?, Some((Spot::App(3), 1.0)));
    assert!(t.bar.player.as_ref().unwrap().loud.as_ref().unwrap().1 == 1.0 && t.bar.drop_slider()?);
    Ok(())
}

fn sung(lyrics: Lyrics) -> Option<Said> {
    Some(Said::Here(Arc::new(lyrics)))
}

/// A line each two seconds; the words of the even ones are timed.
fn timed(many: usize) -> Option<Said> {
    let line = |n: usize| {
        let (at, long) = (Duration::from_secs(2 * n as u64), if n % 3 == 0 { " and it goes on to the next one, so long it is" } else { "" });
        let words = [(at, 0), (at + Duration::from_millis(900), 5)];
        Line { at, text: format!("Line {n}{long}"), words: if n % 2 == 0 { words.into() } else { Vec::new() } }
    };
    sung(Lyrics::Timed((0..many).map(line).collect()))
}

fn sings(t: &mut Seen, played: Option<Played>, lyrics: &Option<Said>) -> Result<usize> {
    let one = track("A made-up song", true);
    t.bar.sing(true);
    tell(t, &day(Some(&one), played), Now { lyrics: lyrics.clone(), cover: t.bar.player.as_ref().and_then(|p| p.now.cover.clone()), ..all() })
}

/// The cover goes to its corner with the names beside it, the lines are under them, and it all goes back; nothing is
/// out of its place on any edge, nor on a low screen.
#[test]
fn the_lyrics_take_the_place_of_the_cover() -> Result<()> {
    for (look, position, scale) in [(Look::Islands, Edge::Bottom, 1.0), (Look::Islands, Edge::Left, 1.5), (Look::Base, Edge::Top, 1.0), (Look::Base, Edge::Right, 1.0)] {
        let mut t = opened(look, position, scale, all())?;
        let spot = |t: &Seen, spot| t.bar.spots.iter().find(|s| s.1 == spot).map(|s| s.0);
        let whole = t.bar.player.as_ref().unwrap().slot.to();
        // (Only its key is another piece: the names go, they aren't painted.)
        assert_eq!(sings(&mut t, at(21, 1.0), &timed(40))?, 1, "{look:?} {position:?}");
        let (on, list, slot) = (t.bar.panel_at(Panel::Home), spot(&t, Spot::Verses).unwrap(), t.bar.player.as_ref().unwrap().slot.to());
        assert!(slot.w == slot.h && slot.w < whole.w / 4.0 && slot.y + on.h + slot.h < list.y, "{slot:?} {list:?}");
        assert!(list.h > 60.0 && list.y + list.h < spot(&t, Spot::Seek).unwrap().y, "{list:?}");
        assert!(t.bar.beneath(on.x + on.w / 2.0, on.y + list.y + 20.0) == Some(Hit::Home(Spot::Verses)));
        if position == Edge::Bottom || position == Edge::Left {
            t.seen(&format!("lyrics-{position:?}"))?;
        }
        t.bar.sing(false);
        let one = track("A made-up song", true);
        let now = t.bar.player.as_ref().unwrap().now.clone();
        assert_eq!(tell(&mut t, &day(Some(&one), at(21, 1.0)), Now { lyrics: None, ..now })?, 1);
        assert!(t.bar.player.as_ref().unwrap().slot.to() == whole && spot(&t, Spot::Verses).is_none() && t.bar.home.due.is_none());
    }
    Ok(())
}

/// It goes on by itself, line after line, painting only what comes near; and rests when it is paused.
#[test]
fn the_line_that_is_sung_is_kept_in_its_place() -> Result<()> {
    let mut t = opened(Look::Islands, Edge::Bottom, 1.0, all())?;
    let lyrics = timed(100);
    let wait = |t: &Seen| t.bar.home.due.map(|due| due.saturating_duration_since(Instant::now()).as_millis());
    sings(&mut t, at(21, 1.0), &lyrics)?;
    // (Lit 150 ms before it is sung.)
    assert!((600..=850).contains(&wait(&t).unwrap()), "{:?}", wait(&t));
    let state = |t: &Seen| t.bar.player.as_ref().unwrap().verses.as_ref().unwrap().state();
    let (n, down, there) = state(&t);
    assert!(n == Some(10) && down > 0.0 && there < 40, "{:?}", state(&t));
    sings(&mut t, at(23, 1.0), &lyrics)?;
    assert!(state(&t).0 == Some(11) && state(&t).1 > down);
    // A silence of nothing to do: paused, no line is due.
    sings(&mut t, at(23, 0.0), &lyrics)?;
    assert_eq!(t.bar.home.due, None);
    // The wheel takes it, and it goes back later, paused or not.
    let down = state(&t).1;
    t.bar.roll_lyrics(&t.painter, 3.0)?;
    assert!(state(&t).1 < down && (3500..=4000).contains(&wait(&t).unwrap()));
    t.bar.roll_lyrics(&t.painter, 999.0)?;
    assert_eq!(state(&t).1, 0.0);
    // A click on the first line goes to it, and the list is let go.
    let (on, list) = (t.bar.panel_at(Panel::Home), t.bar.spots.iter().find(|s| s.1 == Spot::Verses).unwrap().0);
    assert_eq!(t.bar.line_there(on.y + list.y + 40.0).map(|p| p.at), Some(Duration::ZERO));
    assert_eq!(t.bar.home.due, None);
    // Far away: other lines, and no more of them than before.
    sings(&mut t, at(150, 1.0), &lyrics)?;
    assert!(state(&t).0 == Some(75) && state(&t).2 < 40, "{:?}", state(&t));
    Ok(())
}

/// With no times it only goes with the wheel, and what there is none of is said; long lines, none, and many.
#[test]
fn without_times_nothing_moves_by_itself() -> Result<()> {
    let mut t = opened(Look::Islands, Edge::Bottom, 1.0, all())?;
    let long = "Aword ".repeat(60);
    let many = sung(Lyrics::Plain((0..900).map(|n| if n % 5 == 4 { String::new() } else if n == 2 { long.clone() } else { format!("Line {n}") }).collect()));
    let state = |t: &Seen| t.bar.player.as_ref().unwrap().verses.as_ref().unwrap().state();
    for (n, lyrics) in [many, sung(Lyrics::Missing), sung(Lyrics::Instrumental), Some(Said::Looking), Some(Said::Failed), None].into_iter().enumerate() {
        sings(&mut t, at(50, 1.0), &lyrics)?;
        assert!(state(&t).0.is_none() && state(&t).1 == 0.0 && t.bar.home.due.is_none());
        t.bar.roll_lyrics(&t.painter, -5.0)?;
        assert!((state(&t).1 > 0.0) == (n == 0) && t.bar.home.due.is_none());
        assert!(t.bar.line_there(300.0).is_none());
        if n < 2 {
            t.bar.roll_lyrics(&t.painter, 4.0)?;
            t.seen(if n == 0 { "lyrics-plain" } else { "lyrics-none" })?;
        }
    }
    Ok(())
}
