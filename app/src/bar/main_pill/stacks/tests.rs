use crate::bar::seen::{Seen, looked_at};
use super::*;
use lumbak_core::edge::Edge;
use lumbak_core::month::Date;
use lumbak_core::settings::{Look, News, Settings};
use lumbak_core::toast::{Extra, Go, Reply};

const PLACES: [(News, Panel); 3] = [(News::Pill, Panel::Home), (News::Own, Panel::Widget(Widget::Notes)), (News::Clock, Panel::Month)];
const SCREEN: (i32, i32) = (1920, 1080);

/// What there is, told to a bar that isn't there: an id and the number of the app that sent it. Every third can be answered.
struct Told<'a> {
    notes: &'a [(u32, usize)],
    quiet: bool,
    off: Option<(usize, usize)>,
}

fn tell(t: &mut Seen, panel: Panel, Told { notes, quiet, off }: Told) -> Result<()> {
    let extra = |id: u32| Extra { reply: id.is_multiple_of(3).then(|| Reply { input: "box".into(), hint: "Type a reply".into(), go: Go::App("answer".into()) }), ..Extra::default() };
    let held: Vec<(u32, String, String, Extra)> = notes.iter().map(|(id, app)| (*id, Seen::app(*app), format!("Made-up app {app}"), extra(*id))).collect();
    let title = |id: u32| ["Somebody", "Nobody in particular"][id as usize % 2];
    let all: Vec<home::Noted> = held.iter().map(|(id, app, who, extra)| (*id, &app[..], title(*id), if id.is_multiple_of(3) { "This is a made-up message that has a lot more to say than what there is room for on one line, and goes on for a while" } else { "This is a made-up message" }, extra, &who[..], std::time::SystemTime::now())).collect();
    let from: Vec<&str> = all.iter().map(|n| n.1).collect();
    t.bar.heard(&t.painter, &mut t.icons, &from, 0)?;
    let whose = off.map(|(app, place)| (format!("Made-up app {app}"), Seen::app(app), place));
    let off = whose.as_ref().map(|(who, app, place)| home::Off { who, app, place: *place });
    let home = Home { among: None, greeting: "Hello", date: "Today", time: "12:34", today: Date { year: 2026, month: 12, day: 27 }, shown: (2026, 12), month: "December 2026", days: ["M", "T", "W", "T", "F", "S", "S"], track: None, cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &all, quiet: Some(quiet), off, volume: None };
    if panel == Panel::Home { t.bar.head(&t.painter, &home, &mut t.icons) } else { t.bar.aside(&t.painter, panel, &home, &mut t.icons) }
}

fn has(notes: &[(u32, usize)]) -> Told<'_> {
    Told { notes, quiet: false, off: None }
}

fn open(look: Look, position: Edge, (notifications, panel): (News, Panel), scale: f32, notes: &[(u32, usize)]) -> Result<Seen> {
    open_as(Settings { look, position, notifications, calendar_on_clock: true, ..Settings::default() }, panel, scale, notes)
}

fn open_as(chosen: Settings, panel: Panel, scale: f32, notes: &[(u32, usize)]) -> Result<Seen> {
    let mut t = Seen::on(chosen, scale, SCREEN)?;
    t.bar.say(&Face::Idle(lumbak_core::pill::Greeting::Morning), &mut t.icons, None)?;
    t.painter.recolour(accent::follow(lumbak_core::accent::Accent::Own, true))?;
    tell(&mut t, panel, has(notes))?;
    t.bar.open(Some(panel))?;
    tell(&mut t, panel, has(notes))?;
    Ok(t)
}

fn everywhere() -> impl Iterator<Item = (Look, Edge, (News, Panel))> {
    [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.into_iter().flat_map(move |edge| PLACES.map(|place| (look, edge, place))))
}

fn cards(t: &Seen) -> Vec<u32> {
    let mut cards: Vec<(Shape, u32)> = t.bar.spots.iter().filter_map(|(at, spot)| if let Spot::Note(id) = spot { Some((*at, *id)) } else { None }).collect();
    cards.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
    assert!(cards.windows(2).all(|two| two[0].0.y + two[0].0.h <= two[1].0.y), "one over another");
    cards.into_iter().map(|card| card.1).collect()
}

fn there(t: &Seen, spot: Spot) -> bool {
    t.bar.spots.iter().any(|s| s.1 == spot)
}

