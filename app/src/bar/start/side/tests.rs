use super::super::super::seen::{Seen, looked_at};
use super::*;
use lumbak_core::edge::Edge;
use lumbak_core::offers::Can;
use lumbak_core::search::Item;
use lumbak_core::settings::Look;

const FILES: [(&str, bool); 3] = [(r"C:\Made up\Work\2026\Invoice 114.xlsx", false), (r"C:\Made up\Work\Inbox", true), (r"D:\Clients\Somebody and sons\Archive\2026\Autumn\Interview with a very long name that goes over to another line.txt", false)];

/// Start of a made-up user.
fn start() -> Start {
    let mut start = Start::of_nobody();
    let can = Can { elevate: true, place: true, uninstall: true, empty: false };
    let apps = ["Internet Reader", "Invoices", "Paint"].iter().enumerate().map(|(n, name)| Item { name: name.to_string(), key: Seen::app(n), can, ..Default::default() });
    let page = Item { name: "Installed apps".into(), key: "page:SettingsPageApps".into(), sign: Some('\u{E71D}'), ..Default::default() };
    start.index = Index::new(apps.chain([page]).collect());
    (start.stamp, start.user) = (Some(0), "Somebody".into());
    start
}

/// The menu of its own tile, which is wide enough.
fn tile() -> Settings {
    Settings { start_menu: StartMenu::Tile, ..Settings::default() }
}

/// The menu open, with "in" typed and its files found; and the moment over, for the first to be told of.
fn found(chosen: Settings, scale: f32, start: &mut Start) -> Result<Seen> {
    let mut seen = Seen::on(chosen, scale, ((1200.0 * scale) as i32, (760.0 * scale) as i32))?;
    if seen.bar.start_in_pill() {
        seen.bar.start_room(start, &[]);
        seen.bar.open(Some(Panel::Home))?;
    }
    seen.bar.start(&seen.engine, &seen.painter, start, &[])?;
    "in".encode_utf16().try_for_each(|unit| seen.bar.start_typed(&seen.painter, start, unit))?;
    start.pretend_found("in", &FILES);
    seen.bar.start_read(&seen.painter, start, Some(false))?;
    seen.bar.start_side(&seen.painter, start)?;
    Ok(seen)
}

fn key(seen: &mut Seen, start: &mut Start, key: usize) -> Result<Option<Ask>> {
    seen.bar.start_key(&seen.painter, start, key)
}

fn side(seen: &Seen) -> &Side {
    seen.bar.start.as_ref().unwrap().side.as_ref().unwrap()
}

fn offered(seen: &Seen) -> Vec<Do> {
    side(seen).rows.iter().map(|row| row.what).collect()
}

/// The middle of the row that does that, on the screen; and of the list's of that place.
fn row_at(seen: &Seen, what: Do) -> (f32, f32) {
    let (glass, open, side) = (seen.bar.start_at().unwrap(), seen.bar.start.as_ref().unwrap(), side(seen));
    let at = side.rows.iter().find(|row| row.what == what).unwrap().at;
    (glass.x + open.edge + side.at.x + at.x + at.w / 2.0, glass.y + open.top + at.y + at.h / 2.0)
}

fn found_at(seen: &Seen, n: usize) -> (f32, f32) {
    let (glass, open) = (seen.bar.start_at().unwrap(), seen.bar.start.as_ref().unwrap());
    let at = open.page.places[n].at;
    (glass.x + open.edge + at.x + at.w / 2.0, glass.y + open.top + at.y + at.h / 2.0)
}

const ROOM: Room = Room { wide: 576.0, columns: 6, cell: (96.0, 88.0), row: 44.0, label: 32.0, round: 14.0, high: 352.0 };

#[test]
fn there_is_one_only_where_both_have_room() {
    for scale in [1.0, 1.25, 1.5, 2.0] {
        let of = |wide: f32, rows: f32| Room { wide: (wide * scale).round(), row: (44.0f32 * scale).round(), high: rows * (44.0f32 * scale).round(), ..ROOM };
        let (list, at) = of(576.0, 8.0).beside().unwrap();
        assert!(list.wide >= 283.0 * scale && at.w >= 271.0 * scale && list.wide < at.x && (at.x + at.w - 576.0 * scale).abs() <= 1.0, "{scale}: {} {at:?}", list.wide);
        assert_eq!(rows_in(at.h, scale), 6);
        assert!(of(412.0, 8.0).beside().is_none() && of(576.0, 4.0).beside().is_none());
        // Wide, the list has the more; and one row a line until it would be too long.
        let (list, at) = of(1072.0, 8.0).beside().unwrap();
        assert!(at.w == 340.0 * scale && list.abreast() == 1);
    }
}

