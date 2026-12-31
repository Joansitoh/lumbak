use crate::bar::row::fit::tests::Trial;
use crate::bar::seen::{Seen, looked_at};
use super::*;
use lumbak_core::pill::Notification;
use lumbak_core::settings::{Look, Settings, StartMenu};

fn trial(look: Look, position: Edge, clock_in_status: bool) -> Result<Trial> {
    let mut t = Trial::with(Settings { look, position, clock_in_status, ..Settings::default() })?;
    t.apps(3, 0)?;
    Ok(t)
}

/// Each of our bars: the look, the edge, and whether the clock is in the status pill.
fn ours() -> impl Iterator<Item = (Look, Edge, bool)> {
    [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.into_iter().flat_map(move |edge| [false, true].map(|joined| (look, edge, joined))))
}

/// Just inside a pill's end, in its middle across.
fn end_of(bar: &Bar, part: Part) -> (f32, f32) {
    let at = bar.shapes()[part as usize];
    let ((from, _), across) = (bar.run(at), bar.pair((at.x + at.w / 2.0, at.y + at.h / 2.0)).1);
    bar.pair((from + 4.0, across))
}

/// With nothing turned on: a press on any pill is the click it was until the pointer goes far enough, and then it is in the hand,
/// with the marks; and put back, all is as before.
#[test]
fn any_pill_is_taken_by_dragging_it() -> Result<()> {
    for (look, edge, joined) in ours() {
        let mut t = trial(look, edge, joined)?;
        for part in Part::ALL.map(|p| p.0).into_iter().filter(|part| t.bar.has(*part)).collect::<Vec<_>>() {
            let what = format!("{look:?} {edge:?} {part:?}");
            let ((x, y), row) = (end_of(&t.bar, part), t.bar.shapes());
            let (hit, along) = (t.bar.hit(x, y), t.bar.along_at(x, y));
            t.bar.grasp(x, y);
            t.bar.haul(&t.painter, along + TRAVEL - 1.0)?;
            assert!(!t.bar.carrying() && t.bar.grips.is_empty() && t.bar.shapes() == row && t.bar.hit(x, y) == hit, "{what}");
            assert!(t.bar.let_go()?.is_none(), "{what}: a click");

            t.bar.grasp(x, y);
            t.bar.haul(&t.painter, along + TRAVEL)?;
            t.bar.zones(&t.painter)?;
            assert_eq!(t.bar.held_part(), Some(part), "{what}");
            assert!(!t.bar.grips.is_empty() && t.bar.zones.is_some(), "{what}");
            t.bar.haul(&t.painter, t.bar.screen.long() / 3.0)?;
            t.bar.hand_back()?;
            assert!(t.bar.held_part().is_none() && t.bar.grips.is_empty() && t.bar.zones.is_none() && t.bar.shapes() == row, "{what}");
            assert!(t.bar.glasses().into_iter().zip(row).all(|(glass, at)| t.bar.run(glass.to()) == t.bar.run(at)), "{what}");
            assert!(matches!(t.bar.let_go()?, Some(Dropped::Nothing)), "{what}: no click");
        }
    }
    Ok(())
}

/// An app, Start's tile and what is in the tray have a drag of their own; between two apps it is their pill that is taken.
#[test]
fn what_has_a_drag_of_its_own_keeps_it() -> Result<()> {
    for (look, edge) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
        let what = format!("{look:?} {edge:?}");
        // (With room for all of it: narrower, the apps are side by side.)
        let mut t = Seen::on(Settings { look, position: edge, start_menu: lumbak_core::settings::StartMenu::Tile, ..Settings::default() }, 1.0, (1600, 1400))?;
        let half = t.bar.step() / 2.0;
        let mut held = |on: Hit, aside: f32| -> Result<(Option<Part>, bool)> {
            let at = t.bar.shapes()[Part::Apps as usize];
            let across = t.bar.pair((at.x + at.w / 2.0, at.y + at.h / 2.0)).1;
            let along = t.bar.middle(on) + aside;
            let (x, y) = t.bar.pair((along, across));
            t.bar.grasp(x, y);
            t.bar.haul(&t.painter, along + 2.0 * TRAVEL)?;
            let is = (t.bar.held_part(), t.bar.carrying());
            t.bar.let_go()?;
            Ok(is)
        };
        assert_eq!(held(Hit::App(1), 0.0)?, (None, true), "{what}");
        assert_eq!(held(Hit::App(1), half - 1.0)?, (Some(Part::Apps), true), "{what}");
        assert_eq!(held(Hit::Start, 0.0)?, (None, true), "{what}");
        assert_eq!(held(Hit::Start, half - 1.0)?, (Some(Part::Apps), true), "{what}");
        assert_eq!(held(Hit::Tray(0), 0.0)?, (None, false), "{what}");
        // (As have the system's signs, which take the pill along if they are taken out of it.)
        assert_eq!(held(Hit::System, 0.0)?, (None, false), "{what}");
        assert_eq!(held(Hit::Arrow, 0.0)?, (Some(Part::Status), true), "{what}");
    }
    Ok(())
}