fn whole(t: &Seen, panel: Panel) -> bool {
    let at = t.bar.panel_at(panel);
    at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= SCREEN.0 as f32 && at.y + at.h <= SCREEN.1 as f32
}

/// The owner's rule: what unfolds a stack is on the screen where what folds it is, and with the panel still whole on it.
#[test]
fn its_key_stays_under_the_pointer_at_every_edge() -> Result<()> {
    let notes = [(12, 0), (11, 1), (10, 0), (8, 0), (7, 2), (5, 0)];
    for (look, edge, place) in everywhere() {
        for scale in [1.0, 1.25, 1.5] {
            let of = format!("{look:?} {edge:?} {:?} {scale}", place.0);
            let mut t = open(look, edge, place, scale, &notes)?;
            // (On a low screen not all of them fit with the rest of the panel.)
            let first = cards(&t);
            assert!(first == [12, 11, 7] || scale == 1.5 && first.starts_with(&[12]), "{of} {first:?}");
            let (key, panel) = (t.bar.home_spot(Spot::Group(12)), t.bar.panel_at(place.1));
            assert!(key.is_some() && there(&t, Spot::Forget(12)) && !there(&t, Spot::Group(11)), "{of}");
            // (One arrow is all it has.)
            assert!(!there(&t, Spot::Answer(12)) && !there(&t, Spot::Whole(12)), "{of}");
            t.bar.unfold_app(12);
            tell(&mut t, place.1, has(&notes))?;
            assert!(scale == 1.5 || there(&t, Spot::Answer(12)), "{of}: the newest can be answered at once");
            let (seen, wider) = (cards(&t), t.bar.panel_at(place.1));
            assert!(seen.len() > first.len() && seen.starts_with(&[12, 10]) && seen.ends_with(&first[1..]), "{of} {seen:?}");
            assert!(wider.h > panel.h && whole(&t, place.1) && t.bar.glass_of(place.1).to() == wider, "{of} {wider:?}");
            assert_eq!(t.bar.home_spot(Spot::Group(12)), key, "{of}");
            assert!(there(&t, Spot::Dismiss(12)) && there(&t, Spot::Dismiss(10)) && !there(&t, Spot::Forget(12)), "{of}");
            if scale == 1.0 {
                looked_at(&t, &format!("stacks-open-{look:?}-{edge:?}-{:?}", place.0))?;
            }
            // Nothing is painted for what is there.
            tell(&mut t, place.1, has(&notes))?;
            assert!(t.bar.pieces(place.1).parts.iter().all(|part| !part.new), "{of}");
            t.bar.unfold_app(12);
            tell(&mut t, place.1, has(&notes))?;
            assert!(t.bar.home_spot(Spot::Group(12)) == key && t.bar.panel_at(place.1) == panel && cards(&t) == first, "{of}");
            if scale == 1.0 {
                looked_at(&t, &format!("stacks-{look:?}-{edge:?}-{:?}", place.0))?;
            }
            // It isn't kept.
            t.bar.unfold_app(12);
            t.bar.open(None)?;
            tell(&mut t, place.1, has(&notes))?;
            assert_eq!(cards(&t), first, "{of}");
        }
    }
    Ok(())
}

