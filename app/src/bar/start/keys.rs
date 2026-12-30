//! The keys that every menu of Start answers alike: which way an arrow goes, and what the rest of them choose in a list.
use super::*;

pub(super) const TAB: usize = 0x09;
pub(super) const ENTER: usize = 0x0D;
pub(super) const ESC: usize = 0x1B;
pub(super) const PAGE_UP: usize = 0x21;
pub(super) const PAGE_DOWN: usize = 0x22;
pub(super) const END: usize = 0x23;
pub(super) const HOME: usize = 0x24;

impl Way {
    /// That of an arrow.
    pub(super) fn of(key: usize) -> Option<Way> {
        match key {
            0x25 => Some(Way::Left),
            0x26 => Some(Way::Up),
            0x27 => Some(Way::Right),
            0x28 => Some(Way::Down),
            _ => None,
        }
    }
}

/// Shift is down. (Not in a test: it would be that of whoever is at the PC.)
pub(super) fn shift() -> bool {
    !cfg!(test) && unsafe { GetKeyState(VK_SHIFT.0.into()) } < 0
}

/// What a key goes to in a list, from there: the next that way, a page on (as many rows as show, but one), the first or the last.
/// None: it stays, or that key goes nowhere.
pub(super) fn goes(places: &[Place], from: Option<usize>, room: &Room, key: usize) -> Option<usize> {
    let step = |from, way| toward(places, from, way);
    let leap = |way| (1..(room.high / room.row) as usize).fold(from, |at, _| step(at, way).or(at));
    match key {
        PAGE_UP => leap(Way::Up),
        PAGE_DOWN => leap(Way::Down),
        HOME => places.iter().position(Place::can_be_chosen),
        END => places.iter().rposition(Place::can_be_chosen),
        _ => step(from, Way::of(key)?),
    }
}

/// Round and round the `many` ways of leaving, as in a menu.
pub(super) fn next_way(at: Option<usize>, many: usize, back: bool) -> usize {
    (if back { at.unwrap_or(0) + many - 1 } else { at.map_or(0, |i| i + 1) }) % many
}

/// What is lit is that from now on. None: it was already; or else what was, if its light has to go out, for that of what is lit now is another.
pub(super) fn turned<S: Copy + PartialEq>(on: &mut Option<S>, to: Option<S>) -> Option<Option<S>> {
    let was = std::mem::replace(on, to);
    let kind = |of: &S| std::mem::discriminant(of);
    (was != to).then(|| was.filter(|was| to.is_none_or(|to| kind(&to) != kind(was))))
}
