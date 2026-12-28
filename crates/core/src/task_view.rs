//! The task view (Win+Tab): where each window's picture goes on its monitor, what each key asks of it, and which
//! virtual desktops there are. What is searched and chosen is `crate::choose`; the keys' own machine, `crate::keys`.
//!
//! It stays open with every key up and has the keyboard, as the Start menu has: so its keys come to its own window and
//! there is nothing to take from anybody, nor any release to miss.
use crate::switch::{Ask, Cell, even, rows};

// Logical px.
/// Over a picture: its icon and title. And what is around both, which is what the plate of the one chosen fills.
pub const NAME: f32 = 34.0;
pub const INSET: f32 = 10.0;
/// Between the cells.
const GAP: f32 = 18.0;
/// Around them all, inside their monitor.
pub const AIR: f32 = 40.0;
/// The desktops' strip on top.
pub const STRIP: f32 = 64.0;
/// The narrowest a cell is: its title has to say something.
const NARROW: f32 = 150.0;
/// The lowest a picture gets.
const LEAST: f32 = 24.0;

/// Where a window goes: its cell, and its picture in it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seat {
    pub cell: Cell,
    pub picture: Cell,
}

/// Where windows of these sizes go in `room`, all in px: rows of pictures as high as each other, each in its window's own
/// proportions and as big as they all fit, but never bigger than the window is.
pub fn lay(windows: &[(f32, f32)], room: Cell, scale: f32) -> Vec<Seat> {
    let [name, inset, mut gap, mut narrow] = [NAME, INSET, GAP, NARROW].map(|v| (v * scale).round());
    let around = (2.0 * inset, name + inset);
    // A window of no size still has its place.
    let own = |&(w, h): &(f32, f32)| (w.max(1.0), h.max(1.0));
    let picture = |of: &(f32, f32), high: f32| {
        let (w, h) = own(of);
        let by = (high / h).min((room.w - around.0).max(1.0) / w).min(1.0);
        ((w * by).round().max(1.0), (h * by).round().max(1.0))
    };
    let mut high = windows.iter().map(|w| own(w).1).fold(1.0, f32::max).min((room.h - around.1).max(1.0));
    let (sizes, lines) = loop {
        let sizes: Vec<(f32, f32)> = windows.iter().map(|w| picture(w, high)).collect();
        let widths: Vec<f32> = sizes.iter().map(|s| (s.0 + around.0).max(narrow)).collect();
        let tall = |row: &(usize, usize, f32)| sizes[row.0..row.1].iter().map(|s| s.1).fold(0.0, f32::max) + around.1;
        let deep = |rows: &[(usize, usize, f32)]| rows.iter().map(tall).sum::<f32>() + gap * (rows.len().max(1) - 1) as f32;
        // ponytail: past some hundred windows on a monitor the last rows go off its foot; one that scrolls if anybody has them.
        if deep(&rows(&widths, room.w, gap)) <= room.h || narrow <= LEAST * scale {
            // Evened, a low one may have come beside a high one.
            let mut lines = even(&widths, room.w, gap);
            if deep(&lines) > room.h {
                lines = rows(&widths, room.w, gap);
            }
            let lines: Vec<_> = lines.into_iter().map(|row| (row, tall(&row))).collect();
            break (sizes, lines);
        }
        // As low as they get, they stand closer instead.
        match high > LEAST * scale {
            true => high *= 0.97,
            false => (gap, narrow) = ((gap * 0.8).round(), (narrow * 0.8).round()),
        }
    };
    let deep = lines.iter().map(|l| l.1 + gap).sum::<f32>() - gap;
    let mut y = room.y + ((room.h - deep) / 2.0).max(0.0).round();
    let mut seats = Vec::with_capacity(windows.len());
    for ((from, to, wide), tall) in lines {
        let mut x = room.x + ((room.w - wide) / 2.0).round();
        for &(w, h) in &sizes[from..to] {
            let cell = Cell { x, y: y + ((tall - h - around.1) / 2.0).round(), w: (w + around.0).max(narrow), h: h + around.1 };
            seats.push(Seat { cell, picture: Cell { x: x + ((cell.w - w) / 2.0).round(), y: cell.y + name, w, h } });
            x += cell.w + gap;
        }
        y += tall + gap;
    }
    seats
}