/// The pointer over them moves nothing. One with more to it than a line has an arrow, which shows all of it and puts it away from the same place
/// on the screen, with others open or not and nothing painted again; and as the panel shuts they are lines again.
#[test]
fn a_card_opens_by_its_arrow_alone() -> Result<()> {
    let notes = [(12, 0), (11, 1), (9, 2), (6, 3), (4, 4)];
    for (look, edge, place) in everywhere() {
        for scale in [1.0, 1.5] {
            let of = format!("{look:?} {edge:?} {:?} {scale}", place.0);
            let mut t = open(look, edge, place, scale, &notes)?;
            let (shut, seen) = (t.bar.panel_at(place.1), cards(&t));
            for id in &seen {
                let at = t.bar.home_spot(Spot::Note(*id)).unwrap();
                t.bar.point(Some((at.x + 4.0, at.y + at.h / 2.0)))?;
                tell(&mut t, place.1, has(&notes))?;
                assert!(t.bar.panel_at(place.1) == shut && t.bar.home_spot(Spot::Note(*id)) == Some(at), "{of} {id}: the pointer moved it");
                assert_eq!(there(&t, Spot::Whole(*id)), id.is_multiple_of(3), "{of} {id}");
            }
            let turn = |t: &mut Seen, id: u32| -> Result<()> {
                let key = t.bar.home_spot(Spot::Whole(id)).unwrap();
                let (x, y) = (key.x + key.w / 2.0, key.y + key.h / 2.0);
                t.bar.point(Some((x, y)))?;
                assert!(t.bar.said_of(Spot::Whole(id)).is_some() && t.bar.tells(Hit::Home(Spot::Whole(id))));
                t.bar.turn_note(id);
                tell(t, place.1, has(&notes))?;
                // (On a low screen, the taller panel may have room for a day over its month.)
                assert!(t.bar.pieces(place.1).parts.iter().all(|part| !part.new || matches!(part.key, Key::Whole(..) | Key::Unfold | Key::Unfolds(_) | Key::UnfoldSays(_))), "{of} {id}");
                assert!(whole(t, place.1) && cards(t) == seen, "{of} {id}");
                Ok(())
            };
            for id in seen.iter().copied().filter(|id| id.is_multiple_of(3)) {
                let key = t.bar.home_spot(Spot::Whole(id));
                turn(&mut t, id)?;
                // (On a low screen there may be no room for any.)
                assert!((there(&t, Spot::Answer(id)) && t.bar.card_open() == Some(id)) || scale > 1.0, "{of} {id}");
                assert_eq!(t.bar.home_spot(Spot::Whole(id)), key, "{of} {id}: not under the pointer");
                if scale == 1.0 {
                    looked_at(&t, &format!("whole-{look:?}-{edge:?}-{:?}-{id}", place.0))?;
                }
                if t.bar.card_open() == Some(id) { turn(&mut t, id)? }
                assert!(t.bar.panel_at(place.1) == shut && !there(&t, Spot::Answer(id)) && t.bar.home_spot(Spot::Whole(id)) == key, "{of} {id}");
            }
            // One after another: the last one is always open, and it isn't kept.
            for id in seen.iter().copied().filter(|id| id.is_multiple_of(3)) {
                turn(&mut t, id)?;
                assert!(t.bar.card_open() == Some(id) || scale > 1.0, "{of} {id}");
            }
            t.bar.open(None)?;
            tell(&mut t, place.1, has(&notes))?;
            assert!(!t.bar.spots.iter().any(|s| matches!(s.1, Spot::Answer(_))) && open_ones(&t, place.1) == 0, "{of}");
        }
    }
    Ok(())
}

/// The box of the card just opened is written in with no click; a click on another card opens that one while one is written in, and each keeps what was typed.
#[test]
fn it_is_answered_with_no_click() -> Result<()> {
    let notes = [(12, 0), (9, 1), (6, 2)];
    for (look, edge, place) in everywhere() {
        let of = format!("{look:?} {edge:?} {:?}", place.0);
        let mut t = open(look, edge, place, 1.0, &notes)?;
        let turns = |t: &mut Seen, id: u32| -> Result<()> {
            t.bar.answer_left(&t.painter)?;
            t.bar.turn_note(id);
            tell(t, place.1, has(&notes))
        };
        let types = |t: &mut Seen, text: &str| t.bar.answer_typed(&t.painter, text.encode_utf16());
        assert!(!t.bar.answer_ready(97), "{of}");
        turns(&mut t, 12)?;
        if place.1 == Panel::Home {
            // (What is typed there is looked for: it takes its click.)
            assert!(there(&t, Spot::Answer(12)) && !t.bar.answer_ready(97) && !t.bar.answers(0x0D), "{of}");
            continue;
        }
        assert!(t.bar.answer_ready(97) && !t.bar.answering() && !t.bar.answers(0x1B), "{of}");
        assert!(!t.bar.answer_ready(0x0D) && !t.bar.answer_ready(0x1B), "{of}");
        turns(&mut t, 9)?;
        assert!(t.bar.answer_ready(97), "{of}");
        types(&mut t, "One")?;
        assert_eq!(t.bar.typing_to(), Some((9, true)), "{of}");
        t.bar.answer_left(&t.painter)?;
        assert!(t.bar.note_opens(6) && !t.bar.note_opens(9), "{of}");
        tell(&mut t, place.1, has(&notes))?;
        assert!(there(&t, Spot::Answer(6)) && t.bar.card_open() == Some(6) && t.bar.answer_ready(97), "{of}");
        types(&mut t, "Two")?;
        t.bar.answer(&t.painter, 9)?;
        assert_eq!(t.bar.answer_sent(&t.painter, 9)?.as_deref(), Some("One"), "{of}");
        t.bar.answer_told(&t.painter, &reply::Word::NotTaken(9))?;
        t.bar.answer_left(&t.painter)?;
        t.bar.answer(&t.painter, 6)?;
        assert_eq!(t.bar.answer_sent(&t.painter, 6)?.as_deref(), Some("Two"), "{of}");
    }
    Ok(())
}

