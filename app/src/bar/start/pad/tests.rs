use super::super::super::looks::mac::tests::{NAMES, icon, made};
use super::super::super::seen::{Seen, looked_at};
use super::*;
use lumbak_core::mac::Strip;

const ALL: usize = 60;

/// It open over a Dock, with sixty apps and the first nine pinned, two of them in a folder.
fn open() -> Result<(Seen, Start)> {
    let mut t = made(&Settings::default(), Strip::Dock, 1.0, false)?;
    let mut icons = Icons::new();
    for (n, side) in (0..ALL).flat_map(|n| (16..64).map(move |side| (n, side))) {
        icons.have.extend([true, false].map(|worn| ((Seen::app(n + 10), side, worn), Some(icon(side, n)))));
    }
    let mut start = Start::of_these((0..ALL).map(|n| (Seen::app(n + 10), if n < 9 { NAMES[n].into() } else { format!("{} {n}", NAMES[n % 9]) })), icons);
    let folder = folders::Folder { id: 7, name: "Made up".into(), sign: None, apps: vec![Seen::app(12), Seen::app(13)] };
    let mut pins: Vec<String> = (0..9).map(|n| Seen::app(n + 10)).collect();
    pins.splice(2..4, [folder.key()]);
    start.folding.all = vec![folder];
    t.bar.start(&t.engine, &t.painter, &mut start, &pins)?;
    Ok((t, start))
}

fn pad(t: &Seen) -> &Pad {
    t.bar.pad.as_ref().expect("it is open")
}

fn middle(t: &Seen, i: usize) -> (f32, f32) {
    let at = t.bar.pad_place(Some(Spot::Thing(i))).expect("it is there").1;
    (at.x + at.w / 2.0, at.y + at.h / 2.0)
}

#[test]
fn a_group_shows_its_first_ones_till_the_rest_is_asked_for() {
    let cut = Cut { wide: 590.0, columns: COLUMNS, side: 20.0, cell: (110.0, 100.0), named: 34.0, into: 4.0, under: 20.0, round: 0.0 };
    let some = |n: usize| (0..n).map(Key::Thing).collect::<Vec<_>>();
    let shelves = [(Shelf::Pins, some(7)), (Shelf::Rest, some(12)), (Shelf::Tools, some(3))];
    let tops = |open: &[Shelf]| {
        let (places, long) = cut.lay(&shelves, open);
        let heads: Vec<_> = places.iter().filter_map(|p| if let Key::Shelf(_, more) = p.key { Some((p.at.y, more)) } else { None }).collect();
        (places.len() - heads.len(), heads, long)
    };
    assert_eq!(tops(&[]), (5 + 10 + 3, vec![(0.0, Some(true)), (150.0, Some(true)), (400.0, None)], 550.0));
    assert_eq!(tops(&[Shelf::Pins]), (7 + 10 + 3, vec![(0.0, Some(false)), (250.0, Some(true)), (500.0, None)], 650.0));
}

