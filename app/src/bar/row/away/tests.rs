use crate::bar::seen::{SIZE, Seen};
use super::*;
use crate::bar::Notice;
use lumbak_core::pill::{Notification, Track};
use lumbak_core::settings::{Look, Settings};
use lumbak_core::toast::{Button, Extra, Go, Tone};

const CASES: [(Look, Edge, f32); 8] = [
    (Look::Islands, Edge::Bottom, 1.0),
    (Look::Islands, Edge::Top, 1.25),
    (Look::Islands, Edge::Left, 1.0),
    (Look::Islands, Edge::Right, 1.5),
    (Look::Base, Edge::Bottom, 1.25),
    (Look::Base, Edge::Top, 1.0),
    (Look::Base, Edge::Left, 1.0),
    (Look::Base, Edge::Right, 1.0),
];

/// A bar with a song, on a monitor a full-screen app has: out of the way, its window gone.
fn taken(look: Look, position: Edge, scale: f32) -> Result<Seen> {
    let mut t = Seen::with(Settings { look, position, ..Settings::default() }, scale)?;
    t.bar.say(&Face::Media(Track { title: "A made-up song".into(), artist: "Nobody".into(), app: Seen::app(1), playing: true }), &mut t.icons, None)?;
    t.bar.pretend_taken(true);
    later(&mut t)?;
    t.bar.tidy();
    assert!(t.bar.out() && !t.bar.away.up);
    Ok(t)
}

/// So long after that whatever waits to turn has.
fn later(t: &mut Seen) -> Result<()> {
    let now = Instant::now();
    t.bar.settle(now)?;
    t.bar.settle(now + std::time::Duration::from_secs(1)).map(|_| ())
}

fn comes(t: &mut Seen, id: u32, call: bool) -> Result<()> {
    let note = Notification { id, title: "Somebody".into(), text: "Something they say, on a made-up card".into(), sender: Seen::app(2), call, code: None };
    let extra = Extra { buttons: vec![Button { label: "Open it".into(), go: Go::App("made up".into()), tone: Tone::Plain }], ..Extra::default() };
    t.bar.notice(&t.painter, Some(&Notice { note: &note, name: "Made-up mail", extra: Some(&extra), more: 0, until: None }), &mut t.icons)
}

fn goes(t: &mut Seen) -> Result<()> {
    t.bar.notice(&t.painter, None, &mut t.icons)
}

/// (A point by a side of it, where nothing of the bar is told apart from the card by accident.)
fn on(at: Shape) -> (f32, f32) {
    (at.x + 5.0, at.y + at.h / 2.0)
}

fn whole(at: Shape) -> bool {
    at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= SIZE.0 as f32 && at.y + at.h <= SIZE.1 as f32
}

fn apart(a: Shape, b: Shape) -> bool {
    a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y
}

/// Between the pills it is the taskbar all the same, as deep as the strip no window goes to; hiding by itself, or in the looks of
/// Windows, there is no such air.
#[test]
fn the_air_between_the_pills_is_the_taskbars() -> Result<()> {
    for (look, position, scale) in CASES {
        let mut t = Seen::with(Settings { look, position, ..Settings::default() }, scale)?;
        let air = t.bar.strip();
        assert_eq!(t.bar.pair((air.w, air.h)), (t.bar.screen.long(), t.bar.thickness() as f32), "{look:?} {position:?}");
        // (Its corner is, and no pill nor what is on one.)
        assert!(t.bar.in_air(air.x + 1.0, air.y + 1.0));
        let row = t.bar.shapes();
        assert!(row.iter().filter(|s| s.w > 0.0).all(|s| !t.bar.in_air(s.x + s.w / 2.0, s.y + s.h / 2.0)));
        t.bar.hides(true, false);
        assert!(!t.bar.in_air(air.x + 1.0, air.y + 1.0));
    }
    Ok(())
}