/// How many of its cards are all there.
fn open_ones(t: &Seen, panel: Panel) -> usize {
    t.bar.pieces(panel).parts.iter().filter(|p| p.whole.as_ref().is_some_and(|whole| whole.high > t.bar.px(home::NOTE))).count()
}

/// Where each card is and how much of it shows, on the way or not.
fn on_the_way(t: &Seen, panel: Panel) -> Vec<(u32, f32, f32)> {
    let of = |part: &Part| if let Key::Note(id, _) = part.key { Some((id, part.piece.is_up(), part.whole.as_ref().map_or(t.bar.px(home::NOTE), |whole| whole.sash.is_high()))) } else { None };
    t.bar.pieces(panel).parts.iter().filter_map(of).collect()
}

/// Two as high as each other: the panel stays as it is, and what moves in it still begins from where it is and not where it was long ago.
#[test]
fn one_after_another_as_high_does_not_begin_again() -> Result<()> {
    let notes = [(12, 0), (9, 1), (6, 2)];
    let mut t = open(Look::Islands, Edge::Bottom, PLACES[1], 1.0, &notes)?;
    let panel = PLACES[1].1;
    for id in [9, 12, 9, 6] {
        t.bar.turn_note(id);
        let (before, since) = (on_the_way(&t, panel), Instant::now());
        tell(&mut t, panel, has(&notes))?;
        let most = 3.0 + 4000.0 * since.elapsed().as_secs_f32();
        for ((id, up, high), now) in before.into_iter().zip(on_the_way(&t, panel)) {
            assert!((now.1 - up).abs() < most && (now.2 - high).abs() < most, "{id} from {up} {high} to {} {}", now.1, now.2);
        }
        std::thread::sleep(std::time::Duration::from_millis(600));
        assert!(on_the_way(&t, panel).iter().zip(&t.bar.pieces(panel).parts.iter().filter(|p| matches!(p.key, Key::Note(..))).collect::<Vec<_>>()).all(|(now, part)| (now.1 - part.piece.goes_up()).abs() < 1.0));
    }
    Ok(())
}

/// Pictures of it on the way, to be looked at.
#[test]
fn pictures_of_the_list_in_motion() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    let notes = [(30, 0), (27, 1), (24, 2), (21, 1), (20, 4), (18, 0), (15, 0)];
    for edge in [Edge::Bottom, Edge::Top] {
        let mut t = open(Look::Islands, edge, PLACES[1], 1.0, &notes)?;
        let panel = PLACES[1].1;
        t.seen(&format!("motion-{edge:?}-0-folded"))?;
        let strip = |t: &mut Seen, name: &str| -> Result<()> {
            tell(t, panel, has(&notes))?;
            let times = [20, 80, 140, 220, 340, 700];
            let seen = lumbak_compose::shots(&t.painter, &[&t.bar.screen], &times)?;
            seen.iter().zip(times).try_for_each(|(shot, ms)| shot.keep(&format!("motion-{edge:?}-{name}-{ms:03}")).map_err(windows::core::Error::from))
        };
        for (n, id) in [30, 24, 20, 27].into_iter().enumerate() {
            t.bar.turn_note(id);
            strip(&mut t, &format!("{}-opens-{id}", n + 1))?;
        }
        t.bar.turn_note(24);
        strip(&mut t, "5-shuts")?;
        t.bar.unfold_app(30);
        strip(&mut t, "6-unfolds")?;
        t.bar.unfold_app(30);
        strip(&mut t, "7-folds")?;
    }
    Ok(())
}

