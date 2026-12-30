use super::super::super::seen::Seen;
use super::*;
use lumbak_core::search::Item;
use lumbak_core::settings::Look;

const ROOM: Room = Room { wide: 246.0, columns: 1, cell: (0.0, 0.0), row: 38.0, label: 27.0, round: 3.0, high: 380.0 };
const NAMES: [&str; 30] = [
    "7-Zip File Manager", "Access", "Atlas", "Banco", "Bloc de notas", "Calculator", "Calendar", "Camera", "Character Map", "Command Prompt", "Control Panel", "Excel", "File Explorer", "Firefox",
    "Internet Information Services (IIS) Manager", "Maps", "Music", "Notepad", "Outlook", "Paint", "Photos", "PowerPoint", "Recorder", "Snipping Tool", "Steam", "Sticky Notes", "Terminal", "Weather", "Word", "Xbox",
];

fn key(n: usize) -> String {
    format!(r"C:\Made up\s{n}.exe")
}

/// Start of a made-up user, with those apps read, `pins` of them pinned and six others used.
fn start(pins: usize, scale: f32) -> Start {
    let mut start = Start::new(PathBuf::new(), [|| {}, || {}], false);
    let item = |n: usize, name: &str| Item { name: name.into(), key: key(n), target: String::new(), folder: if n % 5 == 2 { "Made-up tools" } else if n % 7 == 3 { "Games" } else { "" }.into(), ..Default::default() };
    let page = |name: &str, id: &str| Item { key: format!("page:{id}"), sign: Some('\u{E7F4}'), ..item(0, name) };
    start.index = Index::new(NAMES.iter().enumerate().map(|(n, name)| item(n, name)).chain([page("Calibrate the display", "display"), page("Camera privacy", "camera")]).collect());
    start.stamp = Some(Default::default());
    start.reading = true;
    start.user = "Somebody Else".into();
    for (n, side) in (0..NAMES.len()).flat_map(|n| ICONS.map(|side| (n, (side * scale).round() as u32))) {
        let [r, g, b] = [[46, 125, 214], [232, 98, 44], [53, 168, 83], [232, 181, 42], [138, 80, 200]][n * 7 % 5];
        let of = |i: u32| if (i % side).abs_diff(side / 2).max((i / side).abs_diff(side / 2)) < side * 2 / 5 { [b, g, r, 255] } else { [0; 4] };
        // (Every fourth has none.)
        start.icons.have.insert((key(n), side, false), (n % 4 != 3).then(|| Icon { w: side, h: side, bgra: (0..side * side).flat_map(of).collect() }));
    }
    start.pins = (0..pins).map(|n| (key(n), NAMES[n].into())).collect();
    (18..24).for_each(|n| start.started.add("", &key(n)));
    start
}

fn open(hangs: bool, scale: f32, pins: usize) -> Result<(Seen, Start)> {
    open_in(Look::Windows7, hangs, scale, pins)
}

fn open_in(look: Look, hangs: bool, scale: f32, pins: usize) -> Result<(Seen, Start)> {
    let (mut seen, mut start) = (Seen::new(look, hangs, scale)?, start(pins, scale));
    (seen.bar.chosen.icons_in_start, seen.bar.chosen.start_used) = (false, true);
    let keys: Vec<String> = start.pins.iter().map(|p| p.0.clone()).collect();
    let Seen { bar, engine, painter, .. } = &mut seen;
    bar.start(engine, painter, &mut start, &keys)?;
    Ok((seen, start))
}

fn write(seen: &mut Seen, start: &mut Start, what: &str) -> Result<()> {
    what.encode_utf16().try_for_each(|unit| seen.bar.start_typed(&seen.painter, start, unit))
}

/// The middle of that, on the screen.
fn middle(seen: &Seen, of: impl Fn(&Seven) -> Shape) -> Option<(f32, f32)> {
    let seven = seen.bar.seven.as_ref()?;
    let at = of(seven);
    Some((seven.at.x + at.x + at.w / 2.0, seven.at.y + at.y + at.h / 2.0))
}

/// A click there does that.
fn click(seen: &mut Seen, start: &mut Start, of: impl Fn(&Seven) -> Shape) -> Result<Option<Ask>> {
    let at = middle(seen, of);
    seen.bar.point(at)?;
    match at.and_then(|(x, y)| seen.bar.hit(x, y)) {
        Some(Hit::Found(Some(pick))) => seen.bar.start_pick(&seen.painter, start, pick),
        _ => panic!("nothing of Start there"),
    }
}