/// Hiding only from under a window, it is in until one is over its place, and comes back when none is.
#[test]
fn it_can_hide_only_from_under_a_window() -> Result<()> {
    for (look, position, scale) in CASES {
        let mut t = Seen::with(Settings { look, position, ..Settings::default() }, scale)?;
        t.bar.hides(true, true);
        later(&mut t)?;
        assert!(!t.bar.out() && t.bar.thickness() == 0);
        let ground = t.bar.stead();
        assert!(t.bar.shapes().iter().filter(|s| s.x >= 0.0 && s.y >= 0.0 && s.x + s.w <= t.bar.screen.size().0 && s.y + s.h <= t.bar.screen.size().1).all(|s| s.x as i32 >= ground.left && s.y as i32 >= ground.top && (s.x + s.w) as i32 <= ground.right + 1 && (s.y + s.h) as i32 <= ground.bottom + 1), "{look:?} {position:?} {ground:?}");
        t.bar.away.covered = true;
        later(&mut t)?;
        // (Those that aren't there wait under the edge. Where it goes back to is the same while it is out.)
        assert!(t.bar.out() && t.bar.stead() == ground, "{look:?} {position:?}");
        t.bar.away.covered = false;
        later(&mut t)?;
        assert!(!t.bar.out());
    }
    Ok(())
}

/// Over a full-screen app only the card is there, in the middle of the edge; nothing else is on the screen or takes the
/// pointer, not even that edge; and once it has gone the bar's window has too.
#[test]
fn over_a_full_screen_app_the_card_is_alone() -> Result<()> {
    for (look, edge, scale) in CASES {
        let mut t = taken(look, edge, scale)?;
        comes(&mut t, 1, false)?;
        later(&mut t)?;
        let at = t.bar.notice_at().unwrap();
        let (from, long) = t.bar.run(at);
        assert!(t.bar.out() && t.bar.away.picture.is_some() && whole(at), "{look:?} {edge:?} {at:?}");
        assert!((from + long / 2.0 - t.bar.screen.long() / 2.0).abs() <= 1.0, "{look:?} {edge:?} {at:?}");
        let pill = Part::Pill as usize;
        for (n, other) in t.bar.shapes().into_iter().enumerate().filter(|(n, _)| *n != pill || look == Look::Base) {
            assert!(t.bar.screen.lay(other).y >= t.bar.screen.deep(), "{look:?} {edge:?}: {n} is seen");
        }
        let foot = t.bar.screen.turn(Shape { x: t.bar.screen.long() / 2.0, y: t.bar.screen.deep() - 1.0, w: 1.0, h: 1.0, r: 0.0 });
        assert!(t.bar.beneath(foot.x, foot.y).is_none() && t.bar.beneath(on(at).0, on(at).1) == Some(Hit::Home(Spot::Note(1))));
        goes(&mut t)?;
        let glass = if look == Look::Base { t.bar.past(at) } else { t.bar.pill.to() };
        assert!(t.bar.screen.lay(glass).y >= t.bar.screen.deep() && t.bar.run(glass) == (from, long), "{look:?} {edge:?}: straight back");
        t.bar.tidy();
        later(&mut t)?;
        assert!(!t.bar.away.up && t.bar.away.picture.is_none() && !t.bar.unrowed());
    }
    Ok(())
}

/// The compositor's own picture: it is there as big as it is said to be, and nothing else is.
#[test]
fn the_card_is_seen_whole_and_nothing_else() -> Result<()> {
    for look in [Look::Islands, Look::Base] {
        let mut t = taken(look, Edge::Bottom, 1.0)?;
        let before = t.seen(&format!("full-{look:?}-none"))?;
        comes(&mut t, 1, false)?;
        later(&mut t)?;
        let (at, now) = (t.bar.notice_at().unwrap(), t.seen(&format!("full-{look:?}-card"))?);
        let other = |x: f32, y: f32| before.at(x as i32, y as i32) != now.at(x as i32, y as i32);
        for (x, y) in [(6.0, at.h / 2.0), (at.w - 6.0, at.h / 2.0), (at.w / 2.0, 3.0), (at.w / 2.0, at.h - 3.0)] {
            assert!(other(at.x + x, at.y + y), "{look:?}: the card isn't there at {x}, {y}");
        }
        assert!((0..SIZE.0).all(|x| !other(x as f32, SIZE.1 as f32 - 8.0)), "{look:?}: something is where the bar was");
    }
    Ok(())
}

