//! Windows 10's Action Center, what of it can be decided without Windows: which quick tiles it has, how high its
//! foot is folded and unfolded, and how the notifications go under their apps (docs/WINDOWS10.md, "Notifications panel").
use crate::quick::{State, Tile};
use crate::stacks;

/// The tiles for that PC, of those the user chose for the status pill's panel, wide and small: Windows 10 has them all
/// alike. The sound has a panel of its own there, and the widgets' panels and the mail have no place in it; and at the end, the way to all of Windows' settings.
pub fn tiles(has: &State, wide: &[Tile], small: &[Tile]) -> Vec<Tile> {
    let mut there = has.there(&[wide, small].concat());
    there.retain(|tile| ![Tile::Sound, Tile::Settings, Tile::Mail].contains(tile) && tile.widget().is_none());
    there.push(Tile::Settings);
    there
}

/// How many tiles go in a row, and the most rows there can be.
pub const COLUMNS: usize = 4;
pub const ROWS: usize = (Tile::ALL.len() - 4).div_ceil(COLUMNS); // (all but the three widgets' and the mail)

/// How many rows of so many tiles show: all, or folded only the first.
pub fn rows(tiles: usize, unfolded: bool) -> usize {
    let all = tiles.div_ceil(COLUMNS);
    if unfolded { all } else { all.min(1) }
}

/// The panel's foot in px, from its top down: the line with the links, the rows of tiles with something between them, and
/// what is under them (the slider, or only air).
#[derive(Clone, Copy, Debug)]
pub struct Foot {
    pub line: f32,
    pub tile: f32,
    pub gap: f32,
    pub under: f32,
}

impl Foot {
    /// How high it is with so many rows.
    pub fn high(&self, rows: usize) -> f32 {
        self.line + self.row(rows) - if rows > 0 { self.gap } else { 0.0 } + self.under
    }

    /// From the first row's top to that one's.
    pub fn row(&self, n: usize) -> f32 {
        (self.tile + self.gap) * n as f32
    }
}

/// How many of an app's notifications show until it is unfolded: what Windows 10 has until told otherwise.
pub const SHOWN: usize = 3;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Key {
    App(String),
    Note(u32),
}

/// Something of the list: an app's row, or a notification.
#[derive(Clone, PartialEq, Debug)]
pub struct Item {
    pub key: Key,
    /// The place among the notifications of the one it is, or of its app's newest.
    pub note: usize,
    pub y: f32,
    pub h: f32,
    /// Of the row of an app with more than show folded: how many are out of sight (0: it is unfolded).
    pub more: Option<usize>,
}

/// The list as it goes down, and how long it is: each app and under it its own notifications, each as high as said, of
/// one that isn't in `unfolded` only the first few. They come the newest first, and so do the apps. `sizes`: an app's
/// row, between two of its notifications, and after the last.
pub fn list(notes: &[(u32, &str, f32)], unfolded: &[String], [app, gap, after]: [f32; 3]) -> (Vec<Item>, f32) {
    let (mut items, mut y) = (Vec::new(), 0.0);
    for own in stacks::of(&notes.iter().map(|n| n.1).collect::<Vec<_>>()) {
        let (first, held) = (own[0], own.len());
        let name = notes[first].1;
        let open = unfolded.iter().any(|u| u == name);
        let shown = if open { held } else { held.min(SHOWN) };
        items.push(Item { key: Key::App(name.to_string()), note: first, y, h: app, more: (held > SHOWN).then_some(held - shown) });
        y += app;
        for i in own.into_iter().take(shown) {
            let (id, _, h) = notes[i];
            items.push(Item { key: Key::Note(id), note: i, y, h, more: None });
            y += h + gap;
        }
        y += after - gap;
    }
    (items, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: [f32; 3] = [40.0, 4.0, 8.0];
    const FOOT: Foot = Foot { line: 40.0, tile: 64.0, gap: 2.0, under: 8.0 };

    #[test]
    fn it_has_the_users_tiles_and_the_settings_at_the_end() {
        let all = State { wifi: Some(true), bluetooth: Some(true), sound: true, battery: true, ..State::default() };
        let (wide, small) = (Tile::WIDE, [Tile::Snip, Tile::Settings, Tile::Ai, Tile::Mail, Tile::Quiet]);
        assert_eq!(tiles(&all, &wide, &small), [Tile::Network, Tile::Bluetooth, Tile::Power, Tile::Snip, Tile::Quiet, Tile::Settings]);
        assert_eq!(tiles(&State::default(), &[Tile::Bluetooth], &[]), [Tile::Settings]);
    }

    #[test]
    fn no_choice_has_more_rows_than_there_is_room_for() {
        let all = State { wifi: Some(true), bluetooth: Some(true), sound: true, battery: true, ..State::default() };
        assert!(rows(tiles(&all, &Tile::ALL.map(|(tile, _)| tile), &[]).len(), true) <= ROWS);
    }

    #[test]
    fn folded_only_the_first_row_shows() {
        assert_eq!([rows(0, false), rows(3, false), rows(8, false), rows(6, true)], [0, 1, 1, 2]);
    }

    #[test]
    fn the_foot_is_as_high_as_its_rows() {
        assert_eq!([FOOT.high(0), FOOT.high(1), FOOT.high(2)], [48.0, 112.0, 178.0]);
    }

    #[test]
    fn each_app_has_its_own_together_the_newest_first() {
        let (items, long) = list(&[(9, "Mail", 80.0), (8, "Chat", 60.0), (7, "Mail", 100.0)], &[], SIZES);
        let said: Vec<(Key, usize, f32)> = items.into_iter().map(|i| (i.key, i.note, i.y)).collect();
        assert_eq!(said, [(Key::App("Mail".into()), 0, 0.0), (Key::Note(9), 0, 40.0), (Key::Note(7), 2, 124.0), (Key::App("Chat".into()), 1, 232.0), (Key::Note(8), 1, 272.0)]);
        assert_eq!(long, 340.0);
    }

    #[test]
    fn with_none_the_list_is_nothing() {
        assert_eq!(list(&[], &[], SIZES), (Vec::new(), 0.0));
    }

    #[test]
    fn an_app_with_many_shows_three_and_counts_the_rest() {
        let many: Vec<(u32, &str, f32)> = (0..7).map(|id| (id, "Mail", 80.0)).collect();
        let (items, _) = list(&many, &[], SIZES);
        assert_eq!((items.len(), items[0].more), (4, Some(4)));
    }

    #[test]
    fn unfolded_it_shows_them_all_and_can_be_folded() {
        let many: Vec<(u32, &str, f32)> = (0..7).map(|id| (id, "Mail", 80.0)).collect();
        let (items, _) = list(&many, &["Mail".into()], SIZES);
        assert_eq!((items.len(), items[0].more), (8, Some(0)));
    }

    #[test]
    fn an_app_whose_notifications_all_show_has_nothing_to_unfold() {
        let (items, _) = list(&[(1, "Mail", 80.0), (2, "Mail", 80.0), (3, "Mail", 80.0)], &["Mail".into()], SIZES);
        assert_eq!(items[0].more, None);
    }
}
