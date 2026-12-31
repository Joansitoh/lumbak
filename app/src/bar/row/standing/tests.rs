use crate::bar::row::fit::tests::Trial;
use super::*;
use lumbak_core::pill::{Greeting, Volume};
use lumbak_core::settings::{Look, Settings};

const SIDES: [Edge; 2] = [Edge::Left, Edge::Right];

fn trial(position: Edge, look: Look) -> Result<Trial> {
    let mut trial = Trial::with(Settings { position, look, ..Settings::default() })?;
    trial.apps(6, 0)?;
    trial.bar.sign(&trial.painter, Default::default(), "\u{E701}\u{E995}\u{E83F}")?;
    Ok(trial)
}

/// Whatever a pill says, it is as wide as the bar and grows only down it.
#[test]
fn every_pill_is_as_narrow_as_the_bar() -> Result<()> {
    for edge in SIDES {
        let mut t = trial(edge, Look::Islands)?;
        t.bar.tell("26 Dec   12:34:56")?;
        for face in [Face::Idle(Greeting::Morning), Face::Volume(Volume { level: 100, muted: false }), Face::Timer { kind: Kind::Focus, left: std::time::Duration::from_secs(5999), fraction: 0.5, paused: false }] {
            t.bar.say(&face, &mut t.icons, None)?;
            let row = t.bar.shapes();
            let at = if edge == Edge::Left { 10.0 } else { 1920.0 - 10.0 - WIDE };
            assert!(row.iter().all(|s| (s.x, s.w) == (at, WIDE) && t.seen(*s)), "{edge:?}");
            let mut runs = row.map(|s| t.bar.run(s));
            runs.sort_by(|a, b| a.0.total_cmp(&b.0));
            assert!(runs.windows(2).all(|two| two[0].0 + two[0].1 < two[1].0), "{runs:?}");
        }
    }
    Ok(())
}

/// A panel is beside the bar and whole on the screen, and the rest of the row stays where it was.
#[test]
fn a_panel_opens_beside_the_bar_and_moves_nothing() -> Result<()> {
    for edge in SIDES {
        let mut t = trial(edge, Look::Islands)?;
        t.bar.history(&t.painter, &crate::feeds::load::Loads::made_up(|_| {}).history)?;
        let shut = t.bar.shapes();
        t.bar.open(Some(Panel::Widget(Widget::Load)))?;
        let open = t.bar.shapes();
        for (n, (was, is)) in shut.into_iter().zip(open).enumerate() {
            if n != Part::Load as usize {
                assert_eq!((was.x, was.y, was.w, was.h), (is.x, is.y, is.w, is.h), "{edge:?} {n}");
                continue;
            }
            assert!(t.seen(is) && is.w > 300.0 && is.h > 300.0, "{is:?}");
            assert!(if edge == Edge::Left { is.x > was.x + was.w } else { is.x + is.w < was.x }, "{edge:?}");
        }
        t.bar.open(None)?;
        assert_eq!(t.bar.shapes().map(|s| s.y), shut.map(|s| s.y));
    }
    Ok(())
}

