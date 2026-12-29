use super::super::seen::{Seen, looked_at};
use super::*;
use crate::fake_player::picture;
use home::Spot;
use lumbak_core::month::Date;
use lumbak_core::settings::{Look, Settings};

pub(in crate::bar) fn one(title: &str, artist: &str, app: &str, cover: Option<Arc<Icon>>, at: u64) -> Song {
    let played = Played::new(Duration::from_secs(at), Instant::now(), Duration::from_secs(214), 0.0, true);
    Song { track: Track { title: title.into(), artist: artist.into(), app: app.into(), playing: true }, cover, played, more: Default::default() }
}

/// A dusk, a pale one and a night; and one with no cover. Each of an app that `Seen` has an icon for.
pub(in crate::bar) fn all() -> Vec<Song> {
    vec![
        one("A made-up song", "Nobody and some others", &Seen::app(1), picture([236.0, 120.0, 60.0], [90.0, 30.0, 60.0]), 72),
        one("Another one, with a name so long that it has no room", "Somebody whose name is as long as that of the song", &Seen::app(2), picture([250.0, 240.0, 205.0], [245.0, 200.0, 180.0]), 20),
        one("Night", "Nobody", &Seen::app(3), picture([20.0, 60.0, 120.0], [6.0, 10.0, 24.0]), 150),
        one("Without a picture", "Nobody", &Seen::app(4), None, 30),
    ]
}

/// The first `many` of those play, and that one shows, with the ones at its sides read.
fn tell(t: &mut Seen, songs: &[Song], at: usize) -> Result<()> {
    let side = |n: Option<usize>| n.and_then(|n| songs.get(n)).cloned();
    let among = Among { ids: (1..=songs.len() as u32).collect(), at, sides: [side(at.checked_sub(1)), side(Some(at + 1))] };
    tell_of(t, &songs[at], &among)
}

fn tell_of(t: &mut Seen, song: &Song, among: &Among) -> Result<()> {
    let home = Home { among: Some(among), greeting: "Hello", date: "Today", time: "12:34", today: Date { year: 2026, month: 12, day: 26 }, shown: (2026, 12), month: "December 2026", days: ["M", "T", "W", "T", "F", "S", "S"], track: Some(&song.track), cover: song.cover.as_ref(), own: None, played: song.played, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None };
    t.bar.head(&t.painter, &home, &mut t.icons)?;
    if t.bar.open.is_none() { t.bar.open(Some(Panel::Home)) } else { Ok(()) }
}

fn deck(t: &Seen) -> &Deck {
    t.bar.home.deck.as_ref().unwrap()
}

fn settled() {
    std::thread::sleep(Duration::from_millis(900));
}

/// One source has no dots and can't be dragged; with several there is a dot for each, up to five, inside the card and on nothing else.
#[test]
fn a_dot_for_each_and_none_for_one() -> Result<()> {
    for (look, scale) in [(Look::Islands, 1.0), (Look::Islands, 1.5), (Look::Base, 1.0)] {
        let mut t = Seen::with(Settings { look, ..Settings::default() }, scale)?;
        let songs = all();
        tell(&mut t, &songs[..1], 0)?;
        let dots = |t: &Seen| t.bar.spots.iter().filter(|s| matches!(s.1, Spot::Source(_))).map(|s| s.0).collect::<Vec<_>>();
        let high = t.bar.home_size().1;
        assert!(dots(&t).is_empty() && !t.bar.card_grab(100.0));
        tell(&mut t, &songs, 1)?;
        let card = t.bar.spots.iter().find(|s| s.1 == Spot::Player).unwrap().0;
        assert_eq!((dots(&t).len(), t.bar.home_size().1), (4, high));
        assert!(dots(&t).iter().all(|d| d.x > card.x && d.x + d.w < card.x + card.w && d.y > card.y));
        let seek = t.bar.spots.iter().find(|s| s.1 == Spot::Seek).unwrap().0;
        assert!(dots(&t).iter().all(|d| d.y + d.h <= seek.y + 5.0 * scale), "{:?} {seek:?}", dots(&t));
        let many: Vec<Song> = (0..9).map(|_| songs[3].clone()).collect();
        tell(&mut t, &many, 6)?;
        assert_eq!(dots(&t).len(), lumbak_core::sources::DOTS);
    }
    Ok(())
}

