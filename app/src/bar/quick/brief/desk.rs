//! The tiles of what lumbak has of its own: the mail, the notes and the calculator; and Windows' settings.
use super::*;

pub(super) fn says(bar: &Bar, tile: Tile) -> Vec<String> {
    match tile {
        Tile::Mail => bar.quick.mail.count().map(|many| crate::say(format!("{many} unread"), format!("{many} sin leer"))).into_iter().collect(),
        Tile::Notes => crate::desk::reminds().map(subview::notes::moment).into_iter().collect(),
        _ => Vec::new(),
    }
}