/// What floats by itself comes out beside the bar, and is whole on the screen even from the bar's ends: names,
/// previews, menus, the drawer and an open folder.
#[test]
fn what_floats_is_beside_the_bar_too() -> Result<()> {
    for (edge, look) in SIDES.into_iter().flat_map(|e| [(e, Look::Islands), (e, Look::Windows10)]) {
        let mut t = trial(edge, look)?;
        let sign = |n: u8| Sign { key: format!("icon {n}"), icon: crate::bar::Drawn::Icon(std::sync::Arc::new(Icon { w: 16, h: 16, bgra: vec![255; 1024] })) };
        t.bar.sign(&t.painter, [vec![sign(0)], (1..6).map(sign).collect(), Vec::new()], "\u{E701}\u{E995}\u{E83F}")?;
        let bar = t.bar.shapes()[2];
        let beside = |at: Shape| if edge == Edge::Left { at.x >= bar.x + bar.w } else { at.x + at.w <= bar.x };
        let off = |t: &Trial, at: Shape, what: &str| assert!(at.w > 1.0 && t.seen(at) && beside(at), "{edge:?} {look:?} {what}: {at:?}");
        for on in [Hit::App(0), Hit::Clock] {
            t.bar.peek(&t.engine, &t.painter, Some((on, "What it is called")), &[])?;
            off(&t, t.bar.peek.as_ref().unwrap().at, "a name");
        }
        t.bar.peek(&t.engine, &t.painter, Some((Hit::App(3), "An app")), &[(1, "A window"), (2, "Another")])?;
        off(&t, t.bar.peek.as_ref().unwrap().at, "the previews");
        t.bar.peek(&t.engine, &t.painter, None, &[])?;
        for on in [Hit::App(0), Hit::Clock] {
            let at = t.bar.point_of(on).unwrap();
            t.bar.menu(&t.engine, &t.painter, at, None)?;
            assert!(!t.bar.acts().is_empty());
            t.bar.acts().into_iter().for_each(|(_, at)| off(&t, at, "a menu"));
            t.bar.menu_away()?;
        }
        t.bar.drawer(&t.engine, &t.painter)?;
        off(&t, t.bar.tray.at().unwrap(), "the drawer");
        t.bar.open(None)?;
        let buttons = [Button { app: "folder:C:\\Made up\\0.exe\nC:\\Made up\\1.exe".into(), windows: Vec::new(), recent: 0 }];
        t.bar.show(&t.painter, &mut t.icons, &buttons, 0)?;
        t.bar.folder_open(&t.engine, &t.painter, &mut t.icons, 0, &buttons)?;
        let folder = t.bar.folder_at().unwrap();
        off(&t, folder, "a folder");
        t.bar.peek(&t.engine, &t.painter, Some((Hit::Inside(1), "An app")), &[(1, "A window"), (2, "Another")])?;
        let at = t.bar.peek.as_ref().unwrap().at;
        off(&t, at, "the previews of an app of a folder");
        assert!(if edge == Edge::Left { at.x >= folder.x + folder.w } else { at.x + at.w <= folder.x }, "{at:?} {folder:?}");
    }
    Ok(())
}

/// Up and down the bar an app is dragged to another place.
#[test]
fn an_app_is_dragged_down_the_bar() -> Result<()> {
    for look in [Look::Islands, Look::Windows10] {
        let mut t = trial(Edge::Left, look)?;
        let (x, y) = (t.bar.shapes()[2].x + 8.0, t.bar.middle(Hit::App(1)));
        t.bar.grasp(x, y);
        // (A little past the place: right over another app they would become a folder.)
        let two = 2.0 * (t.bar.middle(Hit::App(2)) - y) + 22.0;
        // (Across the bar it goes nowhere.)
        assert_eq!(t.bar.haul(&t.painter, t.bar.along_at(x + 90.0, y))?, None, "{look:?}");
        assert_eq!(t.bar.haul(&t.painter, t.bar.along_at(x, y + two))?, Some((1, 3)), "{look:?}");
    }
    Ok(())
}

/// Out of the way it is past its edge, all of it; and what calls it is that edge, from end to end.
#[test]
fn hidden_it_is_past_its_edge() -> Result<()> {
    for (edge, look) in SIDES.into_iter().flat_map(|e| [(e, Look::Islands), (e, Look::Windows10)]) {
        let mut t = trial(edge, look)?;
        let past = |s: &Shape| if edge == Edge::Left { s.x + s.w <= 0.0 } else { s.x >= 1920.0 };
        assert!(!t.bar.shapes().iter().any(past));
        let wide = if look == Look::Islands { WIDE } else { flat::WIDE };
        assert!(t.bar.thickness() as f32 >= wide);
        t.bar.away.over = true;
        assert!(t.bar.shapes().iter().all(past), "{edge:?} {look:?}");
        t.bar.hides(true, false);
        assert_eq!(t.bar.thickness(), 0);
    }
    Ok(())
}