fn keys(places: &[Place]) -> Vec<Key> {
    places.iter().map(|p| p.key).collect()
}

#[test]
fn the_most_used_stand_under_the_pins_after_a_line() {
    let (places, long) = homed(&ROOM, 9.0, 2, &[7, 4]);
    assert_eq!(keys(&places), [Key::Pin(0), Key::Pin(1), Key::Used, Key::Often(7), Key::Often(4)]);
    assert_eq!((places[3].at.y, long), (76.0 + 9.0, 4.0 * 38.0 + 9.0));
    assert_eq!(keys(&homed(&ROOM, 9.0, 1, &[]).0), [Key::Pin(0)]);
    assert_eq!(keys(&homed(&ROOM, 9.0, 0, &[3]).0), [Key::Often(3)]);
}

#[test]
fn as_many_of_the_most_used_as_fit_whole() {
    assert_eq!([0, 4, 10, 12].map(|pins| room_for(380.0, 38.0, 9.0, pins)), [10, 5, 0, 0]);
    assert_eq!([rows(3, 10, 20), rows(12, 10, 20), rows(30, 10, 20), rows(3, 10, 5)], [10, 15, 20, 10]);
}

#[test]
fn what_is_found_is_in_two_groups_and_the_best_one_first() {
    let (places, long) = grouped(&ROOM, &[(5, Group::Settings), (1, Group::Programs), (6, Group::Settings)], true);
    assert_eq!(keys(&places), [heading(2, Group::Settings), Key::Thing(5), Key::Thing(6), heading(1, Group::Programs), Key::Thing(1)]);
    assert_eq!(long, 2.0 * 27.0 + 3.0 * 38.0);
    assert_eq!(keys(&grouped(&ROOM, &[], true).0), [Key::Nothing]);
    assert_eq!(keys(&grouped(&ROOM, &[], false).0), [Key::Reading]);
}

#[test]
fn the_folders_are_after_the_programs_and_an_open_one_has_its_own_further_in() {
    let folders = ["", "Tools", "Games", "", "tools"];
    assert_eq!(keys(&shelved(&ROOM, 16.0, &folders, &[]).0), [Key::Thing(0), Key::Thing(3), Key::Folder(2), Key::Folder(1)]);
    let (places, long) = shelved(&ROOM, 16.0, &folders, &["Games".into()]);
    assert_eq!(keys(&places), [Key::Thing(0), Key::Thing(3), Key::Folder(2), Key::Thing(2), Key::Folder(1)]);
    assert_eq!((places[3].at.x - places[2].at.x, places[3].at.y, long), (16.0, 3.0 * 38.0, 5.0 * 38.0));
}

#[test]
fn a_click_on_a_folder_opens_it_where_it_is_and_another_closes_it() -> Result<()> {
    let (mut seen, mut start) = open(false, 1.0, 4)?;
    click(&mut seen, &mut start, |seven| seven.turn)?;
    // At the end of all: what is in it comes into sight.
    seen.bar.start_wheel(&seen.painter, &mut start, (100.0, 300.0), -20.0)?;
    let last = |seven: &Seven| seven.list.places.iter().rposition(|p| matches!(p.key, Key::Folder(_))).unwrap_or(0);
    let folder = move |seven: &Seven| {
        let i = last(seven);
        let at = seven.list.places[i].at;
        Shape { x: seven.list.x + at.x, y: seven.list.height(i) - at.h / 2.0, ..at }
    };
    let many = |seen: &Seen| seen.bar.seven.as_ref().map_or(0, |seven| seven.list.places.len());
    let shut = many(&seen);
    assert_eq!(click(&mut seen, &mut start, folder)?, None);
    assert_eq!(many(&seen), shut + 6);
    assert!(seen.bar.seven.as_ref().is_some_and(|seven| seven.list.end() > 0.0 && seven.list.roll.to() == seven.list.end()));
    seen.seen("start7-folder")?;
    click(&mut seen, &mut start, folder)?;
    assert_eq!(many(&seen), shut);
    Ok(())
}

#[test]
fn a_line_between_two_links_moves_those_under_it() {
    assert_eq!([0, 3, 4, 5, 8].map(middle_of), [60.0, 165.0, 203.0, 241.0, 346.0]);
}