/// The pointer on it brings the bar beside it, and it doesn't move a px; as the pointer leaves both go, and it is said
/// that this one was read. Not of a call, which stays.
#[test]
fn the_pointer_on_it_brings_the_bar_and_it_stays_where_it_is() -> Result<()> {
    for (look, edge, scale) in CASES {
        for call in [false, true] {
            let mut t = taken(look, edge, scale)?;
            comes(&mut t, 1, call)?;
            later(&mut t)?;
            let at = t.bar.notice_at().unwrap();
            t.bar.point(Some(on(at)))?;
            later(&mut t)?;
            assert!(!t.bar.out() && t.bar.on_notice() && t.bar.notice_at() == Some(at), "{look:?} {edge:?}");
            let bar = if look == Look::Base { t.bar.ground() } else { t.bar.shapes()[Part::Apps as usize] };
            assert!(whole(t.bar.shapes()[Part::Apps as usize]) && apart(bar, at), "{look:?} {edge:?}");
            // On the bar, it is still being read.
            t.bar.point(Some(t.bar.tile(1)))?;
            later(&mut t)?;
            assert!(!t.bar.out() && t.bar.on_notice() && t.bar.read().is_none());
            t.bar.point(None)?;
            later(&mut t)?;
            assert!(t.bar.out() && !t.bar.on_notice() && t.bar.notice_at() == Some(at));
            assert_eq!(t.bar.read(), (!call).then_some(1));
            assert_eq!(t.bar.read(), None);
        }
    }
    Ok(())
}

/// Put away with the bar there, it closes into the pill, in its place in the row.
#[test]
fn put_away_with_the_bar_there_it_closes_into_the_pill() -> Result<()> {
    for (look, edge, scale) in CASES {
        let mut t = taken(look, edge, scale)?;
        comes(&mut t, 1, false)?;
        later(&mut t)?;
        t.bar.point(Some(on(t.bar.notice_at().unwrap())))?;
        later(&mut t)?;
        goes(&mut t)?;
        let pill = t.bar.shapes()[Part::Pill as usize];
        assert!(!t.bar.unrowed() && whole(pill) && t.bar.pill.to() == pill, "{look:?} {edge:?}");
    }
    Ok(())
}

/// An app that takes the monitor from under a card leaves it there, in the middle; and one that lets go of it brings the
/// bar back under it.
#[test]
fn a_card_outlives_the_bar_it_came_on() -> Result<()> {
    let mut t = Seen::with(Settings { look: Look::Islands, ..Settings::default() }, 1.0)?;
    t.bar.pretend_taken(false);
    comes(&mut t, 1, false)?;
    later(&mut t)?;
    assert!(!t.bar.out() && !t.bar.unrowed());
    t.bar.pretend_taken(true);
    later(&mut t)?;
    let at = t.bar.notice_at().unwrap();
    assert!(t.bar.out() && whole(at) && at.x + at.w / 2.0 == SIZE.0 as f32 / 2.0 && t.bar.read().is_none());
    t.bar.pretend_taken(false);
    later(&mut t)?;
    assert!(!t.bar.out() && t.bar.notice_at() == Some(at));
    Ok(())
}

/// Nobody has put the pointer on a card that came to where it was.
#[test]
fn a_pointer_at_rest_calls_nothing() -> Result<()> {
    let mut t = taken(Look::Islands, Edge::Bottom, 1.0)?;
    comes(&mut t, 1, false)?;
    let (x, y) = on(t.bar.notice_at().unwrap());
    t.bar.away.still = Some((x, y));
    t.bar.point(Some((x, y)))?;
    later(&mut t)?;
    assert!(t.bar.out() && !t.bar.on_notice());
    t.bar.point(Some((x + 1.0, y)))?;
    later(&mut t)?;
    assert!(!t.bar.out() && t.bar.on_notice());
    Ok(())
}

