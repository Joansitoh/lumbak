use super::seen::Seen;
use super::*;
use lumbak_compose::Shot;
use lumbak_core::calls::Picture;
use lumbak_core::settings::{Look, Settings};
use windows::core::Interface;

fn number(n: &str) -> Calls {
    Calls { badge: Some(Badge { number: n.into(), picture: None }), progress: None }
}

fn going(kind: Kind, done: u8) -> Calls {
    Calls { badge: None, progress: Some(Progress { kind, done }) }
}

/// A made-up app's own: a green square.
fn drawn() -> Calls {
    let picture = Picture { w: 16, h: 16, bgra: [60, 200, 60, 255].repeat(256) };
    Calls { badge: Some(Badge { number: String::new(), picture: Some(Arc::new(picture)) }), progress: None }
}

/// Green, red and blue of the px `x`, `y` from the corner of the tile of app `n`.
fn at(trial: &Seen, seen: &Shot, n: usize, (x, y): (f32, f32)) -> [i32; 3] {
    let (tile, scale) = (trial.bar.tile_box(n), trial.bar.screen.scale);
    let [b, g, r, _] = seen.at((tile.0 + x * scale) as i32, (tile.1 + y * scale) as i32);
    [r.into(), g.into(), b.into()]
}

impl Bar {
    /// The corner of a tile, in the screen's window.
    fn tile_box(&self, n: usize) -> (f32, f32) {
        let (tile, size) = (self.tile(n), self.pair((self.px(self.button()), self.px(self.high()))));
        (tile.0 - size.0 / 2.0, tile.1 - size.1 / 2.0)
    }
}

const LOOKS: [(Look, &str); 2] = [(Look::Islands, "islands"), (Look::Base, "base")];

/// Each kind of badge, on all sides and at all scales, is over the corner of its icon and in its own tile.
#[test]
fn badges_are_at_the_corner_of_the_icon() -> Result<()> {
    for ((look, name), edge, scale) in [(LOOKS[0], Edge::Bottom, 1.0), (LOOKS[0], Edge::Left, 1.25), (LOOKS[0], Edge::Right, 1.5), (LOOKS[0], Edge::Bottom, 2.0), (LOOKS[1], Edge::Bottom, 1.0), (LOOKS[1], Edge::Top, 1.75)] {
        let mut trial = Seen::with(Settings { look, position: edge, ..Settings::default() }, scale)?;
        trial.bar.wear(&trial.painter, vec![number("4"), number("99+"), drawn(), Calls { badge: Some(Badge::default()), progress: None }, number("12")])?;
        for worn in &trial.bar.worn {
            let (Some(badge), size) = (&worn.badge, trial.bar.tiles[0].size()) else { panic!("no badge") };
            let at = badge.visual().Offset()?;
            assert!(at.X >= 0.0 && at.Y >= 0.0 && at.X + badge.size().0 as f32 <= size.0 as f32, "{name} {scale}: {at:?}");
        }
        let seen = trial.seen(&format!("calls-{name}-{edge:?}-{}", scale * 100.0))?;
        let (x, y) = trial.bar.icon_at(&Seen::app(0));
        let across = if edge == Edge::Right { trial.bar.high() - x / scale - ICON - OUT + HIGH / 2.0 } else { x / scale + ICON + OUT - HIGH / 2.0 };
        let corner = (across, y / scale - OUT + 2.5);
        let [r, g, b] = at(&trial, &seen, 0, corner);
        assert!(r > 150 && r > g + 80 && r > b + 80, "{name} {edge:?} {scale}: {:?}", [r, g, b]);
    }
    Ok(())
}

#[test]
fn how_far_it_is_takes_the_place_of_the_marks_and_gives_it_back() -> Result<()> {
    for (edge, scale) in [(Edge::Bottom, 1.0), (Edge::Left, 1.5)] {
        let mut trial = Seen::with(Settings { position: edge, ..Settings::default() }, scale)?;
        trial.painter.recolour(accent::follow(lumbak_core::accent::Accent::Own, true))?;
        let marks = trial.bar.marks[3].len();
        assert!(marks > 0);
        trial.bar.wear(&trial.painter, vec![going(Kind::Normal, 50), going(Kind::Paused, 70), going(Kind::Failed, 100), going(Kind::Normal, 100), going(Kind::Unsure, 0)])?;
        assert!(trial.bar.marks.iter().all(Vec::is_empty));
        let line = |trial: &Seen, n: usize| trial.bar.worn[n].line.as_ref().map(|l| (l.track.as_ref().map(Plate::to).unwrap(), l.done.to()));
        let (track, done) = line(&trial, 0).unwrap();
        assert!(trial.bar.run(done).1 == (trial.bar.run(track).1 / 2.0).round() && line(&trial, 3).unwrap().0 == line(&trial, 3).unwrap().1);
        trial.seen(&format!("calls-progress-{edge:?}"))?;
        trial.bar.wear(&trial.painter, vec![going(Kind::Normal, 80), going(Kind::Normal, 70)])?;
        assert!(trial.bar.run(line(&trial, 0).unwrap().1).1 > trial.bar.run(done).1);
        trial.bar.wear(&trial.painter, vec![Calls::default(); 5])?;
        assert!(trial.bar.marks[3].len() == marks && trial.bar.worn.iter().all(|w| w.line.is_none()));
    }
    Ok(())
}