/// The compositor's own picture of the whole screen: there is something of the bar where its pills are, and nothing
/// anywhere else.
#[test]
fn it_is_drawn_where_it_says_it_is() -> Result<()> {
    for edge in SIDES {
        let t = trial(edge, Look::Islands)?;
        let wall = Color { A: 255, R: 40, G: 70, B: 110 };
        let sheet = Surface::new(&t.painter, 1920, 1080)?;
        sheet.paint(|dc| fill(dc, Shape::of(1920.0, 1080.0, 0.0), wall))?;
        t.bar.screen.under(sheet.visual())?;
        let seen = lumbak_compose::shot(&t.bar.screen, 2500)?;
        let bare = |x: f32, y: f32| {
            let px = seen.at(x as i32, y as i32);
            [(px[0], wall.B), (px[1], wall.G), (px[2], wall.R)].into_iter().all(|(is, was)| is.abs_diff(was) < 3)
        };
        for s in t.bar.shapes() {
            assert!(!bare(s.x + 5.0, s.y + s.h / 2.0) && !bare(s.x + s.w - 5.0, s.y + s.h / 2.0), "{edge:?} {s:?}");
            assert!(bare(s.x - 4.0, s.y + s.h / 2.0) && bare(s.x + s.w + 4.0, s.y + s.h / 2.0), "{edge:?} {s:?}");
        }
        assert!((0..1080).step_by(40).all(|y| bare(960.0, y as f32)));
    }
    Ok(())
}

#[test]
fn the_clock_is_told_in_lines() {
    assert_eq!(lines("12:34"), ["12:34", "", ""]);
    assert_eq!(lines("12:34:56"), ["12:34", "56", ""]);
    assert_eq!(lines("26 Dec   12:34"), ["12:34", "", "26 Dec"]);
    assert_eq!(lines("3:07 PM"), ["3:07", "PM", ""]);
    assert_eq!(lines("26 Dec   3:07:56 PM"), ["3:07", "56 PM", "26 Dec"]);
}

#[test]
fn a_day_in_halves_has_room_for_its_letters() -> Result<()> {
    crate::lang::count(lumbak_core::settings::Hours::Twelve);
    for (look, position) in [(Look::Islands, Edge::Bottom), (Look::Islands, Edge::Left), (Look::Base, Edge::Bottom), (Look::Windows10, Edge::Bottom), (Look::Windows10, Edge::Left), (Look::Windows7, Edge::Left)] {
        let mut t = crate::bar::seen::Seen::with(Settings { look, position, clock_seconds: true, ..Settings::default() }, 1.5)?;
        t.bar.tell("26 Dec   3:07:56 PM")?;
        crate::bar::seen::looked_at(&t, &format!("hours-{look:?}-{position:?}"))?;
    }
    crate::lang::count(lumbak_core::settings::Hours::Windows);
    Ok(())
}

#[test]
fn and_with_its_seconds() {
    assert_eq!(lines("26 dic   12:34:56"), ["12:34", "56", "26 dic"]);
}

/// The same thing from each edge: as far from the bar, over the middle of what it came from, and whole on the screen.
#[test]
fn what_comes_out_of_a_bar_is_beside_it() {
    // (The bar takes 56 px of its edge, and what comes out of it stands 10 from it.)
    let at = |edge: Edge, middle| {
        let (long, deep) = edge.pair((1920.0, 1080.0));
        let s = on_foot(edge, (long, deep), deep - 66.0, middle, (300.0, 400.0), 8.0);
        (s.x, s.y, s.w, s.h)
    };
    assert_eq!(at(Edge::Bottom, 960.0), (810.0, 614.0, 300.0, 400.0));
    assert_eq!(at(Edge::Top, 960.0), (810.0, 66.0, 300.0, 400.0));
    assert_eq!(at(Edge::Left, 540.0), (66.0, 340.0, 300.0, 400.0));
    assert_eq!(at(Edge::Right, 540.0), (1554.0, 340.0, 300.0, 400.0));
    assert_eq!([at(Edge::Left, 0.0).1, at(Edge::Left, 1080.0).1], [8.0, 672.0]);
    assert_eq!([at(Edge::Bottom, 0.0).0, at(Edge::Top, 1920.0).0], [8.0, 1612.0]);
}
