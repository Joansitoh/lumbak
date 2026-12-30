use super::*;

const ROOM: Room = Room { wide: 576.0, columns: 6, cell: (96.0, 88.0), row: 44.0, label: 32.0, round: 14.0, high: 352.0 };

/// Eight pins, and none of the most used.
const PINS: [Range<usize>; 2] = [0..8, 8..8];

/// What an arrow goes to from there, with eight pins and three apps.
fn from(key: Key, way: Way) -> Option<Key> {
    let (places, _) = ROOM.home(PINS, 3);
    let at = places.iter().position(|p| p.key == key);
    toward(&places, at, way).map(|i| places[i].key)
}

#[test]
fn the_pins_come_first_and_all_the_apps_under_them() {
    let (places, long) = ROOM.home(PINS, 3);
    let keys: Vec<Key> = places.iter().map(|p| p.key).collect();
    assert!(keys[0] == Key::Pinned && keys[1] == Key::Pin(0) && keys[9] == Key::All && keys[10] == Key::Thing(0));
    assert_eq!(long, 32.0 + 2.0 * 88.0 + 32.0 + 3.0 * 44.0);
    assert!(places.windows(2).all(|p| p[1].at.y > p[0].at.y || p[1].at.x > p[0].at.x));
}

#[test]
fn in_the_pill_the_pins_are_one_line() {
    let (places, long) = Room { wide: 412.0, columns: 5, cell: (82.0, 88.0), ..ROOM }.row(PINS);
    assert_eq!((places.len(), long), (5, 88.0));
    assert_eq!(places[4], Place { key: Key::Pin(4), at: Shape { x: 328.0, y: 0.0, w: 82.0, h: 88.0, r: 14.0 } });
}

#[test]
fn what_is_left_out_leaves_no_hole() {
    // The most used under the pins, with words of their own; and alone, at the top.
    let (places, long) = ROOM.home([0..8, 8..11], 3);
    assert!(places[9].key == Key::Used && places[9].at.y == 208.0 && places[10].key == Key::Pin(8) && places[10].at.x == 0.0);
    assert_eq!(long, 208.0 + 32.0 + 88.0 + 32.0 + 3.0 * 44.0);
    let (places, _) = ROOM.home([0..0, 8..11], 3);
    assert!(places[0].key == Key::Used && places[0].at.y == 0.0 && places[1].key == Key::Pin(8));
    // And in the pill, where the room for them is made by the same count (`make_room`).
    assert_eq!(ROOM.row([0..8, 8..11]).1, 88.0 + 32.0 + 88.0);
    assert_eq!(ROOM.row([0..0, 8..11]).1, 32.0 + 88.0);
    assert_eq!(ROOM.row([0..0, 8..8]), (Vec::new(), 0.0));
}

#[test]
fn every_mark_fits_its_square_and_no_two_are_alike() {
    for scale in [1.0, 1.25, 1.5, 2.0, 3.0] {
        let side = (GLYPH * scale).round();
        let marks = StartIcon::ALL.map(|(icon, _)| mark(icon, 0.0, 0.0, side, scale));
        // (The last is the user's own picture: until it is here, the first stands for it.)
        let marks = &marks[..marks.len() - 1];
        for (n, boxes) in marks.iter().enumerate() {
            // (lumbak's own is on a tile as big as an app's icon, around the square.)
            let out = if StartIcon::ALL[n].0 == StartIcon::Lumbak { (((ICON - GLYPH) * scale).round() / 2.0).ceil() } else { 0.0 };
            assert!(boxes.iter().all(|(s, _)| s.x >= -out && s.y >= -out && s.w >= 1.0 && s.x + s.w <= side + out && s.y + s.h <= side + out), "{n} at {scale}: {boxes:?}");
            assert!(marks[..n].iter().all(|other| other != boxes), "{n} at {scale}");
        }
    }
}

#[test]
fn tab_goes_through_the_foot_and_back_to_the_list() {
    let round = |back| std::iter::successors(Some(tab(None, 3, back)), |at| at.map(|_| tab(*at, 3, back))).collect::<Vec<_>>();
    assert_eq!(round(false), [Some(0), Some(1), Some(2), None]);
    assert_eq!(round(true), [Some(2), Some(1), Some(0), None]);
    assert_eq!((tab(None, 0, false), tab(None, 0, true)), (None, None));
}