fn middle_of(i: usize) -> f32 {
    super::middle(i, SEVEN.splits)
}

#[test]
fn it_opens_over_the_orb_and_a_click_on_a_program_starts_it() -> Result<()> {
    let (mut seen, mut start) = open(false, 1.0, 4)?;
    let at = seen.bar.start_at().ok_or_else(windows::core::Error::empty)?;
    assert_eq!((at.x, at.y + at.h, at.h), (0.0, 600.0, 476.0));
    assert!(at.w >= SEVEN.wide);
    let row = |i: usize| move |seven: &Seven| { let p = seven.home.places[i].at; Shape { x: seven.home.x + p.x, y: seven.home.y + p.y, ..p } };
    assert_eq!(click(&mut seen, &mut start, row(1))?, Some(Ask::Start(key(1))));
    seen.seen("start7")?;
    // (The line between the pins and the others is nothing to click on.)
    assert_eq!(click(&mut seen, &mut start, row(5))?, Some(Ask::Start(key(23)))); // (the last one started)
    Ok(())
}

#[test]
fn the_links_and_the_button_say_what_they_open() -> Result<()> {
    let (mut seen, mut start) = open(false, 1.0, 7)?;
    for (i, link) in SEVEN.links.iter().enumerate() {
        assert_eq!(click(&mut seen, &mut start, |seven| seven.links[i])?, Some(Ask::Open(link.1)));
    }
    seen.seen("start7-link")?;
    assert_eq!(click(&mut seen, &mut start, |seven| seven.doors[0])?, Some(Ask::Power(power::Action::ShutDown)));
    assert_eq!(click(&mut seen, &mut start, |seven| seven.doors[1])?, None);
    let way = |i: usize| move |seven: &Seven| seven.ways.as_ref().map_or(seven.at, |ways| { let at = ways.way(i); Shape { x: ways.at.x + at.x, y: ways.at.y + at.y, ..at } });
    assert_eq!(click(&mut seen, &mut start, way(1))?, Some(Ask::Power(power::Action::Lock)));
    seen.seen("start7-ways")?;
    // Anywhere else they go, and nothing else is done.
    assert_eq!(click(&mut seen, &mut start, |seven| seven.links[2])?, None);
    assert!(seen.bar.seven.as_ref().is_some_and(|seven| seven.ways.is_none()));
    Ok(())
}

#[test]
fn all_the_programs_take_the_pane_and_esc_goes_back_and_then_out() -> Result<()> {
    const ESC: usize = 0x1B;
    let (mut seen, mut start) = open(false, 1.25, 7)?;
    assert!(seen.bar.seven.as_ref().is_some_and(|seven| seven.at.y + seven.framed.y >= 0.0), "all of the picture is on the screen");
    click(&mut seen, &mut start, |seven| seven.turn)?;
    seen.seen("start7-all")?;
    seen.bar.start_wheel(&seen.painter, &mut start, (100.0, 300.0), -20.0)?;
    assert!(seen.bar.seven.as_ref().is_some_and(|seven| seven.all && seven.list.roll.to() == seven.list.end() && seven.list.end() > 0.0));
    seen.seen("start7-all-end")?;
    assert_eq!(seen.bar.start_key(&seen.painter, &mut start, ESC)?, None);
    assert!(seen.bar.seven.as_ref().is_some_and(|seven| !seven.all));
    assert_eq!(seen.bar.start_key(&seen.painter, &mut start, ESC)?, Some(Ask::Close));
    Ok(())
}

#[test]
fn what_is_typed_takes_the_menu_and_enter_starts_the_best() -> Result<()> {
    let (mut seen, mut start) = open(false, 1.0, 7)?;
    let wide = |seen: &Seen| seen.bar.seven.as_ref().map(|seven| seven.pane[1].to().w);
    let before = wide(&seen);
    write(&mut seen, &mut start, "ca")?;
    seen.seen("start7-found")?;
    assert!(wide(&seen) > before);
    assert!(matches!(seen.bar.start_key(&seen.painter, &mut start, 0x0D)?, Some(Ask::Start(key)) if start.index.find(&key).is_some_and(|i| start.entry(i).name.starts_with("Ca"))));
    write(&mut seen, &mut start, "zzz")?;
    seen.seen("start7-nothing")?;
    assert_eq!(seen.bar.start_key(&seen.painter, &mut start, 0x0D)?, None);
    // The cross empties the box, and all is as it was.
    assert_eq!(click(&mut seen, &mut start, |seven| seven.cross())?, None);
    assert_eq!((wide(&seen), seen.bar.start_text()), (before, ""));
    seen.seen("start7-back")?;
    Ok(())
}