#[test]
fn one_that_asks_is_lit_under_its_icon_until_it_does_not() -> Result<()> {
    for (look, name) in LOOKS {
        let mut trial = Seen::with(Settings { look, ..Settings::default() }, 1.0)?;
        let still = trial.seen(&format!("calls-still-{name}"))?;
        trial.bar.shown[1].1.asks = true;
        trial.bar.wear(&trial.painter, vec![Calls::default(); 5])?;
        std::thread::sleep(std::time::Duration::from_millis(100));
        let lit = lumbak_compose::shot(&trial.bar.screen, 3000)?;
        lit.keep(&format!("calls-asks-{name}")).map_err(windows::core::Error::from)?;
        let warm = |seen: &Shot, n| at(&trial, seen, n, (5.0, 18.0)).into_iter().zip([1, 0, -1]).map(|(v, by)| v * by).sum::<i32>();
        assert!(warm(&lit, 1) > warm(&still, 1) + 60, "{name}: {} {}", warm(&lit, 1), warm(&still, 1));
        assert!((warm(&lit, 2) - warm(&still, 2)).abs() < 10);
        let parent = trial.bar.worn[1].under.as_ref().map(|u| u.visual().and_then(|v| v.Parent())).unwrap()?;
        assert!(parent == trial.bar.tiles[1].visual().Parent()?);
        // Its tile is in another pill: the light goes there too.
        let tile = trial.bar.tiles[1].visual().clone();
        tile.Parent()?.Children()?.Remove(&tile)?;
        trial.bar.clock.hold(&tile)?;
        trial.bar.wear(&trial.painter, vec![Calls::default(); 5])?;
        let parent = trial.bar.worn[1].under.as_ref().map(|u| u.visual().and_then(|v| v.Parent())).unwrap()?;
        assert!(parent == tile.Parent()? && parent != trial.bar.tiles[2].visual().Parent()?);
        trial.bar.shown[1].1.asks = false;
        trial.bar.wear(&trial.painter, vec![Calls::default(); 5])?;
        assert!(trial.bar.worn[1].light.is_none());
    }
    Ok(())
}

/// On a button with a title it is under the title, from the button's left to as far as it is.
#[test]
fn under_a_title_it_fills_the_button() -> Result<()> {
    let mut trial = Seen::new(Look::WindowsVista, false, 1.0)?;
    let mut says = vec![number("4"), Calls { badge: drawn().badge, ..going(Kind::Normal, 50) }, going(Kind::Paused, 70), going(Kind::Failed, 60), number("99+")];
    says.resize(trial.bar.shown.len(), Calls::default());
    trial.bar.shown[6].1.asks = true;
    trial.bar.wear(&trial.painter, says)?;
    let (seen, at, y) = (trial.seen("vista-bar-busy")?, trial.bar.span(Hit::App(1)).expect("shows"), trial.bar.ground().y + 24.0);
    let green = |x: f32| { let [b, g, r, _] = seen.at(x as i32, y as i32).map(i32::from); 2 * g - r - b };
    assert!(green(at.x + 6.0) > green(at.x + at.w - 6.0) + 40, "{} {}", green(at.x + 6.0), green(at.x + at.w - 6.0));
    Ok(())
}