#[test]
fn without_pins_or_apps_nothing_is_said_of_them() {
    assert_eq!(ROOM.home([0..0, 0..0], 1).0[0].key, Key::All);
    assert!(ROOM.home([0..2, 2..2], 0).0.iter().all(|p| p.key != Key::All));
    assert!(ROOM.home([0..0, 0..0], 0).0.is_empty());
}

#[test]
fn rows_go_side_by_side_where_one_would_be_too_long() {
    let wide = Room { wide: 1072.0, columns: 9, ..ROOM };
    let (places, long) = wide.home([0..0, 0..0], 3);
    assert_eq!((places[1].at.w, places[2].at.x, places[2].at.y, places[3].at.y, long), (536.0, 536.0, 32.0, 76.0, 32.0 + 2.0 * 44.0));
    // What is found goes down first, as in a narrow one, and then down the next column.
    let found: Vec<usize> = (0..wide.most()).collect();
    let (places, long) = wide.results(&found, true);
    assert_eq!((places.len(), places[7].at.x, places[8].at.x, places[8].at.y, long), (16, 0.0, 536.0, 0.0, 352.0));
    assert_eq!(toward(&places, Some(1), Way::Down), Some(2));
    assert_eq!(toward(&places, Some(1), Way::Right), Some(9));
    assert_eq!(ROOM.most(), 8);
}

#[test]
fn nothing_found_is_told_from_not_read_yet() {
    assert_eq!(ROOM.results(&[], true).0[0].key, Key::Nothing);
    assert_eq!(ROOM.results(&[], false).0[0].key, Key::Reading);
    assert_eq!(ROOM.results(&[7, 2], true).0[1], Place { key: Key::Thing(2), at: Shape { x: 0.0, y: 44.0, w: 576.0, h: 44.0, r: 14.0 } });
}

#[test]
fn the_arrows_go_along_the_grid_and_down_to_the_list() {
    assert_eq!(from(Key::Pin(0), Way::Right), Some(Key::Pin(1)));
    assert_eq!(from(Key::Pin(1), Way::Down), Some(Key::Pin(7)));
    assert_eq!(from(Key::Pin(7), Way::Down), Some(Key::Thing(0)));
    assert_eq!(from(Key::Thing(0), Way::Down), Some(Key::Thing(1)));
    assert_eq!(from(Key::Thing(1), Way::Up), Some(Key::Thing(0)));
    // From the middle of the list to the nearest pin of the last line.
    assert_eq!(from(Key::Thing(0), Way::Up), Some(Key::Pin(7)));
}

#[test]
fn at_an_end_the_arrows_stay() {
    assert_eq!(from(Key::Pin(5), Way::Right), None);
    assert_eq!(from(Key::Pin(6), Way::Left), None);
    assert_eq!(from(Key::Pin(3), Way::Up), None);
    assert_eq!(from(Key::Thing(2), Way::Down), None);
}

#[test]
fn with_none_chosen_down_is_the_first() {
    let (places, _) = ROOM.home(PINS, 3);
    assert_eq!(toward(&places, None, Way::Down), Some(1));
    assert_eq!(toward(&places, None, Way::Up), None);
    assert_eq!(toward(&ROOM.results(&[], true).0, None, Way::Down), None);
}

#[test]
fn the_strip_moves_only_as_much_as_it_must() {
    let row = |y| Shape { x: 0.0, y, w: 576.0, h: 44.0, r: 14.0 };
    assert_eq!(shows(row(100.0), 50.0, &ROOM, false), 50.0); // it shows already
    assert_eq!(shows(row(400.0), 0.0, &ROOM, false), 92.0); // its foot at the list's foot
    assert_eq!(shows(row(100.0), 300.0, &ROOM, false), 100.0); // its top at the list's top
    assert_eq!(shows(row(32.0), 300.0, &ROOM, true), 0.0); // the first: with the words over it
}