#[test]
fn the_arrows_go_down_the_programs_and_across_to_the_links() -> Result<()> {
    let (mut seen, mut start) = open(false, 1.0, 2)?;
    let mut go = |key: usize| -> Result<Option<Spot>> {
        seen.bar.start_key(&seen.painter, &mut start, key)?;
        Ok(seen.bar.seven.as_ref().and_then(|seven| seven.on))
    };
    let [left, up, right, down] = [0x25, 0x26, 0x27, 0x28];
    assert_eq!((go(down)?, go(down)?, go(down)?), (Some(Spot::App(0)), Some(Spot::App(1)), Some(Spot::App(3))));
    assert_eq!((go(0x23)?, go(down)?, go(up)?), (Some(Spot::App(8)), Some(Spot::Turn), Some(Spot::App(8))));
    assert_eq!((go(0x24)?, go(right)?, go(down)?, go(left)?), (Some(Spot::App(0)), Some(Spot::Link(0)), Some(Spot::Link(1)), Some(Spot::App(3))));
    Ok(())
}

#[test]
fn unpinned_the_rest_closes_in_and_the_menu_stays() -> Result<()> {
    let (mut seen, mut start) = open(false, 1.0, 4)?;
    let at = seen.bar.start_at();
    seen.bar.start_pinned(&seen.painter, &mut start, &[key(0), key(2)])?;
    seen.seen("start7-unpinned")?;
    let seven = seen.bar.seven.as_ref().ok_or_else(windows::core::Error::empty)?;
    assert_eq!(keys(&seven.home.places)[..3], [Key::Pin(0), Key::Pin(1), Key::Used]);
    assert!(seen.bar.start_at() == at);
    Ok(())
}

#[test]
fn under_a_bar_at_the_top_the_picture_is_in_it() -> Result<()> {
    let (seen, _) = open(true, 1.0, 4)?;
    assert!(seen.bar.seven.as_ref().is_some_and(|seven| seven.framed.y > 0.0 && seven.at.y == 40.0));
    seen.seen("start7-top")?;
    Ok(())
}

/// Windows Vista's: the pane stays as it is beside what is typed, with the links there; and its three buttons.
#[test]
fn vistas_keeps_its_links_and_has_a_button_for_each_thing() -> Result<()> {
    let (mut seen, mut start) = open_in(Look::WindowsVista, false, 1.0, 5)?;
    let at = seen.bar.start_at().ok_or_else(windows::core::Error::empty)?;
    assert_eq!((at.x, at.y + at.h, at.w, at.h), (0.0, 610.0, 405.0, 542.0));
    seen.seen("vista-start")?;
    for (i, link) in VISTA.links.iter().enumerate() {
        assert_eq!(click(&mut seen, &mut start, |seven| seven.links[i])?, Some(Ask::Open(link.1)));
    }
    seen.seen("vista-start-link")?;
    for (door, does) in [(0, power::Action::Sleep), (2, power::Action::Lock)] {
        assert_eq!(click(&mut seen, &mut start, |seven| seven.doors[door])?, Some(Ask::Power(does)));
    }
    click(&mut seen, &mut start, |seven| seven.doors[1])?;
    seen.seen("vista-start-ways")?;
    click(&mut seen, &mut start, |seven| seven.links[0])?;
    click(&mut seen, &mut start, |seven| seven.turn)?;
    seen.seen("vista-start-all")?;
    let wide = |seen: &Seen| seen.bar.seven.as_ref().map(|seven| seven.pane[1].to().w);
    let before = wide(&seen);
    write(&mut seen, &mut start, "ca")?;
    seen.seen("vista-start-found")?;
    assert_eq!((wide(&seen), click(&mut seen, &mut start, |seven| seven.links[1])?), (before, Some(Ask::Open(DOCUMENTS.1))));
    Ok(())
}

#[test]
fn it_goes_with_all_it_has() -> Result<()> {
    let (mut seen, _) = open(false, 1.0, 4)?;
    seen.bar.open(None)?;
    assert!(!seen.bar.starting());
    Ok(())
}