/// And of the wheel over one with many.
#[test]
fn pictures_of_the_wheel() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    let panel = PLACES[1].1;
    for edge in [Edge::Bottom, Edge::Top] {
        let many: Vec<(u32, usize)> = (0..20).map(|n| (100 - n, 0)).chain([(7, 1)]).collect();
        let mut t = open(Look::Islands, edge, PLACES[1], 1.0, &many)?;
        t.bar.unfold_app(100);
        tell(&mut t, panel, has(&many))?;
        t.seen(&format!("wheel-{edge:?}-0"))?;
        let on = t.bar.home_spot(Spot::Note(cards(&t)[1])).unwrap();
        assert!(t.bar.stacks_roll((on.x + 30.0, on.y + 4.0), -1.0));
        tell(&mut t, panel, has(&many))?;
        let times = [20, 80, 140, 220, 700];
        let seen = lumbak_compose::shots(&t.painter, &[&t.bar.screen], &times)?;
        seen.iter().zip(times).try_for_each(|(shot, ms)| shot.keep(&format!("wheel-{edge:?}-{ms:03}")).map_err(windows::core::Error::from))?;
    }
    Ok(())
}

/// With the pointer on a card its keys are there, and when it came isn't; only on that one.
#[test]
fn a_card_has_its_keys_under_the_pointer() -> Result<()> {
    use lumbak_core::{blocks::{Menu, Style}, quick::Tile, settings::StartMenu};
    // (With a Start menu of blocks in the main pill too, which isn't open: that one is what the pill's panel is, and lights its own.)
    let blocks = Menu::of(Style::Work.laid(), 6);
    for (n, (start_menu, start_blocks)) in [(StartMenu::default(), Menu::default()), (StartMenu::Pill, blocks)].into_iter().enumerate() {
        for (at, (notifications, panel)) in PLACES.into_iter().enumerate().skip(n) {
            let chosen = Settings { start_menu, start_blocks: start_blocks.clone(), notifications, calendar_on_clock: true, ..Settings::default() };
            let mut t = open_as(chosen, panel, 1.0, &[(3, 0), (2, 1)])?;
            for (what, spot, near) in [("card", Spot::Dismiss(3), Some(3)), ("head", Spot::Tile(Tile::Quiet), None)] {
                let key = t.bar.home_spot(spot).unwrap();
                t.bar.point(Some((key.x + key.w / 2.0, key.y + key.h / 2.0)))?;
                assert!(t.bar.pieces(panel).lights() == Some(spot) && t.bar.pieces(panel).near == near, "{at} {n}");
                looked_at(&t, &format!("whole-near-{at}-{n}-{what}"))?;
            }
            t.bar.point(None)?;
            assert_eq!(t.bar.pieces(panel).near, None);
        }
    }
    Ok(())
}

/// However many an app has, the wheel goes through all of them and back, with its key where it was; and it ends at the last.
#[test]
fn the_wheel_goes_through_all_of_a_stack() -> Result<()> {
    let notes: Vec<(u32, usize)> = (0..30).map(|n| (100 - n, 0)).chain([(7, 1)]).collect();
    for (look, edge, place) in everywhere() {
        let of = format!("{look:?} {edge:?} {:?}", place.0);
        let mut t = open(look, edge, place, 1.0, &notes)?;
        t.bar.unfold_app(100);
        tell(&mut t, place.1, has(&notes))?;
        let (mut seen, first) = (cards(&t), cards(&t));
        assert!(first.len() < 31 && first.starts_with(&[100, 99]) && first.ends_with(&[7]), "{of}: {first:?}");
        let roll = |t: &mut Seen, notches: f32| -> Result<()> {
            let on = t.bar.home_spot(Spot::Note(cards(t)[1])).unwrap();
            assert!(t.bar.stacks_roll((on.x + 30.0, on.y + 4.0), notches), "{of}");
            tell(t, place.1, has(&notes))?;
            assert!(whole(t, place.1), "{of}");
            Ok(())
        };
        for _ in 0..40 {
            roll(&mut t, -1.0)?;
            seen.extend(cards(&t));
        }
        let last = cards(&t);
        assert!(last.ends_with(&[72, 71, 7]) && last.is_sorted_by(|a, b| a > b), "{of}: {last:?}");
        assert!((71..=100).all(|id| seen.contains(&id)), "{of}: some are never seen");
        // (One notch back is one back: it didn't go on past the end.)
        roll(&mut t, 1.0)?;
        assert!(cards(&t).ends_with(&[73, 72, 7]), "{of}");
        roll(&mut t, 60.0)?;
        assert!(cards(&t).starts_with(&[100, 99]), "{of}");
        // Folded and unfolded again it begins at the newest.
        roll(&mut t, -5.0)?;
        let top = cards(&t)[0];
        t.bar.unfold_app(top);
        tell(&mut t, place.1, has(&notes))?;
        assert_eq!(cards(&t), [100, 7], "{of}");
    }
    Ok(())
}