/// A game is held up by the bar's window and not by a picture: that is all there is of the card until the pointer is on it.
#[test]
fn a_card_by_itself_is_a_picture_until_the_pointer_is_on_it() -> Result<()> {
    for look in [Look::Islands, Look::Base, Look::Windows10, Look::Macos] {
        let mut t = taken(look, Edge::Bottom, 1.0)?;
        comes(&mut t, 1, false)?;
        later(&mut t)?;
        assert!(!t.bar.away.up && t.bar.away.picture.is_some() && !t.bar.away.stale, "{look:?}");
        t.bar.point(Some(on(t.bar.notice_at().unwrap())))?;
        later(&mut t)?;
        assert!(t.bar.away.up && t.bar.away.picture.is_none(), "{look:?}");
    }
    let mut t = taken(Look::Islands, Edge::Bottom, 1.0)?;
    comes(&mut t, 1, false)?;
    later(&mut t)?;
    goes(&mut t)?;
    later(&mut t)?;
    assert!(!t.bar.away.up && t.bar.away.picture.is_none());
    Ok(())
}

#[test]
fn turned_off_none_comes_over_a_full_screen_app() -> Result<()> {
    let mut t = taken(Look::Islands, Edge::Bottom, 1.0)?;
    t.bar.set(&Settings { notices_full_screen: false, ..t.bar.chosen().clone() })?;
    comes(&mut t, 1, false)?;
    assert!(!t.bar.noticed() && t.bar.told(true));
    Ok(())
}

/// For somebody to look at (`LUMBAK_SHOTS`): how it comes, how the bar comes with it, and how both go.
#[test]
fn how_it_all_moves() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    for (look, edge, scale) in [CASES[0], CASES[1], CASES[2], CASES[4]] {
        let mut t = taken(look, edge, scale)?;
        let keep = |t: &Seen, name: &str| -> Result<()> {
            for (n, shot) in lumbak_compose::shots(&t.painter, &[&t.bar.screen], &[30, 90, 160, 260, 800])?.iter().enumerate() {
                shot.keep(&format!("full-{look:?}-{edge:?}-{name}-{n}").to_lowercase())?;
            }
            Ok(())
        };
        comes(&mut t, 1, false)?;
        later(&mut t)?;
        keep(&t, "1-comes")?;
        t.bar.point(Some(on(t.bar.notice_at().unwrap())))?;
        later(&mut t)?;
        keep(&t, "2-bar")?;
        t.bar.point(None)?;
        later(&mut t)?;
        goes(&mut t)?;
        keep(&t, "3-goes")?;
        t.bar.tidy();
        comes(&mut t, 2, false)?;
        later(&mut t)?;
        t.bar.point(Some(on(t.bar.notice_at().unwrap())))?;
        later(&mut t)?;
        std::thread::sleep(std::time::Duration::from_millis(600));
        goes(&mut t)?;
        keep(&t, "4-into-the-pill")?;
    }
    Ok(())
}

/// A window that fills the monitor beside isn't over the bar of this one, whatever its look and its edge.
#[test]
fn the_place_of_a_bar_is_all_on_its_monitor() -> Result<()> {
    use lumbak_core::settings::Look;
    for look in [Look::Islands, Look::Base, Look::Windows11, Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista, Look::Macos] {
        // (What isn't in the row has a place all the same, under the edge: here it is the last, and then the first.)
        for (position, back) in [Edge::Bottom, Edge::Top, Edge::Left, Edge::Right].into_iter().flat_map(|edge| [(edge, false), (edge, true)]) {
            let mut order = Settings::default().order;
            order.sort_by_key(|part| Widget::ALL.iter().any(|w| w.0.part() == *part) != back);
            let t = Seen::with(Settings { look, position, order, ..Settings::default() }, 1.0)?;
            let (at, all) = (t.bar.stead(), t.bar.screen.rect);
            assert!(at.left >= all.left && at.top >= all.top && at.right <= all.right && at.bottom <= all.bottom, "{look:?} {position:?}: {at:?}");
            assert!(at.right > at.left && at.bottom > at.top, "{look:?} {position:?}: {at:?}");
        }
    }
    Ok(())
}
