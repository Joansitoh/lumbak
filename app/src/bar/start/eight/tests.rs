use super::super::super::seen::{SIZE, Seen};
use super::*;
use lumbak_core::search::Item;
use lumbak_core::settings::Look;

const NAMES: [&str; 26] = [
    "7-Zip File Manager", "Access", "Águila", "Atlas", "Banco", "Bloc de notas", "Calculator", "Calendar", "Camera", "Character Map", "Command Prompt", "Control Panel", "Excel", "File Explorer",
    "Firefox", "Internet Information Services (IIS) Manager", "Maps", "Music", "Notepad", "Outlook", "Paint", "Photos", "PowerPoint", "Recorder", "Steam", "Word",
];

/// Start of a made-up user, with those apps read and `pins` of them pinned.
fn start(pins: usize) -> Start {
    let mut start = Start::new(PathBuf::new(), [|| {}, || {}], false);
    let item = |n: usize, name: &str| Item { name: name.into(), key: format!(r"C:\Made up\s{n}.exe"), target: String::new(), ..Default::default() };
    let page = Item { key: "page:display".into(), phrases: "resolution".into(), sign: Some('\u{E7F4}'), ..item(0, "Calibrate the display") };
    start.index = Index::new(NAMES.iter().enumerate().map(|(n, name)| item(n, name)).chain([page]).collect());
    start.stamp = Some(Default::default());
    start.reading = true;
    start.user = "Somebody Else".into();
    // Every third has no icon, and one in five a grey one.
    for (n, side) in (0..NAMES.len()).filter(|n| n % 3 != 2).flat_map(|n| [SMALL, PICTURE, SMALL * 1.5, PICTURE * 1.5].map(|side| (n, side as u32))) {
        let [r, g, b] = if n % 5 == 4 { [150; 3] } else { [[46, 125, 214], [232, 98, 44], [53, 168, 83], [232, 181, 42], [138, 80, 200]][n % 7 % 5] };
        let of = |i: u32| if (i % side).abs_diff(side / 2).max((i / side).abs_diff(side / 2)) < side * 2 / 5 { [b, g, r, 255] } else { [0; 4] };
        start.icons.have.insert((format!(r"C:\Made up\s{n}.exe"), side, false), Some(Icon { w: side, h: side, bgra: (0..side * side).flat_map(of).collect() }));
    }
    for (n, side) in (0..NAMES.len()).filter(|n| n % 3 == 2).flat_map(|n| [SMALL, PICTURE, SMALL * 1.5, PICTURE * 1.5].map(|side| (n, side as u32))) {
        start.icons.have.insert((format!(r"C:\Made up\s{n}.exe"), side, false), None);
    }
    start.pins = (0..pins).map(|n| (format!(r"C:\Made up\s{n}.exe"), NAMES[n].into())).collect();
    start
}

fn open(hangs: bool, scale: f32, pins: usize) -> Result<(Seen, Start)> {
    let (mut seen, mut start) = (Seen::new(Look::Windows81, hangs, scale)?, start(pins));
    seen.bar.chosen.icons_in_start = false;
    let keys: Vec<String> = start.pins.iter().map(|p| p.0.clone()).collect();
    let Seen { bar, engine, painter, .. } = &mut seen;
    bar.start(engine, painter, &mut start, &keys)?;
    Ok((seen, start))
}

fn keys(places: &[Place]) -> Vec<Key> {
    places.iter().map(|p| p.key).collect()
}

#[test]
fn tiles_go_down_and_then_across() {
    let (places, long) = tiled(|v| v, &[(1, 1); 5], 3);
    assert_eq!([places[2].at, places[3].at].map(|at| (at.x, at.y)), [(120.0, 3.0 + 320.0), (280.0, 3.0)]);
    assert_eq!(long, 120.0 + 310.0 + 120.0);
}

#[test]
fn each_letter_goes_once_over_its_apps() {
    let (places, _) = lettered(|v| v, ["7-Zip", "Águila", "Atlas", "Banco"].into_iter(), 9);
    assert_eq!(keys(&places), [Key::Letter(0), Key::Thing(0), Key::Letter(1), Key::Thing(1), Key::Thing(2), Key::Letter(3), Key::Thing(3)]);
}

#[test]
fn the_arrows_go_down_a_column_and_across_to_the_nearest_row() {
    // Two columns of four rows: a letter and its three, and then the other's, the last alone.
    let (places, _) = lettered(|v| v, ["Aa", "Ab", "Ac", "Ba"].into_iter(), 4);
    let go = |from: Key, way| places.iter().position(|p| p.key == from).and_then(|from| toward(&places, from, way)).map(|i| places[i].key);
    assert_eq!((go(Key::Thing(0), Way::Down), go(Key::Thing(2), Way::Down), go(Key::Thing(0), Way::Up)), (Some(Key::Thing(1)), Some(Key::Thing(3)), None));
    assert_eq!((go(Key::Thing(2), Way::Right), go(Key::Thing(3), Way::Left), go(Key::Thing(3), Way::Right)), (Some(Key::Thing(3)), Some(Key::Thing(0)), None));
}

