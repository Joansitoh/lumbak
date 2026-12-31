use crate::bar::seen::{SIZE, Seen, looked_at};
use super::*;
use lumbak_core::pill::Greeting;
use lumbak_core::settings::{Look, Settings};
use std::time::{Duration, Instant};

/// What there is to show on a day with nothing else, with that month of the year.
fn day(month: u8) -> Home<'static> {
    Home { among: None, greeting: "Hello", date: "Today", time: "12:34", today: Date { year: 2026, month: 12, day: 26 }, shown: (2026, month), month: "December 2026", days: ["M", "T", "W", "T", "F", "S", "S"], track: None, cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None }
}

/// The panel of a bar on a monitor that isn't there, with that track or none. The first time it opens.
fn shows(bar: &mut Bar, painter: &Painter, track: Option<&Track>, cover: Option<&Arc<Icon>>, played: Option<Played>) -> Result<()> {
    let home = Home { among: None, greeting: "Hello", date: "Today", time: "12:00", today: Date { year: 2026, month: 12, day: 26 }, shown: (2026, 12), month: "December 2026", days: ["M"; 7], track, cover, own: None, played, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None };
    bar.head(painter, &home, &mut Icons::new())?;
    if bar.open.is_none() { bar.open(Some(Panel::Home)) } else { Ok(()) }
}

fn track(title: &str, playing: bool) -> Track {
    Track { title: title.into(), artist: "Nobody".into(), app: "made up".into(), playing }
}

fn at(secs: u64, rate: f64, seeks: bool) -> Option<Played> {
    Played::new(Duration::from_secs(secs), Instant::now(), Duration::from_secs(200), rate, seeks)
}

fn with(test: impl FnOnce(&mut Bar, &Painter) -> Result<()>) -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let mut bar = Bar::new(&engine, &painter, &Sound::new(&painter)?, Screen::unseen(&engine, 1920, 1080, 1.0)?, 10.0, &Settings::default())?;
    test(&mut bar, &painter)
}

/// Those that came with the last change.
fn new(bar: &Bar) -> usize {
    bar.home.parts.iter().filter(|p| p.new).count()
}

/// All that is on the card is inside it, and it is as high with a length as with none.
#[test]
fn the_card_holds_all_it_says() -> Result<()> {
    with(|bar, painter| {
        let (one, picture) = (track("One", true), Arc::new(Icon { w: 1, h: 1, bgra: vec![255; 4] }));
        let mut high = Vec::new();
        for (cover, played) in [(None, None), (Some(&picture), at(50, 1.0, true)), (Some(&picture), None)] {
            shows(bar, painter, Some(&one), cover, played)?;
            high.push(bar.home_size().1);
            let top = bar.home.parts.iter().find(|p| p.key == Key::Card).map_or(0.0, |p| p.y);
            for p in bar.home.parts.iter().filter(|p| matches!(p.key, Key::Cover(_) | Key::Song(..) | Key::Mark(_) | Key::Length(_) | Key::Along | Key::Keys(_) | Key::Sign(..))) {
                let (w, h) = p.piece.surface.size();
                assert!(p.x > EDGE && p.x + w as f32 <= WIDE - EDGE && p.y > top && p.y + h as f32 <= top + PLAYING, "{} {} {w} {h}", p.x, p.y - top);
            }
            let has = |spot| bar.spots.iter().any(|s| s.1 == spot);
            assert!([Spot::Previous, Spot::Play, Spot::Next].into_iter().all(has));
            assert_eq!(has(Spot::Seek), played.is_some());
        }
        assert!(high.iter().all(|h| *h == high[0]), "{high:?}");
        Ok(())
    })
}

/// A seek paints nothing; pausing, the button's sign; another song its words, and its cover if it has one of its own.
#[test]
fn only_what_is_another_is_painted() -> Result<()> {
    with(|bar, painter| {
        let (one, two, picture) = (track("One", true), track("Two", true), Arc::new(Icon { w: 1, h: 1, bgra: vec![255; 4] }));
        shows(bar, painter, Some(&one), None, at(50, 1.0, true))?;
        shows(bar, painter, Some(&one), None, at(120, 1.0, true))?;
        assert_eq!(new(bar), 0);
        shows(bar, painter, Some(&track("One", false)), None, at(121, 0.0, true))?;
        assert_eq!(new(bar), 1);
        shows(bar, painter, Some(&two), None, at(0, 1.0, true))?;
        assert_eq!(new(bar), 2);
        shows(bar, painter, Some(&two), Some(&picture), at(0, 1.0, true))?;
        assert_eq!(new(bar), 1);
        Ok(())
    })
}

