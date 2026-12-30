//! Where things go in Windows 7's menu: the pins and the most used, all the programs in their folders, what is found in its groups,
//! and the links.
use super::*;
use std::collections::BTreeMap;

/// How many programs there is room for: the pins, and some of the most used after them, of `most` that fit.
pub(super) fn rows(pins: usize, least: usize, most: usize) -> usize {
    (pins + 3).clamp(least, most.max(least))
}

/// How many of the most used there is room for under so many pins, whole.
pub(super) fn room_for(high: f32, row: f32, split: f32, pins: usize) -> usize {
    ((high - row * pins as f32 - if pins > 0 { split } else { 0.0 }) / row).max(0.0) as usize
}

/// The pins, a line, and the most used. And how long the strip is.
pub(super) fn homed(room: &Room, split: f32, pins: usize, often: &[usize]) -> (Vec<Place>, f32) {
    let mut places: Vec<Place> = (0..pins).map(|i| room.line(Key::Pin(i), room.row * i as f32, room.row)).collect();
    let mut y = room.row * pins as f32;
    if pins > 0 && !often.is_empty() {
        places.push(room.line(Key::Used, y, split));
        y += split;
    }
    places.extend(often.iter().enumerate().map(|(n, i)| room.line(Key::Often(*i), y + room.row * n as f32, room.row)));
    (places, y + room.row * often.len() as f32)
}

/// What a thing found is, which is the group it goes in.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Group {
    Programs,
    Settings,
    Files,
}

pub(super) const GROUPS: [Group; 3] = [Group::Programs, Group::Settings, Group::Files];

/// The words over a group of what was found: how many there are in it, and which it is.
/// (Another number is another heading, and is painted anew.)
pub(super) fn heading(many: usize, group: Group) -> Key {
    Key::Letter(GROUPS.len() * many + group as usize)
}

/// What was found, the best first, each with what it is: in their groups under their headings, first the one that has the
/// best.
pub(super) fn grouped(room: &Room, found: &[(usize, Group)], read: bool) -> (Vec<Place>, f32) {
    let Some((_, best)) = found.first() else { return (vec![room.line(if read { Key::Nothing } else { Key::Reading }, 0.0, room.label)], room.label) };
    let (mut places, mut y) = (Vec::new(), 0.0);
    for group in std::iter::once(*best).chain(GROUPS.into_iter().filter(|group| group != best)) {
        let many = found.iter().filter(|f| f.1 == group).count();
        if many > 0 {
            places.push(room.line(heading(many, group), y, room.label));
            y += room.label;
        }
        for (i, _) in found.iter().filter(|f| f.1 == group) {
            places.push(room.line(Key::Thing(*i), y, room.row));
            y += room.row;
        }
    }
    (places, y)
}

/// All the programs, each by the folder it is in: first those in none, then the folders by name, and in one that is open
/// what is in it, `inner` px further in.
pub(super) fn shelved(room: &Room, inner: f32, folders: &[&str], open: &[Box<str>]) -> (Vec<Place>, f32) {
    let mut shelves: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    folders.iter().enumerate().for_each(|(i, folder)| shelves.entry(folder.to_lowercase()).or_default().push(i));
    let mut places: Vec<Place> = Vec::with_capacity(folders.len());
    let mut add = |key, by: f32| {
        let line = room.line(key, room.row * places.len() as f32, room.row);
        places.push(Place { at: Shape { x: line.at.x + by, w: line.at.w - by, ..line.at }, ..line });
    };
    // (No name comes before every name.)
    for apps in shelves.values() {
        let name = folders[apps[0]];
        if !name.is_empty() {
            add(Key::Folder(apps[0]), 0.0);
            if !open.iter().any(|o| **o == *name) {
                continue;
            }
        }
        let by = if name.is_empty() { 0.0 } else { inner };
        apps.iter().for_each(|i| add(Key::Thing(*i), by));
    }
    let long = room.row * places.len() as f32;
    (places, long)
}

/// A link's middle, from the menu's top.
pub(super) fn middle(i: usize, splits: &[usize]) -> f32 {
    FIRST + LINK * i as f32 + MORE * splits.iter().filter(|after| i > **after).count() as f32
}

/// The link nearest to that height, of those with their middles there.
pub(super) fn nearest(links: &[Shape], y: f32) -> usize {
    let far = |at: &Shape| (at.y + at.h / 2.0 - y).abs() as i32;
    links.iter().enumerate().min_by_key(|(_, at)| far(at)).map_or(0, |(i, _)| i)
}