/// In the looks Windows had: a badge at the icon's foot, the button filled from its left, and orange when it asks.
#[test]
fn the_flat_looks_have_it_as_windows_had() -> Result<()> {
    for (look, scale, name) in [(Look::Windows10, 1.0, "10"), (Look::Windows81, 1.0, "81"), (Look::Windows7, 1.0, "7"), (Look::Windows7, 1.5, "7-150"), (Look::Windows10, 2.0, "10-200")] {
        let mut trial = Seen::new(look, false, scale)?;
        let both = Calls { badge: drawn().badge, ..going(Kind::Normal, 50) };
        trial.bar.wear(&trial.painter, vec![number("4"), both, going(Kind::Paused, 70), Calls { badge: Some(Badge::default()), ..going(Kind::Failed, 60) }, number("99+")])?;
        for worn in &trial.bar.worn {
            let (Some(badge), size) = (&worn.badge, trial.bar.tiles[0].size()) else { continue };
            let at = badge.visual().Offset()?;
            assert!(at.X + badge.size().0 as f32 <= size.0 as f32 && at.Y + badge.size().1 as f32 <= size.1 as f32, "{name}: {at:?}");
        }
        let seen = trial.seen(&format!("calls-{name}"))?;
        let green = |n, x| at(&trial, &seen, n, (x, 20.0)).into_iter().zip([-1, 2, -1]).map(|(v, by)| v * by).sum::<i32>();
        assert!(green(1, 4.0) > green(0, 4.0) + 40, "{name}: {} {}", green(1, 4.0), green(0, 4.0));
        assert!(green(1, 4.0) > green(1, trial.bar.button() - 4.0) + 40, "{name}: only half of it");
        // One that asks, and with several windows: as wide as its plate is.
        trial.bar.shown[0].1.asks = true;
        trial.bar.shown[3].1.asks = true;
        trial.bar.wear(&trial.painter, vec![Calls { badge: None, ..going(Kind::Unsure, 0) }, Calls::default(), Calls::default(), Calls::default(), Calls::default()])?;
        assert!(trial.bar.worn[0].light.is_some() && trial.bar.worn[0].line.is_some() && trial.bar.worn[3].line.is_none());
        let lit = lumbak_compose::shot(&trial.bar.screen, 2800)?;
        lit.keep(&format!("calls-asks-{name}")).map_err(windows::core::Error::from)?;
        let [r, _, b] = at(&trial, &lit, 3, (5.0, 20.0));
        assert!(r > b + 80, "{name}: {r} {b}");
    }
    Ok(())
}

/// A folder has the numbers of its apps together, and open, each has its own.
#[test]
fn a_folder_has_its_apps_numbers() -> Result<()> {
    let mut trial = Seen::new(Look::Islands, false, 1.0)?;
    let window = |n: usize| lumbak_platform::wins::Win { hwnd: 90_000 + n as isize, title: String::new(), app: Seen::app(n), minimized: false };
    let folder = lumbak_core::folders::Folder { id: 1, name: "Made up".into(), sign: None, apps: vec![Seen::app(0), Seen::app(1)] };
    let apps = [Button { app: Seen::app(2), windows: vec![window(2)], recent: 0 }, Button { app: folder.key(), windows: vec![window(0), window(1)], recent: 0 }];
    calls::pretend_number(90_000, "4");
    calls::pretend_number(90_001, "5");
    let mut icons = Icons::new();
    trial.bar.show(&trial.painter, &mut icons, &apps, 0)?;
    assert!(trial.bar.worn[0].badge.is_none() && trial.bar.worn[1].says.badge.as_ref().is_some_and(|b| b.number == "9"));
    trial.bar.folder_open(&trial.engine, &trial.painter, &mut icons, 1, &apps)?;
    trial.seen("calls-folder")?;
    calls::pretend_number(90_000, "");
    trial.bar.show(&trial.painter, &mut icons, &apps, 0)?;
    assert!(trial.bar.worn[1].says.badge.as_ref().is_some_and(|b| b.number == "5"));
    calls::pretend_number(90_001, "");
    Ok(())
}

/// What an app wears goes with it: to another place, with its tile painted again, and out.
#[test]
fn it_goes_with_its_app() -> Result<()> {
    let mut trial = Seen::new(Look::Islands, false, 1.0)?;
    let says = || vec![number("4"), number("5"), going(Kind::Normal, 40), Calls::default(), Calls::default()];
    trial.bar.wear(&trial.painter, says())?;
    // Painted again: the badges are on the new tiles.
    trial.bar.shown.iter_mut().for_each(|t| t.0.clear());
    trial.show(3)?;
    trial.bar.wear(&trial.painter, says())?;
    let of = |trial: &Seen, n: usize| trial.bar.worn[n].badge.as_ref().map(|b| b.visual().Parent());
    assert!(of(&trial, 0) == Some(trial.bar.tiles[0].visual().cast()) && of(&trial, 1) == Some(trial.bar.tiles[1].visual().cast()));
    assert!(trial.bar.worn.iter().map(|w| &w.app).eq(trial.bar.shown.iter().map(|s| &s.0)));
    Ok(())
}