/// Its app's own button is after the player's, which stay where they are, and inside the card; drawn otherwise, it alone is
/// painted; without one, or by a length that needs its room, there is none. What it is called is over it.
#[test]
fn the_like_goes_after_the_players_buttons() -> Result<()> {
    use crate::trial::calls::like;
    let own = |liked| Button { id: 1, tip: "Add to the made-up ones".into(), picture: Some(like(liked)), on: true, answers: true, dismisses: false, like: Some(liked) };
    for (look, position) in [(Look::Islands, Edge::Bottom), (Look::Islands, Edge::Top), (Look::Islands, Edge::Left), (Look::Base, Edge::Bottom)] {
        let mut t = Seen::with(Settings { look, position, ..Settings::default() }, 1.0)?;
        let (one, no, yes) = (track("A made-up song", true), own(false), own(true));
        let tell = |t: &mut Seen, own: Option<&Button>, played| -> Result<usize> {
            t.bar.head(&t.painter, &Home { track: Some(&one), own, played, ..day(12) }, &mut Icons::new())?;
            if t.bar.open.is_none() {
                t.bar.open(Some(Panel::Home))?;
            }
            Ok(new(&t.bar))
        };
        let at_of = |t: &Seen, spot| t.bar.spots.iter().find(|s| s.1 == spot).map(|s| s.0);
        tell(&mut t, None, at(50, 0.0, true))?;
        let play = at_of(&t, Spot::Play);
        assert!(at_of(&t, Spot::Own).is_none());
        assert_eq!(tell(&mut t, Some(&no), at(50, 0.0, true))?, 1);
        let (next, card, like) = (at_of(&t, Spot::Next).unwrap(), at_of(&t, Spot::Player).unwrap(), at_of(&t, Spot::Own).unwrap());
        assert!(at_of(&t, Spot::Play) == play && like.x >= next.x + next.w && like.y == next.y && like.x + like.w <= card.x + card.w, "{like:?} {next:?} {card:?}");
        assert_eq!([tell(&mut t, Some(&no), at(51, 0.0, true))?, tell(&mut t, Some(&yes), at(51, 0.0, true))?], [0, 1]);

        let on = Hit::Home(Spot::Own);
        let place = t.bar.own_place().unwrap();
        assert!(t.bar.hit(place.x + 5.0, place.y + 5.0) == Some(on) && t.bar.tells(on));
        t.bar.peek(&t.engine, &t.painter, Some((on, &yes.tip)), &[])?;
        let tip = t.bar.peek.as_ref().unwrap().at;
        assert!(tip.x >= 0.0 && tip.y >= 0.0 && tip.x + tip.w <= SIZE.0 as f32 && tip.y + tip.h <= SIZE.1 as f32, "{tip:?}");
        assert!(tip.y + tip.h <= place.y || tip.y >= place.y + place.h || tip.x >= place.x + place.w, "it doesn't cover it: {tip:?} {place:?}");
        looked_at(&t, &format!("like-{look:?}-{position:?}"))?;
        let long = Played::new(Duration::from_secs(4000), Instant::now(), Duration::from_secs(7200), 0.0, true);
        tell(&mut t, Some(&yes), long)?;
        assert!(at_of(&t, Spot::Own).is_none() && at_of(&t, Spot::Play) == play);
    }
    Ok(())
}

/// A day with something on it says what as the pointer rests on it, beside that day; one with nothing says nothing.
#[test]
fn a_day_says_what_it_has() -> Result<()> {
    crate::feeds::plan::begin(None);
    let (busy, empty) = (Date { year: 2026, month: 12, day: 17 }, Date { year: 2026, month: 12, day: 18 });
    crate::feeds::plan::with(|plan| (0..8).for_each(|n| {
        plan.does(Does::Day(busy));
        plan.field.paste(&if n == 3 { "Dentist 9:30".into() } else { format!("Thing {n}, which is so long that not all of it can be said here") });
        plan.does(Does::Add);
    }));
    let words = crate::feeds::plan::says(busy).unwrap();
    assert_eq!((words.lines().count(), words.lines().filter(|line| line.contains("9:30") || line.ends_with('…') && line.chars().count() <= 40).count()), (6, 5), "{words}");
    for (look, position) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
        let mut t = Seen::with(Settings { look, position, ..Settings::default() }, 1.0)?;
        shows(&mut t.bar, &t.painter, None, None, None)?;
        let [on, off] = [busy, empty].map(|day| Hit::Home(Spot::Plan(Does::Day(day))));
        let place = t.bar.home_spot(Spot::Plan(Does::Day(busy))).unwrap();
        assert!(t.bar.hit(place.x + 5.0, place.y + 5.0) == Some(on) && t.bar.tells(on) && !t.bar.tells(off));
        t.bar.peek(&t.engine, &t.painter, Some((on, &words)), &[])?;
        let tip = t.bar.peek.as_ref().unwrap().at;
        assert!(tip.x >= 0.0 && tip.y >= 0.0 && tip.x + tip.w <= SIZE.0 as f32 && tip.y + tip.h <= SIZE.1 as f32, "{tip:?}");
        assert!(tip.y + tip.h <= place.y || tip.y >= place.y + place.h || tip.x >= place.x + place.w || tip.x + tip.w <= place.x, "it doesn't cover it: {tip:?} {place:?}");
        looked_at(&t, &format!("day-{look:?}-{position:?}"))?;
    }
    Ok(())
}