/// What a key pressed with it open asks, `ctrl` and `shift` down or not; `typed`, there is something in the search.
pub fn key(vk: u32, ctrl: bool, shift: bool, typed: bool) -> Option<Ask> {
    Some(match vk {
        0x09 if ctrl => return None,
        0x09 if shift => Ask::Back,
        0x09 => Ask::Next,
        0x0D => Ask::Pick,
        // In a search it is a space.
        0x20 if !typed => Ask::Pick,
        0x1B => Ask::Cancel,
        0x25 => Ask::Left,
        0x26 => Ask::Up,
        0x27 => Ask::Right,
        0x28 => Ask::Down,
        0x08 => Ask::Erase,
        0x2E => Ask::Close,
        0x57 if ctrl => Ask::Close,
        _ => return None,
    })
}

/// And what a letter does. (Those of Ctrl with a key are controls.)
pub fn letter(c: char, typed: bool) -> Option<Ask> {
    (!c.is_control() && (typed || !c.is_whitespace())).then_some(Ask::Type(c))
}

// ---- The virtual desktops, as Windows keeps them

/// A desktop's own number.
pub type Id = [u8; 16];

/// As many as are read, and as long as a name of one gets.
pub const DESKS: usize = 32;
pub const NAMED: usize = 64;

/// The desktops there are, in their order, and which is in use: `all` are their numbers one after another.
/// None if that isn't what it says.
pub fn desks(all: &[u8], now: &[u8]) -> Option<(Vec<Id>, usize)> {
    let (ids, rest) = all.as_chunks::<16>();
    let at = ids.iter().position(|id| id == now)?;
    (rest.is_empty() && ids.len() <= DESKS).then(|| (ids.to_vec(), at))
}

/// Its key's name: "{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}".
pub fn braced(id: &Id) -> String {
    let [a, b, c, d, e, f, g, h, rest @ ..] = *id;
    let (one, two, three) = (u32::from_le_bytes([a, b, c, d]), u16::from_le_bytes([e, f]), u16::from_le_bytes([g, h]));
    let rest: String = rest.iter().map(|b| format!("{b:02X}")).collect();
    format!("{{{one:08X}-{two:04X}-{three:04X}-{}-{}}}", &rest[..4], &rest[4..])
}