/// Going to the next paints nothing that was ready, and what is on the card is that one's; one that is far away comes from its side.
#[test]
fn another_comes_as_it_was_painted() -> Result<()> {
    let mut t = Seen::with(Settings::default(), 1.0)?;
    let songs = all();
    tell(&mut t, &songs[..3], 0)?;
    tell(&mut t, &songs[..3], 0)?;
    let ready = |t: &Seen| t.bar.home.parts.iter().filter(|p| p.new).map(|p| p.says.clone()).collect::<Vec<_>>();
    let at = Among { ids: vec![1, 2, 3], at: 1, sides: [None, None] };
    tell_of(&mut t, &songs[1], &at)?;
    assert_eq!((ready(&t), deck(&t).place, deck(&t).faces.len()), (vec![], 1, 2));
    assert!(t.bar.home.parts.iter().any(|p| p.key == Key::Song(songs[1].track.title.clone(), songs[1].track.artist.clone())));
    settled();
    t.bar.tidy();
    // (The first is still at its side.)
    assert_eq!(deck(&t).faces.len(), 2);
    tell(&mut t, &songs[..3], 1)?;
    tell(&mut t, &songs[..3], 2)?;
    tell(&mut t, &songs[..3], 0)?;
    assert_eq!(deck(&t).place, 0);
    settled();
    // The one that shows ends: the next takes its place, from the right.
    let rest = Among { ids: vec![2, 3], at: 0, sides: [None, Some(songs[2].clone())] };
    tell_of(&mut t, &songs[1], &rest)?;
    assert_eq!((deck(&t).place, deck(&t).id, deck(&t).many), (1, 2, 2));
    settled();
    t.bar.card_alone();
    assert_eq!(deck(&t).faces.len(), 1);
    Ok(())
}

/// In the hand it follows the pointer; past a third it goes on, before that back, and where there is none it only gives a little.
#[test]
fn the_card_is_dragged_and_let_go() -> Result<()> {
    let mut t = Seen::with(Settings::default(), 1.0)?;
    let songs = all();
    tell(&mut t, &songs[..3], 0)?;
    tell(&mut t, &songs[..3], 0)?;
    let let_go_at = |t: &mut Seen, to: f32| -> Result<Option<isize>> {
        t.bar.card_hold(to)?;
        std::thread::sleep(Duration::from_millis(100)); // it is held still: no throw
        t.bar.card_let_go()
    };
    // (A press that goes nowhere is a click.)
    assert_eq!([let_go_at(&mut t, 0.001)?, let_go_at(&mut t, -0.2)?, let_go_at(&mut t, 0.9)?, let_go_at(&mut t, -0.5)?], [None, Some(0), Some(0), Some(1)]);
    // A quick one is a throw.
    tell(&mut t, &songs[..3], 1)?;
    settled();
    for n in 0..5 {
        t.bar.card_hold(n as f32 * 0.04)?;
        std::thread::sleep(Duration::from_millis(8));
    }
    assert_eq!(t.bar.card_let_go()?, Some(-1));
    // And by the pointer itself: from the card, and it was no click.
    settled();
    let at = t.bar.home_spot(Spot::Player).unwrap();
    let (x, y) = (at.x + 60.0, at.y + 50.0);
    assert!(t.bar.grab(x, y)?.is_some() && t.bar.drag(x + 30.0, y)?.is_some() && t.bar.drop_slider()?);
    assert!(t.bar.grab(x, y)?.is_some() && !t.bar.drop_slider()?);
    Ok(())
}

/// White words read on the light of any cover, wherever they are.
#[test]
fn words_read_on_the_light_of_any_cover() {
    for main in [[255, 255, 255], [255, 235, 59], [250, 240, 205], [0, 200, 255], [20, 20, 20]] {
        let (r, g, b) = light((main[0], main[1], main[2]));
        assert!(tint::contrast([r, g, b]) >= 7.0);
    }
}

/// For somebody to look at (`LUMBAK_SHOTS`).
#[test]
fn what_it_looks_like() -> Result<()> {
    for scale in [1.0, 1.5] {
        let mut t = Seen::with(Settings::default(), scale)?;
        let songs = all();
        tell(&mut t, &songs[..1], 0)?;
        looked_at(&t, &format!("card-{}-one", scale * 100.0))?;
        for at in 0..songs.len() {
            tell(&mut t, &songs, at)?;
            tell(&mut t, &songs, at)?;
            settled();
            looked_at(&t, &format!("card-{}-{at}", scale * 100.0))?;
        }
        tell(&mut t, &songs, 1)?;
        settled();
        tell(&mut t, &songs, 1)?;
        t.bar.card_hold(-0.45)?;
        looked_at(&t, &format!("card-{}-halfway", scale * 100.0))?;
    }
    Ok(())
}