/// The seconds are counted only while the panel is open and it plays.
#[test]
fn nothing_counts_when_nothing_moves() -> Result<()> {
    with(|bar, painter| {
        let one = track("One", true);
        let mut counts = |played| shows(bar, painter, Some(&one), None, played).map(|_| bar.home.timer != 0);
        assert_eq!([counts(at(50, 1.0, true))?, counts(at(50, 0.0, true))?, counts(None)?, counts(at(200, 1.0, true))?], [true, false, false, false]);
        assert!(counts(at(50, 1.0, true))?);
        let timer = bar.home.timer;
        assert!(bar.ticks(timer) && !bar.ticks(0));
        bar.tick(painter)?;
        assert!(bar.home.timer != 0);
        bar.open(None)?;
        assert_eq!(bar.home.timer, 0);
        Ok(())
    })
}

/// In the hand it counts nothing and hears of no player; let go, it says where. Only where the player lets it.
#[test]
fn the_line_is_dragged_and_let_go() -> Result<()> {
    with(|bar, painter| {
        let one = track("One", true);
        for _ in 0..2 {
            shows(bar, painter, Some(&one), None, at(50, 1.0, true))?;
        }
        bar.song_hold(0.2)?;
        bar.song_hold(0.75)?;
        shows(bar, painter, Some(&one), None, at(51, 1.0, true))?;
        assert!(bar.holds(Spot::Seek) && bar.home.timer == 0);
        assert_eq!(bar.sought().map(|p| p.at.as_secs_f32().round()), Some(150.0));
        assert!(bar.drop_slider()? && !bar.drop_slider()? && bar.sought().is_none() && bar.home.timer != 0);
        shows(bar, painter, Some(&one), None, at(50, 1.0, false))?;
        bar.song_hold(0.5)?;
        assert!(!bar.holds(Spot::Seek));
        Ok(())
    })
}