#[test]
fn the_keys_go_in_do_things_and_come_back_and_typing_goes_on() -> Result<()> {
    let mut start = start();
    let mut seen = found(tile(), 1.0, &mut start)?;
    assert_eq!(offered(&seen), [Do::Open, Do::Elevate, Do::Place, Do::PinStart, Do::PinBar, Do::Uninstall]);
    let first = key(&mut seen, &mut start, 0x0D)?;
    // In by the right arrow, down to the third, and out: Enter is for the row while it is lit, and then for the app again.
    assert_eq!(key(&mut seen, &mut start, 0x27)?, None);
    assert_eq!(key(&mut seen, &mut start, 0x0D)?, first);
    key(&mut seen, &mut start, 0x28)?;
    key(&mut seen, &mut start, 0x28)?;
    let app = side(&seen).what.clone();
    assert_eq!(key(&mut seen, &mut start, 0x0D)?, Some(Ask::Place(app.clone())));
    key(&mut seen, &mut start, 0x28)?;
    assert_eq!(key(&mut seen, &mut start, 0x0D)?, Some(Ask::Keep(Do::PinStart, app.clone())));
    // As administrator it is the app that starts, whatever row is lit. (Asked, and never done here.)
    assert_eq!(seen.bar.start_raise(&seen.painter, &mut start)?, Some(Ask::Elevate(app)));
    assert!(!side(&seen).keyed);
    for out in [0x25, 0x1B] {
        key(&mut seen, &mut start, 0x09)?;
        assert!(side(&seen).keyed);
        assert_eq!(key(&mut seen, &mut start, out)?, None);
        assert!(!side(&seen).keyed && seen.bar.start_text() == "in");
    }
    // Tab goes through its rows, on to the foot, and round to the list.
    for _ in 0..6 {
        key(&mut seen, &mut start, 0x09)?;
    }
    assert!(side(&seen).keyed && side(&seen).hot == Some(5));
    key(&mut seen, &mut start, 0x09)?;
    assert!(!side(&seen).keyed && seen.bar.start.as_ref().unwrap().keyed);
    // A letter is written, whatever row is lit.
    key(&mut seen, &mut start, 0x26)?;
    key(&mut seen, &mut start, 0x09)?;
    seen.bar.start_typed(&seen.painter, &mut start, u16::from(b'v'))?;
    assert!(seen.bar.start_text() == "inv" && !seen.bar.start.as_ref().unwrap().side.as_ref().unwrap().keyed);
    // Nothing typed, nothing beside.
    key(&mut seen, &mut start, 0x1B)?;
    assert!(seen.bar.start.as_ref().unwrap().side.is_none() && seen.bar.start.as_ref().unwrap().rest.is_none());
    Ok(())
}

#[test]
fn it_follows_the_pointer_only_where_it_rests() -> Result<()> {
    let mut start = start();
    let mut seen = found(tile(), 1.0, &mut start)?;
    let told = side(&seen).key;
    // Across another row to a row of what can be done: what is told of stays, and is what is chosen.
    let (over, open) = (found_at(&seen, 2), row_at(&seen, Do::Open));
    seen.bar.point(Some(over))?;
    assert!(seen.bar.start.as_ref().unwrap().rest.is_some() && side(&seen).key == told);
    seen.bar.point(Some(open))?;
    let menu = seen.bar.start.as_ref().unwrap();
    assert!(menu.rest.is_none() && menu.page.places[menu.page.chosen.unwrap()].key == told && side(&seen).hot == Some(0));
    // (What was left in the queue of a rest that was called off does nothing.)
    seen.bar.start_side(&seen.painter, &mut start)?;
    assert!(side(&seen).key == told && seen.bar.beneath(open.0, open.1) == Some(Hit::Found(Some(Pick::Do(Do::Open)))));
    // Rested on, it is told of; what both offer isn't painted again.
    seen.bar.point(Some(over))?;
    seen.bar.start_side(&seen.painter, &mut start)?;
    assert!(side(&seen).key != told);
    Ok(())
}