/// A bar of ours with Start's tile, and room for all of it.
fn with_start(chosen: Settings) -> Result<Seen> {
    Seen::on(Settings { start_menu: StartMenu::Tile, ..chosen }, 1.0, (1600, 1400))
}

/// The tile is at that end of the apps, and each thing answers where it is, with its marks under it.
fn start_is_at(bar: &Bar, side: StartSide, what: &str) {
    let apps = 0..bar.shown.len();
    let mut row: Vec<Hit> = apps.clone().map(Hit::App).collect();
    row.insert(if side == StartSide::End { row.len() } else { 0 }, Hit::Start);
    assert!(row.iter().map(|on| bar.middle(*on)).is_sorted_by(|a, b| b - a >= 30.0), "{what}: {:?}", row.iter().map(|on| bar.middle(*on)).collect::<Vec<_>>());
    for on in row {
        let (x, y) = bar.point_of(on).unwrap();
        assert!(bar.hit(x, y) == Some(on), "{what}: {}", bar.middle(on));
    }
    let (from, long) = bar.run(bar.shapes()[Part::Apps as usize]);
    for n in apps.filter(|n| !bar.marks[*n].is_empty()) {
        let marks: Vec<_> = bar.marks[n].iter().map(|m| bar.run(m.to())).collect();
        let (first, last) = (marks[0], marks[marks.len() - 1]);
        assert!((from + (first.0 + last.0 + last.1) / 2.0 - bar.middle(Hit::App(n))).abs() <= 1.0, "{what}: the marks of {n}");
    }
    let tile = bar.run(bar.start_tile());
    assert!(tile.0 >= from && tile.0 + tile.1 <= from + long && bar.seat == bar.start_from(), "{what}");
}

#[test]
fn start_is_dragged_to_the_other_end_of_the_apps() -> Result<()> {
    use StartSide::{End, Start};
    for (look, edge) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
        let what = format!("{look:?} {edge:?}");
        let mut t = with_start(Settings { look, position: edge, ..Settings::default() })?;
        let row = t.bar.shapes();
        let (from, long) = t.bar.run(row[Part::Apps as usize]);
        start_is_at(&t.bar, Start, &what);
        for (was, other, way) in [(Start, End, 1.0), (End, Start, -1.0)] {
            let (x, y) = t.bar.point_of(Hit::Start).unwrap();
            let along = t.bar.along_at(x, y);
            // Until it has gone far enough, it is the click it was.
            t.bar.grasp(x, y);
            t.bar.haul(&t.painter, along + way * (TRAVEL - 1.0))?;
            assert!(!t.bar.carrying() && t.bar.hit(x, y) == Some(Hit::Start) && t.bar.let_go()?.is_none(), "{what}: a click");

            // (The tile is behind the pointer by what it took to be a drag.)
            let middle = from + long / 2.0 + way * TRAVEL;
            for back in [true, false] {
                t.bar.grasp(x, y);
                t.bar.haul(&t.painter, along + way * TRAVEL)?;
                assert!(t.bar.returns() && t.bar.held_part().is_none() && t.bar.start_end() == was, "{what}");
                t.bar.haul(&t.painter, middle - way * 3.0)?;
                assert_eq!(t.bar.start_end(), was, "{what}: not yet at the middle");
                t.bar.haul(&t.painter, middle + way * 3.0)?;
                assert_eq!((t.bar.start_end(), t.bar.chosen.start_side), (other, was), "{what}: past it");
                if way > 0.0 && !back {
                    looked_at(&t, &format!("start-{look:?}-{edge:?}-halfway"))?;
                }
                t.bar.haul(&t.painter, middle + way * 900.0)?;
                if back {
                    t.bar.hand_back()?;
                    assert!(matches!(t.bar.let_go()?, Some(Dropped::Nothing)), "{what}: no click");
                    start_is_at(&t.bar, was, &what);
                }
            }
            assert!(matches!(t.bar.let_go()?, Some(Dropped::Start(side)) if side == other), "{what}");
            start_is_at(&t.bar, other, &what);
            assert!(t.bar.shapes() == row, "{what}: the pills are where they were");
            looked_at(&t, &format!("start-{look:?}-{edge:?}-{other:?}"))?;
        }
    }
    Ok(())
}