/// And over folded ones, through those of the apps that don't fit.
#[test]
fn the_wheel_goes_through_the_stacks_that_do_not_fit() -> Result<()> {
    let notes: Vec<(u32, usize)> = (0..14).map(|n| (100 - n, n as usize)).collect();
    for (look, edge, place) in everywhere() {
        let of = format!("{look:?} {edge:?} {:?}", place.0);
        let mut t = open(look, edge, place, 1.0, &notes)?;
        let first = cards(&t);
        assert!(first.len() < 14 && first[0] == 100, "{of}");
        // Under them it says how many are left, and goes to them and back.
        let says = |t: &Seen, said: usize| t.bar.pieces(place.1).parts.iter().any(|p| matches!(&p.key, Key::Rest(says) if *says == format!("+{said}")));
        assert!(says(&t, 14 - first.len()) && there(&t, Spot::Rest) && whole(&t, place.1), "{of}");
        looked_at(&t, &format!("stacks-rest-{look:?}-{edge:?}-{:?}", place.0))?;
        let mut seen = first.clone();
        for _ in 0..13_usize.div_ceil(first.len()) {
            t.bar.turn_rest();
            tell(&mut t, place.1, has(&notes))?;
            seen.extend(cards(&t));
        }
        t.bar.turn_rest();
        tell(&mut t, place.1, has(&notes))?;
        seen.extend(cards(&t));
        assert!((87..=100).all(|id| seen.contains(&id)), "{of}: {seen:?}");
        while t.bar.pieces(place.1).skipped.get() > 0 {
            t.bar.turn_rest();
            tell(&mut t, place.1, has(&notes))?;
        }
        assert_eq!(cards(&t), first, "{of}");
        for (notches, end) in [(-1.0, 87), (1.0, 100)] {
            for _ in 0..20 {
                let on = t.bar.home_spot(Spot::Note(cards(&t)[0])).unwrap();
                assert!(t.bar.stacks_roll((on.x + 30.0, on.y + 4.0), notches), "{of}");
                tell(&mut t, place.1, has(&notes))?;
            }
            assert!(cards(&t).contains(&end) && cards(&t).len() == first.len(), "{of}: {:?}", cards(&t));
        }
    }
    Ok(())
}

/// Two unfolded: each folds where it is, whichever was the first.
#[test]
fn one_folds_with_another_unfolded() -> Result<()> {
    let notes = [(22, 0), (20, 1), (19, 0), (17, 1), (16, 2)];
    for (edge, place) in Edge::ALL.into_iter().flat_map(|edge| PLACES.map(|place| (edge, place))) {
        let mut t = open(Look::Islands, edge, place, 1.0, &notes)?;
        for id in [22, 20, 22, 20] {
            let key = t.bar.home_spot(Spot::Group(id));
            t.bar.unfold_app(id);
            tell(&mut t, place.1, has(&notes))?;
            assert!(key.is_some() && t.bar.home_spot(Spot::Group(id)) == key && whole(&t, place.1), "{edge:?} {:?} {id}", place.0);
        }
    }
    Ok(())
}

/// Where there isn't room for all, what is there stays, and the rest are told in a number; with none at all, the key only tells it.
#[test]
fn what_does_not_fit_is_a_number() -> Result<()> {
    let many: Vec<(u32, usize)> = (0..40).map(|n| (100 - n, 0)).chain([(1, 1), (2, 2)]).collect();
    for scale in [1.0, 2.0] {
        for (look, edge, place) in everywhere() {
            let of = format!("{look:?} {edge:?} {:?} {scale}", place.0);
            let mut t = open(look, edge, place, scale, &many)?;
            let (folded, key) = (cards(&t), t.bar.home_spot(Spot::Group(100)));
            assert!(folded.starts_with(&[100]) && whole(&t, place.1), "{of}");
            t.bar.unfold_app(100);
            tell(&mut t, place.1, has(&many))?;
            let seen = cards(&t);
            assert!(seen.len() < 42 && whole(&t, place.1) && t.bar.home_spot(Spot::Group(100)) == key, "{of} {seen:?}");
            assert_eq!(key.is_some(), seen.len() > folded.len(), "{of}");
            let left = 40 - 1 - (seen.len() - folded.len());
            let said = format!("+{}", if key.is_some() { left } else { 39 });
            assert!(t.bar.pieces(place.1).parts.iter().any(|p| matches!(&p.key, Key::More(_, says, _) if *says == said)), "{of} {said}");
            if scale == 2.0 {
                looked_at(&t, &format!("stacks-many-{look:?}-{edge:?}-{:?}", place.0))?;
            }
        }
    }
    Ok(())
}