/// The name its user gave it, in one line and not too long; none if they gave none.
pub fn named(raw: &str) -> Option<String> {
    let name: String = raw.chars().filter(|c| !c.is_control()).take(NAMED).collect();
    let name = name.trim();
    (!name.is_empty()).then(|| name.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: Cell = Cell { x: 40.0, y: 60.0, w: 1840.0, h: 900.0 };
    const SHAPES: [(f32, f32); 6] = [(1920.0, 1040.0), (900.0, 1400.0), (700.0, 500.0), (2560.0, 400.0), (320.0, 240.0), (1200.0, 800.0)];

    fn mixed(n: usize) -> Vec<(f32, f32)> {
        SHAPES.iter().copied().cycle().take(n).collect()
    }

    #[test]
    fn every_window_has_a_place_of_its_own_in_its_proportions() {
        for scale in [1.0, 1.25, 1.5] {
            for n in 0..=60 {
                let windows = mixed(n);
                let seats = lay(&windows, ROOM, scale);
                assert_eq!(seats.len(), n);
                for (k, (s, w)) in seats.iter().zip(&windows).enumerate() {
                    let (c, p) = (s.cell, s.picture);
                    assert!(c.x >= ROOM.x && c.y >= ROOM.y && c.x + c.w <= ROOM.x + ROOM.w + 1.0 && c.y + c.h <= ROOM.y + ROOM.h + 1.0, "{n} at {scale}: {c:?}");
                    assert!(p.x >= c.x && p.y >= c.y && p.x + p.w <= c.x + c.w && p.y + p.h <= c.y + c.h, "{n}: {p:?} in {c:?}");
                    assert!(p.w <= w.0 && p.h <= w.1, "never bigger than it is");
                    assert!((p.w / p.h - w.0 / w.1).abs() < 0.03 * (w.0 / w.1) + 2.0 / p.h * (w.0 / w.1), "{n}: {p:?} of {w:?}");
                    assert!([c.x, c.y, c.w, c.h, p.x, p.y, p.w, p.h].iter().all(|v| v.fract() == 0.0), "whole px");
                    for other in &seats[..k] {
                        let o = other.cell;
                        assert!(o.x + o.w < c.x || c.x + c.w < o.x || o.y + o.h < c.y || c.y + c.h < o.y, "{n}: {o:?} over {c:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn they_are_big_when_few_and_the_rows_even() {
        let one = lay(&[(1920.0, 1040.0)], ROOM, 1.0)[0].picture;
        assert!(one.h > 840.0, "{one:?}");
        assert_eq!((one.x + one.w / 2.0 - 960.0).abs().floor(), 0.0, "in the middle");
        let small = lay(&[(300.0, 200.0)], ROOM, 1.0)[0].picture;
        assert_eq!((small.w, small.h), (300.0, 200.0), "as big as it is");
        let seats = lay(&[(1920.0, 1040.0); 5], ROOM, 1.0);
        let top = seats.iter().filter(|s| s.cell.y == seats[0].cell.y).count();
        assert_eq!(top, 3, "three over two: {seats:?}");
    }

    #[test]
    fn no_size_at_all_is_no_trouble() {
        assert_eq!(lay(&[(0.0, 0.0), (1.0, 0.0), (100000.0, 1.0)], ROOM, 1.0).len(), 3);
        assert_eq!(lay(&mixed(5), Cell::default(), 1.5).len(), 5);
        assert_eq!(lay(&mixed(900), ROOM, 1.0).len(), 900);
    }

    #[test]
    fn what_each_key_asks() {
        assert_eq!([0x25, 0x26, 0x27, 0x28].map(|vk| key(vk, false, false, true)), [Ask::Left, Ask::Up, Ask::Right, Ask::Down].map(Some));
        assert_eq!((key(9, false, false, false), key(9, false, true, false), key(9, true, false, false)), (Some(Ask::Next), Some(Ask::Back), None));
        assert_eq!((key(0x20, false, false, false), key(0x20, false, false, true), key(0x0D, false, false, true)), (Some(Ask::Pick), None, Some(Ask::Pick)));
        assert_eq!((key(0x57, true, false, false), key(0x57, false, false, false), key(0x2E, false, false, true)), (Some(Ask::Close), None, Some(Ask::Close)));
        assert_eq!((letter('a', false), letter(' ', false), letter(' ', true)), (Some(Ask::Type('a')), None, Some(Ask::Type(' '))));
        assert!(['\u{8}', '\u{17}', '\r', '\u{1b}', '\t'].iter().all(|&c| letter(c, true).is_none()), "a key's own, that came already");
    }

    #[test]
    fn the_desktops_are_what_windows_wrote_or_none() {
        let (one, two): (Id, Id) = ([1; 16], [2; 16]);
        let all = [one, two].concat();
        assert_eq!(desks(&all, &two), Some((vec![one, two], 1)));
        assert_eq!(desks(&all, &[3; 16]), None, "one that isn't there");
        assert_eq!(desks(&all[..31], &one), None, "cut short");
        assert_eq!((desks(&[], &one), desks(&[], &[]), desks(&all, &[])), (None, None, None));
        assert_eq!(desks(&one.repeat(DESKS + 1), &one), None, "far too many");
        assert_eq!(braced(&[0x78, 0x56, 0x34, 0x12, 0xBC, 0x9A, 0xF0, 0xDE, 1, 2, 3, 4, 5, 6, 7, 0xAB]), "{12345678-9ABC-DEF0-0102-0304050607AB}");
        assert_eq!((named(" Work\r\n"), named(" \0 "), named(&"x".repeat(900)).map(|n| n.len())), (Some("Work".into()), None, Some(NAMED)));
    }
}