#[test]
fn start_goes_to_the_end_that_is_chosen_and_stays_after_the_last_app() -> Result<()> {
    for (look, edge) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
        let what = format!("{look:?} {edge:?}");
        let mut t = Trial::with(Settings { look, position: edge, start_menu: StartMenu::Tile, start_side: StartSide::End, ..Settings::default() })?;
        // (Until the apps are as close as they get: past that some are out of sight.)
        for many in [1, 4, 9, 3, 14, 5] {
            t.apps(many, 0)?;
            start_is_at(&t.bar, StartSide::End, &format!("{what}, {many} apps"));
        }
        for (start_side, start_menu) in [(StartSide::Start, StartMenu::Tile), (StartSide::End, StartMenu::Tile), (StartSide::Start, StartMenu::Pill), (StartSide::End, StartMenu::Windows)] {
            t.bar.set(&Settings { start_side, start_menu, ..t.bar.chosen().clone() })?;
            if start_menu != StartMenu::Pill {
                start_is_at(&t.bar, start_side, &what);
            }
        }
    }
    Ok(())
}

/// The menu opens over it where it is, and the same place puts it away.
#[test]
fn the_menu_opens_over_start_at_either_end() -> Result<()> {
    for look in [Look::Islands, Look::Base] {
        let mut middles = Vec::new();
        for start_side in [StartSide::Start, StartSide::End] {
            let mut t = with_start(Settings { look, start_side, ..Settings::default() })?;
            let (x, y) = t.bar.point_of(Hit::Start).unwrap();
            t.bar.point(Some((x, y)))?;
            t.bar.start(&t.engine, &t.painter, &mut Start::of_nobody(), &[Seen::app(0), Seen::app(1)])?;
            let at = t.bar.start_at().unwrap();
            assert!((at.x + at.w / 2.0 - x).abs() <= 1.0, "{look:?} {start_side:?}");
            assert!(t.bar.hit(x, y) == Some(Hit::Start), "{look:?} {start_side:?}");
            looked_at(&t, &format!("start-{look:?}-menu-{start_side:?}"))?;
            // (With it out the tile can't be taken from under it.)
            t.bar.grasp(x, y);
            t.bar.haul(&t.painter, x + 100.0)?;
            assert!(!t.bar.carrying(), "{look:?} {start_side:?}");
            t.bar.open(None)?;
            middles.push(x);
        }
        assert_eq!(middles[1] - middles[0], 5.0 * SLOT, "{look:?}");
    }
    Ok(())
}

#[test]
fn start_is_not_dragged_on_a_locked_bar_nor_in_windows_looks() -> Result<()> {
    for (look, lock_bar) in [(Look::Islands, true), (Look::Base, true), (Look::Windows10, false), (Look::Windows81, false), (Look::Windows7, false), (Look::WindowsVista, false)] {
        let mut t = with_start(Settings { look, lock_bar, start_side: StartSide::End, ..Settings::default() })?;
        let (x, y) = t.bar.point_of(Hit::Start).unwrap();
        assert_eq!(x > t.bar.middle(Hit::App(4)), !look.flat(), "{look:?}");
        t.bar.grasp(x, y);
        t.bar.haul(&t.painter, x + 100.0)?;
        assert!(!t.bar.carrying(), "{look:?}");
    }
    Ok(())
}

