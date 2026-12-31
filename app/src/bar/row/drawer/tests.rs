use crate::bar::seen::Seen;
use super::*;
use lumbak_core::settings::{Look, Settings};

const LOOKS: [Look; 8] = [Look::Islands, Look::Base, Look::Macos, Look::Windows11, Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista];
const EDGES: [Edge; 4] = [Edge::Bottom, Edge::Top, Edge::Left, Edge::Right];

fn icons(range: std::ops::Range<usize>, scale: f32) -> Vec<Sign> {
    let side = (16.0 * scale).round() as u32;
    let of = |n: usize| [[235, 235, 235], [90, 200, 120], [60, 130, 240], [250, 150, 90], [110, 80, 230]][n % 5];
    range.map(|n| Sign { key: format!("icon {n}"), icon: crate::bar::Drawn::Icon(Arc::new(Icon { w: side, h: side, bgra: (0..side * side).flat_map(|_| { let [b, g, r] = of(n); [b, g, r, 255] }).collect() })) }).collect()
}

/// A bar with so many icons on it, so many in its drawer, which is open, and so many hidden.
fn open(look: Look, edge: Edge, scale: f32, [shown, inside, hidden]: [usize; 3]) -> Result<Seen> {
    let mut t = Seen::with(Settings { look, position: edge, ..Settings::default() }, scale)?;
    // (On ours the system's signs would be counted among the icons: here they aren't there.)
    let system = if t.bar.mixed() { "" } else { "\u{E839}\u{E767}" };
    t.bar.sign(&t.painter, [icons(0..shown, scale), icons(shown..shown + inside, scale), icons(shown + inside..shown + inside + hidden, scale)], system)?;
    t.bar.drawer(&t.engine, &t.painter)?;
    Ok(t)
}

/// What the loop does with it, without its files.
fn give(t: &mut Seen, there: &Stowed) -> Result<()> {
    let mut all = t.bar.tray.signs.clone();
    let one = all.iter_mut().find_map(|group| group.iter().position(|s| s.key == there.key).map(|n| group.remove(n))).unwrap();
    let group = &mut all[there.group as usize];
    let at = there.before.as_ref().and_then(|b| group.iter().position(|s| s.key == *b)).unwrap_or(group.len());
    group.insert(at, one);
    let system = t.bar.system.clone();
    t.bar.sign(&t.painter, all, &system)
}

fn middle(at: Shape) -> (f32, f32) {
    (at.x + at.w / 2.0, at.y + at.h / 2.0)
}

#[test]
fn the_check_is_where_the_pencil_was_and_the_icons_there_stay() -> Result<()> {
    for (look, edge, scale) in LOOKS.into_iter().flat_map(|l| EDGES.map(|e| (l, e))).flat_map(|(l, e)| [1.0, 1.5].map(|s| (l, e, s))) {
        let mut t = open(look, edge, scale, [2, 6, 5])?;
        let what = format!("{look:?} {edge:?} {scale}");
        let (pencil, icon) = (t.bar.drawer_box(Hit::Choose(true)).unwrap(), t.bar.drawer_box(Hit::Tray(6)).unwrap());
        assert!(t.bar.drawer_box(Hit::Tray(8)).is_none(), "{what}: a hidden one isn't seen");
        let at = middle(pencil);
        assert!(t.bar.hit(at.0, at.1) == Some(Hit::Choose(true)), "{what}");
        t.bar.sort_icons(&t.painter, true)?;
        let all = t.bar.tray.at().unwrap();
        assert!(all.x >= 0.0 && all.y >= 0.0 && all.y + all.h <= t.bar.screen.size().1, "{what}: {all:?}");
        // (Windows 7's link, and Vista's, is at the foot, which goes down as a sheet at the top grows.)
        if edge != Edge::Top || !matches!(look, Look::Windows7 | Look::WindowsVista) {
            assert!(t.bar.hit(at.0, at.1) == Some(Hit::Choose(false)), "{what}");
            assert_eq!(middle(t.bar.drawer_box(Hit::Choice(6)).unwrap()), middle(icon), "{what}");
        }
        assert!(t.bar.drawer_box(Hit::Choice(1)).is_none(), "{what}: nor one of the bar's twice");
        for n in 2..13 {
            let at = middle(t.bar.drawer_box(Hit::Choice(n)).unwrap());
            assert!(t.bar.hit(at.0, at.1) == Some(Hit::Choice(n)), "{what}: {n}");
        }
        t.bar.sort_icons(&t.painter, false)?;
        assert_eq!(middle(t.bar.drawer_box(Hit::Choose(true)).unwrap()), at, "{what}");
    }
    Ok(())
}