#[test]
fn the_tiles_show_and_a_click_on_one_starts_it() -> Result<()> {
    let (mut seen, mut start) = open(false, 1.0, 14)?;
    seen.bar.eight_point(Some((200.0, 260.0)))?;
    seen.seen("start81")?;
    let Some(Hit::Found(Some(pick))) = seen.bar.hit_eight(200.0, 260.0) else { panic!("nothing under the first tile") };
    assert_eq!(pick, Pick::Eight(Spot::Tile(0)));
    // The right click has the bar's own menu, over the screen; what it offers is of that tile.
    let about = seen.bar.start_asks(&seen.engine, &seen.painter, &start, &Default::default(), Some(pick), Some((200.0, 260.0)))?;
    assert!(about.as_deref() == Some(&start.pins[0].0) && seen.bar.on_menu(200.0, 250.0));
    seen.seen("start81-menu")?;
    seen.bar.menu_away()?;
    assert!(matches!(seen.bar.start_pick(&seen.painter, &mut start, pick)?, Some(Ask::Start(key)) if key == start.pins[0].0));
    Ok(())
}

#[test]
fn the_wheel_and_the_arrows_bring_what_was_out_of_sight() -> Result<()> {
    let (mut seen, mut start) = open(false, 1.5, 26)?;
    let at = |seen: &Seen| seen.bar.eight.as_ref().map_or(0.0, |eight| eight.pins.roll.to());
    seen.bar.start_wheel(&seen.painter, &mut start, (300.0, 300.0), -2.0)?;
    assert_eq!(at(&seen), 480.0);
    seen.bar.start_key(&seen.painter, &mut start, 0x23)?;
    let eight = seen.bar.eight.as_ref().ok_or_else(windows::core::Error::empty)?;
    assert_eq!((eight.on, eight.pins.roll.to()), (Some(Spot::Tile(25)), eight.pins.end()));
    assert!(eight.pins.things.iter().any(|t| t.key == Key::Pin(25)) && eight.pins.things.len() < 26, "what shows is there, and what is far isn't");
    Ok(())
}

#[test]
fn the_arrow_goes_to_the_apps_and_esc_back_and_then_out() -> Result<()> {
    const ESC: usize = 0x1B;
    let (mut seen, mut start) = open(false, 1.0, 7)?;
    assert!(seen.bar.start_pick(&seen.painter, &mut start, Pick::Eight(Spot::Door(MORE)))?.is_none());
    seen.bar.start_key(&seen.painter, &mut start, 0x27)?;
    seen.seen("apps81")?;
    let on = seen.bar.eight_place(None).map(|at| at.0);
    assert_eq!(on, Some(Key::Thing(0)));
    assert!(seen.bar.start_key(&seen.painter, &mut start, ESC)?.is_none());
    assert!(matches!(seen.bar.start_key(&seen.painter, &mut start, ESC)?, Some(Ask::Close)));
    Ok(())
}

#[test]
fn typing_brings_the_search_and_enter_starts_the_best() -> Result<()> {
    let (mut seen, mut start) = open(false, 1.0, 7)?;
    for unit in "cal".encode_utf16() {
        seen.bar.start_typed(&seen.painter, &mut start, unit)?;
    }
    seen.seen("search81")?;
    assert_eq!(seen.bar.start_text(), "cal");
    let best = seen.bar.start_key(&seen.painter, &mut start, 0x0D)?;
    assert!(matches!(best, Some(Ask::Start(key)) if start.index.find(&key).is_some_and(|i| start.entry(i).name.starts_with("Cal"))));
    // A click beside it puts it away, and the tiles are there to be clicked again.
    let Some(Hit::Found(Some(beside))) = seen.bar.hit_eight(300.0, 300.0) else { panic!("nothing beside the search") };
    seen.bar.start_pick(&seen.painter, &mut start, beside)?;
    assert_eq!(seen.bar.start_text(), "");
    assert!(matches!(seen.bar.hit_eight(200.0, 260.0), Some(Hit::Found(Some(Pick::Eight(Spot::Tile(0)))))));
    Ok(())
}

#[test]
fn the_names_ways_open_under_it_and_only_ask() -> Result<()> {
    let (mut seen, mut start) = open(true, 1.5, 7)?;
    seen.bar.start_pick(&seen.painter, &mut start, Pick::Eight(Spot::Door(NAME)))?;
    seen.bar.start_key(&seen.painter, &mut start, 0x28)?;
    seen.seen("start81top")?;
    let ways = seen.bar.eight.as_ref().and_then(|eight| eight.ways.as_ref()).map(|ways| ways.at);
    assert!(ways.is_some_and(|at| at.x + at.w <= SIZE.0 as f32));
    assert!(matches!(seen.bar.start_key(&seen.painter, &mut start, 0x0D)?, Some(Ask::Account)));
    Ok(())
}