/// Locked, in Windows' looks, or with something out of the bar, no pill moves; also if that came after the press. The apps do.
#[test]
fn there_are_times_when_none_can_be_taken() -> Result<()> {
    let takes = |t: &mut Seen| -> Result<bool> {
        let (x, y) = end_of(&t.bar, Part::Clock);
        t.bar.grasp(x, y);
        t.bar.haul(&t.painter, t.bar.along_at(x, y) - 2.0 * TRAVEL)?;
        let took = t.bar.held_part().is_some();
        t.bar.let_go()?;
        Ok(took)
    };
    for look in [Look::Islands, Look::Base] {
        let mut t = Seen::with(Settings { look, ..Settings::default() }, 1.0)?;
        assert!(takes(&mut t)?, "{look:?}");
        t.bar.open(Some(Panel::Quick))?;
        assert!(!takes(&mut t)?, "{look:?}: a panel");
        t.bar.open(None)?;
        t.bar.menu(&t.engine, &t.painter, end_of(&t.bar, Part::Clock), None)?;
        assert!(!takes(&mut t)?, "{look:?}: a menu");
        t.bar.menu_away()?;
        let note = Notification { id: 1, title: "Somebody".into(), text: "Something".into(), sender: Seen::app(1), call: false, code: None };
        t.bar.notice(&t.painter, Some(&notice::Notice { note: &note, name: "Made-up mail", extra: None, more: 0, until: None }), &mut t.icons)?;
        assert!(t.bar.noticed() && !takes(&mut t)?, "{look:?}: a card");
        t.bar.notice(&t.painter, None, &mut t.icons)?;
        t.bar.withdraw();

        // A panel opened by its key: before the pointer has gone far enough, and with the pill in the hand already.
        let ((x, y), row) = (end_of(&t.bar, Part::Clock), t.bar.shapes());
        let along = t.bar.along_at(x, y);
        for far in [0.0, 60.0] {
            t.bar.grasp(x, y);
            t.bar.haul(&t.painter, along - far)?;
            t.bar.open(Some(Panel::Quick))?;
            t.bar.haul(&t.painter, along - 90.0)?;
            assert!(t.bar.held_part().is_none() && t.bar.grips.is_empty(), "{look:?} {far}");
            t.bar.let_go()?;
            t.bar.open(None)?;
            assert!(t.bar.shapes() == row, "{look:?} {far}");
        }

        t.bar.set(&Settings { lock_bar: true, ..t.bar.chosen().clone() })?;
        assert!(!takes(&mut t)?, "{look:?}: locked");
        let at = t.bar.shapes()[Part::Apps as usize];
        let app = t.bar.middle(Hit::App(0));
        t.bar.grasp(app, at.y + at.h / 2.0);
        t.bar.haul(&t.painter, app + 2.0 * TRAVEL)?;
        assert!(t.bar.carrying() && t.bar.carried() == Some(0), "{look:?}: an app, locked");
        t.bar.let_go()?;
    }
    for look in [Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista] {
        let mut t = Seen::with(Settings { look, ..Settings::default() }, 1.0)?;
        assert!(!takes(&mut t)?, "{look:?}");
    }
    Ok(())
}

/// For somebody to look at (`LUMBAK_SHOTS`): the bar with a pill in the hand, and once it is let go.
#[test]
fn what_a_drag_looks_like() -> Result<()> {
    for (look, edge) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
        let mut t = Seen::on(Settings { look, position: edge, ..Settings::default() }, 1.0, (1280, 800))?;
        let (x, y) = end_of(&t.bar, Part::Clock);
        t.bar.grasp(x, y);
        let along = t.bar.along_at(x, y);
        for far in [10.0, 60.0, 120.0] {
            t.bar.haul(&t.painter, along - far)?;
            t.bar.zones(&t.painter)?;
        }
        looked_at(&t, &format!("drag-{look:?}-{edge:?}-held"))?;
        t.bar.let_go()?;
        t.bar.zones(&t.painter)?;
        looked_at(&t, &format!("drag-{look:?}-{edge:?}-let-go"))?;
    }
    Ok(())
}