/// What can be done is the menu's of a right click, for each kind of thing; and it asks for the same.
#[test]
fn it_offers_what_the_menu_of_a_right_click_does() -> Result<()> {
    let mut start = start();
    let mut seen = found(tile(), 1.0, &mut start)?;
    for n in 0..seen.bar.start.as_ref().unwrap().page.places.len() {
        let what = side(&seen).what.clone();
        let theirs = seen.bar.start_asks(&seen.engine, &seen.painter, &start, &Default::default(), None, None)?.unwrap();
        assert_eq!(what, theirs, "{n}");
        let acts: Vec<Do> = seen.bar.acts().into_iter().filter_map(|act| if let crate::Act::Thing(what) = act.0 { Some(what) } else { None }).collect();
        let ours = offered(&seen);
        assert!(!ours.is_empty() && acts.iter().filter(|act| ours.contains(act)).eq(&ours), "{ours:?} of {acts:?}");
        seen.bar.menu_away()?;
        for row in ours {
            let ask = seen.bar.start_pick(&seen.painter, &mut start, Pick::Do(row))?;
            assert_eq!(ask, Some(asks(row, &what).unwrap_or(Ask::Keep(row, what.clone()))));
        }
        key(&mut seen, &mut start, 0x28)?;
        seen.bar.start_side(&seen.painter, &mut start)?;
    }
    Ok(())
}

#[test]
fn what_is_pinned_from_it_can_be_unpinned_and_the_light_stays() -> Result<()> {
    let mut start = start();
    let mut seen = found(tile(), 1.0, &mut start)?;
    key(&mut seen, &mut start, 0x28)?;
    seen.bar.start_side(&seen.painter, &mut start)?;
    let (told, app) = (side(&seen).key, side(&seen).what.clone());
    start.on_bar(&lumbak_core::state::State { pins: vec![app.clone()], ..Default::default() });
    seen.bar.start_pinned(&seen.painter, &mut start, &[app])?;
    assert!(offered(&seen).contains(&Do::UnpinStart) && offered(&seen).contains(&Do::UnpinBar) && side(&seen).key == told);
    let open = seen.bar.start.as_ref().unwrap();
    assert!(open.page.places[open.page.chosen.unwrap()].key == told);
    Ok(())
}

#[test]
fn in_every_language_the_keys_fit_after_the_words() -> Result<()> {
    for scale in [1.0, 1.25, 1.5] {
        let mut start = start();
        let seen = found(tile(), scale, &mut start)?;
        for words in ["Run as administrator", "Ejecutar como administrador", "Executar como administrador"] {
            assert!(!seen.bar.caps(Do::Elevate, words, side(&seen).rows[0].at.w)?.is_empty(), "{words} at {scale}");
        }
    }
    Ok(())
}

/// Asked for, they are the four with a word each and the way back, whole in the foot in every language; and who the user is comes back after.
#[test]
fn the_ways_of_leaving_have_their_room() -> Result<()> {
    for (spoken, ..) in crate::lang::measured() {
        crate::lang::choose(spoken);
        for menu in [StartMenu::Tile, StartMenu::Pill] {
            let mut start = start();
            start.user = "Somebody".into();
            let mut seen = found(Settings { start_menu: menu, ..Settings::default() }, 1.0, &mut start)?;
            let doors = |seen: &Seen| seen.bar.start.as_ref().unwrap().doors.clone();
            seen.bar.start_pick(&seen.painter, &mut start, Pick::Leaving)?;
            let (all, wide) = (doors(&seen), seen.bar.start.as_ref().unwrap().at.w);
            assert_eq!(all.iter().filter(|d| matches!(d.1, Pick::Power(_))).count(), 4);
            assert!(all.iter().all(|d| d.1 != Pick::Account && d.0.x >= 0.0 && d.0.x + d.0.w <= wide), "{spoken:?} {menu:?}: {:?} of {wide}", all.iter().map(|d| (d.0.x, d.0.w)).collect::<Vec<_>>());
            for (word, action) in [("Sign out", power::Action::SignOut), ("Shut down", power::Action::ShutDown)] {
                let at = all.iter().find(|d| d.1 == Pick::Power(action)).unwrap().0;
                let what = crate::say(word, match action { power::Action::SignOut => "Cerrar sesión", _ => "Apagar" });
                assert!(crate::lang::fits(what, seen.bar.dim.measure(what)?.0, at.w), "{spoken:?} {menu:?}: {what}");
            }
            seen.bar.start_pick(&seen.painter, &mut start, Pick::Leaving)?;
            assert!(doors(&seen).iter().any(|d| d.1 == Pick::Account));
        }
    }
    Ok(())
}