#[test]
fn a_click_hides_an_icon_and_brings_it_back() -> Result<()> {
    let mut t = open(Look::Islands, Edge::Bottom, 1.0, [2, 5, 0])?;
    t.bar.sort_icons(&t.painter, true)?;
    let (check, first) = (t.bar.drawer_box(Hit::Choose(false)).unwrap(), t.bar.drawer_box(Hit::Choice(2)).unwrap());
    let visual = |t: &Seen, key: &str| t.bar.tray.drawer.as_ref().unwrap().cells.iter().find(|c| c.sign.key == key).unwrap().body.surface().visual().clone();
    let was = visual(&t, "icon 2");
    let there = t.bar.to_the_other(2).unwrap();
    assert!((&*there.key, there.group) == ("icon 2", Group::Hidden));
    give(&mut t, &there)?;
    assert!(t.bar.tray.find("icon 2") == Some(Place { group: Group::Hidden, at: 0 }) && t.bar.tray.wide() == 3, "it isn't on the bar either");
    assert!(visual(&t, "icon 2") == was, "it travels: it is the same one");
    // One row less of them now, and none went from under the pointer: the next one is where that was.
    assert_eq!((middle(t.bar.drawer_box(Hit::Choose(false)).unwrap()), t.bar.drawer_box(Hit::Choice(2)).unwrap()), (middle(check), first));
    let back = t.bar.to_the_other(6).unwrap();
    give(&mut t, &back)?;
    assert!(t.bar.tray.find("icon 2") == Some(Place { group: Group::Drawer, at: 4 }));
    // One of the bar's is hidden from there, and gone from it.
    let there = t.bar.to_the_other(0).unwrap();
    give(&mut t, &there)?;
    assert!(t.bar.tray.find("icon 0") == Some(Place { group: Group::Hidden, at: 0 }) && t.bar.tray.wide() == 2);
    t.bar.sort_icons(&t.painter, false)?;
    assert!(t.bar.tray.drawer.as_ref().unwrap().cells.iter().all(|c| c.sign.key != "icon 0"), "nor in the drawer, out of the mode");
    Ok(())
}

#[test]
fn with_none_in_the_drawer_the_arrow_is_the_way_to_the_mode() -> Result<()> {
    let mut t = open(Look::Islands, Edge::Bottom, 1.0, [2, 0, 0])?;
    assert!(t.bar.tray.out && t.bar.tray.wide() == 3);
    let words = |t: &Seen| t.bar.tray.drawer.as_ref().unwrap().words.iter().map(|w| w.0).collect::<Vec<_>>();
    assert!(words(&t).contains(&Word::Nothing));
    t.bar.sort_icons(&t.painter, true)?;
    for _ in 0..2 {
        let there = t.bar.to_the_other(0).unwrap();
        give(&mut t, &there)?;
    }
    let now = words(&t);
    assert!(now.contains(&Word::Name(Group::Hidden)) && now.contains(&Word::Here(Group::Drawer)) && !now.contains(&Word::Here(Group::Hidden)));
    assert!(t.bar.tray.out && t.bar.tray.wide() == 1, "with all of them hidden there is still a way back");
    t.bar.sign(&t.painter, Default::default(), "")?;
    assert!(!t.bar.tray.out, "no icon at all");
    Ok(())
}