/// One that comes goes on top of its stack, in its place; but not over one that is being answered, which keeps its box.
#[test]
fn one_that_comes_goes_on_top_but_of_what_is_answered() -> Result<()> {
    for (look, edge, place) in everywhere() {
        let of = format!("{look:?} {edge:?} {:?}", place.0);
        let mut t = open(look, edge, place, 1.0, &[(9, 0), (8, 1), (7, 0)])?;
        tell(&mut t, place.1, has(&[(10, 0), (9, 0), (8, 1), (7, 0)]))?;
        assert_eq!(cards(&t), [10, 8], "{of}");
        let way = |id: u32| t.bar.pieces(place.1).parts.iter().find(|p| matches!(p.key, Key::Note(of, _) if of == id)).map(|p| (p.new, p.way));
        assert!(matches!(way(10), Some((true, Way::Over))) && matches!(way(8), Some((false, Way::Own))), "{of}");

        tell(&mut t, place.1, has(&[(9, 0), (8, 1), (7, 0)]))?;
        t.bar.unfold_app(9);
        tell(&mut t, place.1, has(&[(9, 0), (8, 1), (7, 0)]))?;
        t.bar.answer(&t.painter, 9)?;
        t.bar.answer_typed(&t.painter, "Hi".encode_utf16())?;
        tell(&mut t, place.1, has(&[(10, 0), (9, 0), (8, 1), (7, 0)]))?;
        assert!(cards(&t) == [10, 9, 7, 8] && there(&t, Spot::Answer(9)) && t.bar.answering(), "{of}");
        t.bar.unfold_app(10);
        tell(&mut t, place.1, has(&[(10, 0), (9, 0), (8, 1), (7, 0)]))?;
        assert!(cards(&t) == [9, 8] && there(&t, Spot::Answer(9)) && t.bar.answering(), "{of}: folded, it is the one on top");
        assert!(t.bar.answer_sent(&t.painter, 9)?.as_deref() == Some("Hi"), "{of}");
        // Unfolded, those out from behind the first come from where it was; and they go back.
        t.bar.answer_told(&t.painter, &reply::Word::NotTaken(9))?;
        t.bar.answer_left(&t.painter)?;
        tell(&mut t, place.1, has(&[(10, 0), (9, 0), (8, 1), (7, 0)]))?;
        t.bar.unfold_app(10);
        tell(&mut t, place.1, has(&[(10, 0), (9, 0), (8, 1), (7, 0)]))?;
        assert_eq!(cards(&t), [10, 9, 7, 8], "{of}");
        let from = t.bar.pieces(place.1).parts.iter().filter(|p| p.new && matches!(p.way, Way::From(_))).count();
        assert_eq!(from, 2, "{of}");
    }
    Ok(())
}

/// The key that quiets them is after the word, the same with any and with none; and it is there with none, over the card
/// that says so, whether they are quiet or not.
#[test]
fn they_can_be_heard_again_with_none() -> Result<()> {
    const KEY: Spot = Spot::Tile(lumbak_core::quick::Tile::Quiet);
    let quiet = |notes, quiet| Told { notes, quiet, off: None };
    for (look, edge, place) in everywhere() {
        let of = format!("{look:?} {edge:?} {:?}", place.0);
        let mut t = open(look, edge, place, 1.0, &[(1, 0)])?;
        let across = |t: &Seen| t.bar.home_spot(KEY).map(|at| at.x);
        let at = across(&t);
        assert!(at.is_some() && there(&t, Spot::Clear) && t.bar.tells(Hit::Home(KEY)) && t.bar.said_of(KEY).is_some(), "{of}");
        tell(&mut t, place.1, quiet(&[(1, 0)], true))?;
        assert!(across(&t) == at && t.bar.pieces(place.1).parts.iter().filter(|p| p.new).all(|p| p.key == Key::Quiet(true)), "{of}: only its sign changes");
        looked_at(&t, &format!("stacks-quiet-{look:?}-{edge:?}-{:?}", place.0))?;
        if place.0 == News::Own {
            continue; // (with none that pill goes, and its panel with it)
        }
        tell(&mut t, place.1, quiet(&[], true))?;
        let key = t.bar.home_spot(KEY);
        assert!(across(&t) == at && !there(&t, Spot::Clear) && whole(&t, place.1), "{of}");
        let says = |t: &Seen| t.bar.pieces(place.1).parts.iter().any(|p| matches!(p.key, Key::Nothing(_)));
        assert!(says(&t), "{of}");
        looked_at(&t, &format!("stacks-quiet-none-{look:?}-{edge:?}-{:?}", place.0))?;
        tell(&mut t, place.1, quiet(&[], false))?;
        assert_eq!(t.bar.home_spot(KEY), key, "{of}");
        t.bar.open(None)?;
        tell(&mut t, place.1, quiet(&[], false))?;
        t.bar.open(Some(place.1))?;
        assert!(there(&t, KEY) && says(&t) && whole(&t, place.1), "{of}");
        looked_at(&t, &format!("stacks-none-{look:?}-{edge:?}-{:?}", place.0))?;
    }
    // With none, and a pill of their own that isn't there, it is in the main one's.
    let mut t = open(Look::Islands, Edge::Bottom, (News::Own, Panel::Home), 1.0, &[])?;
    assert!(there(&t, KEY));
    tell(&mut t, Panel::Home, quiet(&[], true))?;
    assert!(there(&t, KEY));
    tell(&mut t, Panel::Home, quiet(&[(1, 0)], true))?;
    assert!(!there(&t, KEY));
    Ok(())
}