#[test]
fn each_app_is_in_one_group() {
    let apps = [("a.exe", "Tools of A"), (r"c:\windows\system32\b.exe", ""), ("c.exe", "Tools of A"), ("d.exe", "Alone"), (r"shell:AppsFolder\Microsoft.WindowsMade_up!App", ""), ("e.exe", "Tools of A"), ("f.exe", "")];
    let all = grouped(apps.iter().enumerate().map(|(i, one)| (i, one.0, one.1)), r"c:\windows\");
    let of = |all: &[usize]| all.iter().map(|i| Key::Thing(*i)).collect::<Vec<_>>();
    assert_eq!(all, [(Shelf::Rest, of(&[3, 6])), (Shelf::Folder(0), of(&[0, 2, 5])), (Shelf::Tools, of(&[1, 4]))]);
}

#[test]
fn it_is_in_the_middle_with_the_pins_first_and_what_is_clicked_stays() -> Result<()> {
    let (mut t, mut start) = open()?;
    let at = pad(&t).at;
    let dock = t.bar.shapes()[2];
    assert!((at.x + at.w / 2.0 - 720.0).abs() <= 1.0 && at.y > 30.0 && at.y + at.h < dock.y, "{at:?}");
    assert!(matches!((pad(&t).places[0].key, pad(&t).places[1].key), (Key::Shelf(Shelf::Pins, Some(true)), Key::Pin(0))));
    looked_at(&t, "pad")?;
    // The rest of the pins come under the first, and the words that ask for them are where they were.
    let more = Hit::Found(Some(Pick::Pad(Spot::More(0))));
    let there = (at.x + at.w - 40.0, at.y + pad(&t).head + 18.0);
    assert_eq!(t.bar.hit(there.0, there.1), Some(more));
    let before = pad(&t).places.len();
    t.bar.start_pick(&t.painter, &mut start, Pick::Pad(Spot::More(0)))?;
    assert_eq!((pad(&t).places.len(), t.bar.hit(there.0, there.1)), (before + 3, Some(more)));
    looked_at(&t, "pad-more")?;
    t.bar.start_pick(&t.painter, &mut start, Pick::Pad(Spot::More(0)))?;
    assert_eq!(pad(&t).places.len(), before);
    // It rolls no further than it goes; and only what is near is painted.
    t.bar.start_wheel(&t.painter, &mut start, (700.0, 400.0), 1.0)?;
    assert_eq!(pad(&t).roll.to(), 0.0);
    // All by name.
    t.bar.start_pick(&t.painter, &mut start, Pick::Pad(Spot::Every))?;
    assert!(pad(&t).places.len() == ALL && pad(&t).things.len() < ALL);
    looked_at(&t, "pad-every")?;
    t.bar.start_key(&t.painter, &mut start, 0x23)?;
    let pad = pad(&t);
    assert_eq!((pad.on, pad.roll.to()), (Some(ALL - 1), pad.long - pad.shown));
    Ok(())
}

#[test]
fn only_what_is_found_stays_and_the_dock_closes_it() -> Result<()> {
    let (mut t, mut start) = open()?;
    let before = pad(&t).places.len();
    for unit in "maps".encode_utf16() {
        t.bar.start_typed(&t.painter, &mut start, unit)?;
    }
    assert!(pad(&t).places.len() < 10 && pad(&t).on == Some(0));
    assert!(matches!(pad(&t).places[0].key, Key::Pin(_)), "a pin that is found is the same icon, which only goes to its place");
    looked_at(&t, "pad-found")?;
    assert!(matches!(t.bar.start_key(&t.painter, &mut start, 0x0D)?, Some(Ask::Start(_))));
    assert_eq!(t.bar.start_key(&t.painter, &mut start, 0x1B)?, None);
    assert_eq!(pad(&t).places.len(), before);
    assert_eq!(t.bar.start_key(&t.painter, &mut start, 0x1B)?, Some(Ask::Close));
    let (x, y) = middle(&t, 9);
    assert_eq!(t.bar.hit(x, y), Some(Hit::Found(Some(Pick::Pad(Spot::Thing(9))))));
    // Beside it there is nothing of it; and what opened it closes it.
    assert_eq!(t.bar.hit(5.0, 400.0), None);
    let dock = t.bar.shapes()[2];
    assert_eq!(t.bar.hit(dock.x + 20.0, dock.y + dock.h / 2.0), Some(Hit::Start));
    t.bar.open(None)?;
    assert!(t.bar.pad.is_none());
    Ok(())
}

/// From the magnifier: a field alone, that grows with what is found and is itself again without it.
#[test]
fn a_search_alone_is_as_high_as_what_it_finds() -> Result<()> {
    let (mut t, mut start) = open()?;
    t.bar.open(None)?;
    t.bar.seeks();
    t.bar.start(&t.engine, &t.painter, &mut start, &[])?;
    let at = pad(&t).at;
    assert!(t.bar.seeking() && pad(&t).places.is_empty() && at.h == pad(&t).head);
    assert_eq!(t.bar.hit(at.x + at.w - 10.0, at.y + 20.0), Some(Hit::Found(None)));
    looked_at(&t, "seek")?;
    for unit in "ma".encode_utf16() {
        t.bar.start_typed(&t.painter, &mut start, unit)?;
    }
    let high = pad(&t).at.h;
    assert!(high > at.h && pad(&t).on == Some(0) && pad(&t).places.iter().all(|p| matches!(p.key, Key::Thing(_))));
    looked_at(&t, "seek-found")?;
    assert!(matches!(t.bar.start_key(&t.painter, &mut start, 0x0D)?, Some(Ask::Start(_))));
    for unit in "zzz".encode_utf16() {
        t.bar.start_typed(&t.painter, &mut start, unit)?;
    }
    assert!(pad(&t).at.h > at.h && pad(&t).at.h < high);
    looked_at(&t, "seek-none")?;
    assert_eq!(t.bar.start_key(&t.painter, &mut start, 0x1B)?, None);
    assert_eq!(pad(&t).at, at);
    assert_eq!(t.bar.start_key(&t.painter, &mut start, 0x1B)?, Some(Ask::Close));
    // The next one is the apps' again.
    t.bar.open(None)?;
    t.bar.start(&t.engine, &t.painter, &mut start, &[])?;
    assert!(!t.bar.seeking());
    Ok(())
}

#[test]
fn a_folder_opens_over_it_and_a_pin_goes_where_it_is_let_go() -> Result<()> {
    let (mut t, mut start) = open()?;
    let Some(Ask::Keep(_, folder)) = t.bar.start_pick(&t.painter, &mut start, Pick::Pad(Spot::Thing(3)))? else { panic!("it asks for its folder") };
    start.turn(&folder, false);
    let pins = start.buttons();
    t.bar.start_pinned(&t.painter, &mut start, &pins)?;
    assert!(t.bar.start_card());
    looked_at(&t, "pad-folder")?;
    start.shut();
    let pins = start.buttons();
    t.bar.start_pinned(&t.painter, &mut start, &pins)?;
    let (from, to, was) = (middle(&t, 1), middle(&t, 5), start.buttons());
    assert!(t.bar.take_pin(&start, from.0, from.1));
    for part in 1..=8 {
        let k = part as f32 / 8.0;
        t.bar.drag_pin(&t.painter, &mut start, (from.0 + (to.0 + 40.0 - from.0) * k, from.1))?;
    }
    t.bar.drop_pin(&t.painter, &mut start)?.expect("it was dragged");
    assert_eq!(start.buttons().iter().position(|p| *p == was[0]), Some(4));
    Ok(())
}