/// On the clock, the month is out of the main pill's panel, which is that much lower, and has one of its own that comes
/// out of the clock, whole on the screen at any edge of it, and goes back leaving all as it was.
#[test]
fn the_month_goes_to_the_clock() -> Result<()> {
    // (Something on three of its days, one of them today.)
    crate::feeds::plan::begin(None);
    crate::feeds::plan::with(|plan| {
        for ahead in [-3, 0, 2, 2] {
            plan.does(Does::Day(month::date(month::days(day(12).today) + ahead)));
            plan.field.paste("Gym");
            plan.does(Does::Add);
        }
    });
    for (look, position) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
        let told = |calendar_on_clock| -> Result<Seen> {
            let mut t = Seen::with(Settings { look, position, calendar_on_clock, ..Settings::default() }, 1.0)?;
            t.bar.say(&Face::Idle(Greeting::Morning), &mut Icons::new(), None)?;
            t.bar.head(&t.painter, &day(12), &mut Icons::new())?;
            Ok(t)
        };
        let has = |t: &Seen, spot| t.bar.spots.iter().any(|s| s.1 == spot);
        // (One at a time: a thread has one compositor.)
        let whole = {
            let t = told(false)?;
            assert!(has(&t, Spot::Earlier) && t.bar.flyout_of(Hit::Clock).is_none());
            t.bar.home_size().1
        };
        let mut t = told(true)?;
        assert!(!has(&t, Spot::Earlier) && has(&t, Spot::Timer(5, false)) && t.bar.flyout_of(Hit::Clock) == Some(Panel::Month), "{look:?} {position:?}");
        assert_eq!(whole - t.bar.home_size().1, t.bar.month_high());

        let (shut, middle) = (t.bar.shapes(), |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0));
        t.bar.aside(&t.painter, Panel::Month, &day(12), &mut t.icons)?;
        t.bar.open(Some(Panel::Month))?;
        let at = t.bar.panel_at(Panel::Month);
        assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= SIZE.0 as f32 && at.y + at.h <= SIZE.1 as f32 && (at.w, at.h) == t.bar.dates_size(), "{look:?} {position:?} {at:?}");
        assert!(t.bar.glass_of(Panel::Month).to() == at);
        // The arrows answer and so does each day, the rest of it is only the panel, and the clock's place on the row puts it away.
        let later = t.bar.spots.iter().find(|s| s.1 == Spot::Later).map(|s| middle(s.0)).unwrap();
        assert!(t.bar.beneath(at.x + later.0, at.y + later.1) == Some(Hit::Home(Spot::Later)));
        let today = Spot::Plan(Does::Day(day(12).today));
        let on = t.bar.spots.iter().find(|s| s.1 == today).map(|s| middle(s.0)).unwrap();
        assert!(t.bar.beneath(at.x + on.0, at.y + on.1) == Some(Hit::Home(today)));
        let nothing = (at.x + 4.0, at.y + at.h / 2.0);
        assert!(t.bar.beneath(nothing.0, nothing.1) == Some(Hit::Clock) && !t.bar.on_row(nothing), "{look:?} {position:?}");
        t.bar.point(Some((at.x + later.0, at.y + later.1)))?;
        assert!(t.bar.dates.hot == Some(Spot::Later) && t.bar.home.hot.is_none());
        if position == Edge::Bottom {
            t.seen(&format!("month-{look:?}"))?;
            let name = t.bar.spots.iter().find(|s| s.1 == Spot::Today).map(|s| middle(s.0)).unwrap();
            t.bar.point(Some((at.x + name.0, at.y + name.1)))?;
            assert!(t.bar.dates.hot == Some(Spot::Today));
            t.seen(&format!("month-{look:?}-name"))?;
        }
        t.bar.open(None)?;
        assert!(t.bar.shapes() == shut, "{look:?} {position:?}");
    }
    Ok(())
}

/// The wheel is the PC's volume over the pill, shut or open, and nowhere in the panel it opens.
#[test]
fn the_open_panel_leaves_the_volume_alone() -> Result<()> {
    for (look, position) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
        let of = format!("{look:?} {position:?}");
        let mut t = Seen::with(Settings { look, position, ..Settings::default() }, 1.0)?;
        t.bar.say(&Face::Idle(Greeting::Morning), &mut Icons::new(), None)?;
        t.bar.head(&t.painter, &day(12), &mut Icons::new())?;
        let middle = |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0);
        let (pill, status) = (middle(t.bar.shapes()[1]), middle(t.bar.shapes()[3]));
        assert!(t.bar.is_loud_at(pill) && t.bar.is_loud_at(status), "{of}");
        t.bar.open(Some(Panel::Home))?;
        let at = t.bar.panel_at(Panel::Home);
        let across = (0..20).flat_map(|n| (0..40).map(move |m| (at.x + at.w * (n as f32 + 0.5) / 20.0, at.y + at.h * (m as f32 + 0.5) / 40.0)));
        assert!(across.clone().any(|p| t.bar.hit(p.0, p.1) == Some(Hit::Pill)), "{of}");
        assert!(!across.clone().any(|p| t.bar.is_loud_at(p) || t.bar.on_pill(p)), "{of}");
        // (On a bar the panel is over it, and the pill is still there; an island is its panel.)
        assert_eq!([t.bar.is_loud_at(pill), t.bar.on_pill(pill)], [look == Look::Base; 2], "{of}");
        t.bar.open(None)?;
        assert!(t.bar.is_loud_at(pill), "{of}");
    }
    Ok(())
}

/// The light is as round as the settings have all that is ours, whatever it is on.
#[test]
fn what_lights_up_has_the_corners_of_the_settings() -> Result<()> {
    for corners in [0, 5, 20] {
        let mut t = Seen::with(Settings { corners, ..Settings::default() }, 1.0)?;
        t.bar.say(&Face::Idle(Greeting::Morning), &mut Icons::new(), None)?;
        t.bar.head(&t.painter, &day(12), &mut Icons::new())?;
        t.bar.open(Some(Panel::Home))?;
        let later = t.bar.spots.iter().find(|s| s.1 == Spot::Later).unwrap().0;
        assert_eq!(later.r, later.h / 2.0 * f32::from(corners) / 20.0);
        assert!(t.bar.spots.iter().all(|(at, _)| at.r <= at.h / 2.0 * f32::from(corners) / 20.0), "{corners}");
    }
    Ok(())
}