/// The stack of an app that was turned off is one card with the way back, in its place also when Windows has let go of all it had.
#[test]
fn an_app_turned_off_can_be_heard_again_from_its_place() -> Result<()> {
    for (look, edge, place) in everywhere() {
        let of = format!("{look:?} {edge:?} {:?}", place.0);
        let notes = [(5, 0), (4, 1), (3, 1), (2, 2)];
        let mut t = open(look, edge, place, 1.0, &notes)?;
        let off = |notes| Told { notes, quiet: false, off: Some((1, 1)) };
        tell(&mut t, place.1, off(&notes))?;
        assert_eq!(cards(&t), [5, 2], "{of}");
        let undo = t.bar.home_spot(Spot::Allow);
        let between = |t: &Seen| t.bar.home_spot(Spot::Note(5)).zip(t.bar.home_spot(Spot::Note(2))).zip(t.bar.home_spot(Spot::Allow)).is_some_and(|((a, b), it)| a.y < it.y && it.y < b.y);
        assert!(between(&t) && !there(&t, Spot::Group(4)), "{of}");
        looked_at(&t, &format!("stacks-off-{look:?}-{edge:?}-{:?}", place.0))?;
        tell(&mut t, place.1, off(&[(5, 0), (2, 2)]))?;
        // (A pill of their own is shorter with an app less, and its panel follows it a little.)
        assert!(between(&t) && (place.0 == News::Own || t.bar.home_spot(Spot::Allow) == undo), "{of}");
        tell(&mut t, place.1, has(&notes))?;
        assert_eq!(cards(&t), [5, 4, 2], "{of}");
    }
    Ok(())
}

/// A right click anywhere on one is for it, or for its stack; on the rest of the panel, for the bar.
#[test]
fn its_menu_is_its_own() -> Result<()> {
    for (look, edge, place) in everywhere() {
        let of = format!("{look:?} {edge:?} {:?}", place.0);
        let mut t = open(look, edge, place, 1.0, &[(6, 0), (5, 1), (4, 0)])?;
        let on = |t: &Seen, spot: Spot| {
            let at = t.bar.home_spot(spot).unwrap();
            t.bar.note_at_hand(t.bar.beneath(at.x + at.w / 2.0, at.y + at.h / 2.0))
        };
        for spot in [Spot::Forget(6), Spot::Group(6)] {
            assert!(on(&t, spot) == Some((6, Spot::Forget(6))), "{of} {spot:?}");
        }
        assert!(on(&t, Spot::Note(5)) == Some((5, Spot::Dismiss(5))) && on(&t, Spot::Clear).is_none(), "{of}");
        t.bar.unfold_app(6);
        tell(&mut t, place.1, has(&[(6, 0), (5, 1), (4, 0)]))?;
        assert!(on(&t, Spot::Note(4)) == Some((4, Spot::Dismiss(4))) && [Spot::Dismiss(6), Spot::Answer(6)].iter().all(|spot| on(&t, *spot) == Some((6, Spot::Dismiss(6)))), "{of}");
    }
    Ok(())
}