#[test]
fn an_icon_is_dragged_from_group_to_group() -> Result<()> {
    for edge in EDGES {
        let mut t = open(Look::Islands, edge, 1.0, [1, 3, 3])?;
        t.bar.sort_icons(&t.painter, true)?;
        let drag = |t: &mut Seen, from: usize, to: usize| -> Result<Option<Stowed>> {
            let at = middle(t.bar.drawer_box(Hit::Choice(from)).unwrap());
            assert!(t.bar.tray_down(at.0, at.1));
            assert!(t.bar.tray_move(&t.painter, at.0 + 10.0, at.1)? == Moved::Taken);
            let to = middle(t.bar.drawer_box(Hit::Choice(to)).unwrap());
            t.bar.tray_move(&t.painter, to.0, to.1)?;
            Ok(t.bar.tray_up().unwrap().1)
        };
        let there = drag(&mut t, 2, 5)?.unwrap();
        assert!((&*there.key, there.group, there.before.as_deref()) == ("icon 2", Group::Hidden, Some("icon 5")), "{edge:?}");
        give(&mut t, &there)?;
        let there = drag(&mut t, 3, 1)?.unwrap();
        assert!((&*there.key, there.group, there.before.as_deref()) == ("icon 4", Group::Drawer, Some("icon 1")), "{edge:?}");
        give(&mut t, &there)?;
        assert!(!t.bar.drawer_done("icon 4") && t.bar.sorting());
    }
    Ok(())
}

/// Its glass is as round as the settings have all that is ours, and so is the button in it.
#[test]
fn its_corners_are_the_settings() -> Result<()> {
    for (look, edge) in [Look::Islands, Look::Base].into_iter().flat_map(|l| EDGES.map(|e| (l, e))) {
        for (corners, round) in [(0, 0.0), (5, 5.0), (20, 20.0)] {
            let mut t = Seen::with(Settings { look, position: edge, corners, ..Settings::default() }, 1.0)?;
            t.bar.sign(&t.painter, [icons(0..2, 1.0), icons(2..8, 1.0), Vec::new()], "\u{E839}\u{E767}")?;
            t.bar.drawer(&t.engine, &t.painter)?;
            let d = t.bar.tray.drawer.as_ref().unwrap();
            assert_eq!((d.at.r, d.glass.to().r), (round, round), "{look:?} {edge:?} {corners}");
        }
    }
    Ok(())
}

/// For somebody to look at (`LUMBAK_SHOTS`): as it opens, in the mode, an icon on its way, and with none hidden.
#[test]
fn it_is_seen() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    for (look, edge, scale) in LOOKS.into_iter().flat_map(|l| [(l, Edge::Bottom, 1.0), (l, Edge::Bottom, 1.5), (l, Edge::Top, 1.0), (l, Edge::Left, 1.0)]) {
        let mut t = open(look, edge, scale, [3, 6, 2])?;
        let name = |what: &str| format!("drawer-{look:?}-{edge:?}-{}-{what}", scale * 100.0);
        let shot = |t: &Seen, what: &str, ms| lumbak_compose::shot(&t.bar.screen, ms)?.keep(&name(what)).map_err(windows::core::Error::from);
        t.bar.point(Some(middle(t.bar.drawer_box(Hit::Choose(true)).unwrap())))?;
        shot(&t, "1-rest", 500)?;
        t.bar.sort_icons(&t.painter, true)?;
        if edge == Edge::Bottom {
            shot(&t, "2-comes", 60)?;
        }
        t.bar.point(Some(middle(t.bar.drawer_box(Hit::Choice(4)).unwrap())))?;
        shot(&t, "3-mode", 500)?;
        if edge != Edge::Bottom {
            continue;
        }
        let there = t.bar.to_the_other(4).unwrap();
        give(&mut t, &there)?;
        shot(&t, "4-goes", 60)?;
        shot(&t, "5-gone", 500)?;
        while !t.bar.tray.of(Group::Drawer).is_empty() {
            let there = t.bar.to_the_other(3).unwrap();
            give(&mut t, &there)?;
        }
        shot(&t, "6-none", 500)?;
        t.bar.sort_icons(&t.painter, false)?;
        shot(&t, "7-rest-none", 500)?;
    }
    Ok(())
}