/// Another month is another piece, under the same arrows; the same one paints nothing.
#[test]
fn turning_the_clocks_month_paints_the_month_alone() -> Result<()> {
    let mut t = Seen::with(Settings { calendar_on_clock: true, ..Settings::default() }, 1.0)?;
    t.bar.aside(&t.painter, Panel::Month, &day(12), &mut t.icons)?;
    t.bar.open(Some(Panel::Month))?;
    let mut turn = |month| -> Result<usize> {
        t.bar.aside(&t.painter, Panel::Month, &day(month), &mut t.icons)?;
        assert_eq!(t.bar.dates.parts.len(), 5);
        Ok(t.bar.dates.parts.iter().filter(|p| p.new).count())
    };
    assert_eq!([turn(11)?, turn(11)?, turn(12)?], [1, 0, 1]);
    assert_eq!([(2026, 11), (2026, 12), (2027, 1)].map(|shown| turned(&t.bar.dates.parts, shown, 40.0)), [-40.0, 0.0, 40.0]);
    Ok(())
}

/// The clock's month folds to its line and back, with what folds it in the same place of the screen at any edge, and nothing
/// that can be clicked where the clock was. The mail is there for who has it in the quick settings.
#[test]
fn the_clocks_month_folds() -> Result<()> {
    let (extra, when) = (Extra::default(), SystemTime::now());
    for (look, position) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
        let mut quick_small = Settings::default().quick_small;
        quick_small.push(Tile::Mail);
        let mut t = Seen::with(Settings { look, position, calendar_on_clock: true, notifications: lumbak_core::settings::News::Clock, quick_small, ..Settings::default() }, 1.0)?;
        t.bar.say(&Face::Idle(Greeting::Morning), &mut Icons::new(), None)?;
        let notes: [Noted; 2] = [(2, "a", "Ana", "See you at six", &extra, "a", when), (1, "b", "Build", "Done", &extra, "b", when)];
        let home = Home { notes: &notes, quiet: Some(false), date: "Wednesday, September 30", ..day(12) };
        let tell = |t: &mut Seen| t.bar.aside(&t.painter, Panel::Month, &home, &mut t.icons);
        tell(&mut t)?;
        t.bar.open(Some(Panel::Month))?;
        let has = |t: &Seen, spot| t.bar.home_spot(spot);
        let (fold, open) = (has(&t, Spot::Fold).unwrap(), t.bar.dates_size().1);
        assert!(has(&t, Spot::Later).is_some() && has(&t, Spot::Tile(Tile::Mail)).is_some());
        t.seen(&format!("fold-{look:?}-{position:?}-open"))?;
        assert!(t.bar.fold_month());
        tell(&mut t)?;
        assert_eq!((has(&t, Spot::Fold), has(&t, Spot::Later)), (Some(fold), None), "{look:?} {position:?}");
        assert_eq!(open - t.bar.dates_size().1, t.bar.month_high() - t.bar.px(MONTH));
        let (x, y) = (fold.x + fold.w / 2.0, fold.y + fold.h / 2.0);
        assert!(t.bar.beneath(x, y) == Some(Hit::Home(Spot::Fold)), "{look:?} {position:?}");
        t.seen(&format!("fold-{look:?}-{position:?}-shut"))?;
        assert!(!t.bar.fold_month());
        tell(&mut t)?;
        assert_eq!((has(&t, Spot::Fold), t.bar.dates_size().1), (Some(fold), open), "{look:?} {position:?}");
    }
    Ok(())
}

/// With 500 px of what always shows and a month of 280, how many of so many notifications, and the month.
fn on(room: f32, notes: usize) -> (usize, bool) {
    fits(room, 500.0, &[48.0; 3][..notes], 34.0, 280.0)
}

#[test]
fn with_room_everything_shows() {
    assert_eq!(on(958.0, 3), (3, true));
}

#[test]
fn the_older_notifications_give_way_first() {
    assert_eq!((on(957.0, 3), on(862.0, 3)), ((2, true), (1, true)));
}

#[test]
fn one_notification_goes_before_the_month() {
    assert_eq!((on(861.0, 3), on(861.0, 0)), ((3, false), (0, true)));
}

#[test]
fn one_with_buttons_takes_the_place_of_another() {
    assert_eq!(fits(958.0, 500.0, &[128.0, 48.0, 48.0], 34.0, 280.0), (1, true));
}

#[test]
fn on_the_lowest_screen_neither() {
    assert_eq!((on(500.0, 3), on(500.0, 0)), ((0, false), (0, false)));
}