#[test]
fn it_leaves_no_big_icon_behind() -> Result<()> {
    let mut start = start();
    let seen = found(tile(), 1.0, &mut start)?;
    start.pins = vec![(Seen::app(0), "Internet Reader".into())];
    assert!(start.icons.have.keys().any(|key| key.1 == 48));
    drop(seen);
    start.rest();
    assert!(start.icons.have.keys().all(|key| key.1 != 48));
    Ok(())
}

/// The main pill's menu as it comes is narrow, and in blocks it is as wide as the other. At every edge all of it is in the glass.
#[test]
fn at_every_edge_and_scale_it_is_inside_or_isnt_there() -> Result<()> {
    for menu in [StartMenu::Tile, StartMenu::Pill] {
        for look in [Look::Islands, Look::Base] {
            for (position, scale) in [(Edge::Bottom, 1.0), (Edge::Top, 1.25), (Edge::Left, 1.5), (Edge::Right, 1.0)] {
                let mut start = start();
                let seen = found(Settings { look, position, start_menu: menu, ..Settings::default() }, scale, &mut start)?;
                let (open, glass) = (seen.bar.start.as_ref().unwrap(), seen.bar.start_at().unwrap());
                assert_eq!(open.side.is_some(), menu == StartMenu::Tile, "{menu:?} {look:?} {position:?}");
                let Some(side) = &open.side else { continue };
                assert!(open.edge + side.at.x + side.at.w <= glass.w && open.top + side.at.h <= glass.h);
                assert!(side.rows.iter().all(|row| row.at.y + row.at.h <= side.at.h && row.at.x + row.at.w <= side.at.w));
            }
        }
    }
    Ok(())
}

/// For somebody to look at (`LUMBAK_SHOTS`): each kind of thing, with the pointer and with the keys, and at each scale.
#[test]
fn what_it_looks_like() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    let wide = |columns| {
        let mut menu = blocks::Menu::of(blocks::Style::Work.laid(), blocks::COLUMNS);
        menu.columns = columns;
        menu
    };
    let tile = tile();
    let shots = [
        ("islands", tile.clone(), 1.0),
        ("base", Settings { look: Look::Base, ..tile.clone() }, 1.25),
        ("middle-top", Settings { start_place: StartPlace::Middle, position: Edge::Top, ..tile.clone() }, 1.5),
        ("left", Settings { position: Edge::Left, ..tile.clone() }, 1.0),
        ("pill-blocks", Settings { start_menu: StartMenu::Pill, start_blocks: wide(12), ..tile.clone() }, 1.0),
        ("wide", Settings { start_blocks: wide(18), start_place: StartPlace::Middle, ..tile }, 1.0),
    ];
    for (name, chosen, scale) in shots {
        let mut start = start();
        let mut seen = found(chosen, scale, &mut start)?;
        let look = |seen: &mut Seen, start: &mut Start, what: &str| -> Result<()> {
            std::thread::sleep(std::time::Duration::from_millis(500));
            seen.bar.start_icons(&seen.painter, start)?;
            looked_at(seen, &format!("side-{name}-{what}"))
        };
        look(&mut seen, &mut start, "app")?;
        key(&mut seen, &mut start, 0x23)?;
        seen.bar.start_side(&seen.painter, &mut start)?;
        key(&mut seen, &mut start, 0x27)?;
        key(&mut seen, &mut start, 0x28)?;
        look(&mut seen, &mut start, "file")?;
        if name != "islands" {
            continue;
        }
        seen.bar.start_pick(&seen.painter, &mut start, Pick::Do(Do::CopyPath))?;
        look(&mut seen, &mut start, "copied")?;
        for n in 1..4 {
            key(&mut seen, &mut start, 0x25)?;
            key(&mut seen, &mut start, 0x26)?;
            seen.bar.start_side(&seen.painter, &mut start)?;
            look(&mut seen, &mut start, &format!("up-{n}"))?;
        }
        "zz".encode_utf16().try_for_each(|unit| seen.bar.start_typed(&seen.painter, &mut start, unit))?;
        seen.bar.start_side(&seen.painter, &mut start)?;
        look(&mut seen, &mut start, "nothing")?;
    }
    Ok(())
}
