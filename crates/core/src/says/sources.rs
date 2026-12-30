//! Which one shows of all that has something to play, when several programs do at once.
//!
//! The rule: one the user went to by hand stays while it is there, until another begins to play with this one paused. Else it
//! is the one that began to play last; and with none playing, the last one that did.
use std::ops::Range;

/// How many dots there are at most.
pub const DOTS: usize = 5;

#[derive(Clone, Copy, Debug)]
struct One {
    id: u32,
    playing: bool,
    /// Which change it was that it last began or stopped with, of all there have been. 0: it was never heard.
    since: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Sources {
    /// In the order they came, which is the dots': going to one moves none.
    all: Vec<One>,
    chosen: Option<u32>,
    changes: u64,
}

impl Sources {
    pub const fn new() -> Self {
        Sources { all: Vec::new(), chosen: None, changes: 0 }
    }

    /// These are there now, and which of them play. Of several that begin at once, the first counts as the last to. Whether anything is
    /// another than it was.
    pub fn are(&mut self, now: &[(u32, bool)]) -> bool {
        let as_it_is = |s: &Self| (s.shown(), s.all.iter().map(|one| (one.id, one.playing)).collect::<Vec<_>>());
        let was = as_it_is(self);
        self.all.retain(|one| now.iter().any(|(id, _)| *id == one.id));
        for (id, _) in now {
            if !self.has(*id) {
                self.all.push(One { id: *id, playing: false, since: 0 });
            }
        }
        let mut begun = false;
        for (id, playing) in now.iter().rev() {
            if let Some(one) = self.all.iter_mut().find(|one| one.id == *id && one.playing != *playing) {
                self.changes += 1;
                (one.playing, one.since) = (*playing, self.changes);
                begun |= *playing && self.chosen != Some(*id);
            }
        }
        self.chosen = self.chosen.filter(|id| self.all.iter().any(|one| one.id == *id && (one.playing || !begun)));
        was != as_it_is(self)
    }

    fn has(&self, id: u32) -> bool {
        self.all.iter().any(|one| one.id == id)
    }

    /// The user went to that one, or did something with it. Whether another shows for it.
    pub fn choose(&mut self, id: u32) -> bool {
        let was = self.shown();
        if self.has(id) {
            self.chosen = Some(id);
        }
        was != self.shown()
    }

    pub fn shown(&self) -> Option<u32> {
        // (The first of those never heard: the last there is of equals.)
        self.chosen.or_else(|| self.all.iter().rev().max_by_key(|one| (one.playing, one.since)).map(|one| one.id))
    }

    /// All of them, in their order.
    pub fn ids(&self) -> Vec<u32> {
        self.all.iter().map(|one| one.id).collect()
    }
}

/// Of so many, those that have a dot, with the one shown in the middle but near the ends.
pub fn dots(at: usize, many: usize) -> Range<usize> {
    let first = at.saturating_sub(DOTS / 2).min(many.saturating_sub(DOTS));
    first..many.min(first + DOTS)
}

/// A card `wide` across was let go `by` from its place (to the right is more), going at `speed` a second: whether another takes its place, 1 the
/// next and -1 the one before. Past a third of it, or thrown; and thrown back it stays.
pub fn lands(by: f32, speed: f32, wide: f32) -> isize {
    /// Its own width in this many seconds is a throw.
    const THROWN: f32 = 0.7;
    let thrown = speed.abs() * THROWN >= wide;
    let goes = if thrown { speed * by > 0.0 } else { by.abs() * 3.0 >= wide };
    if !goes { 0 } else if by < 0.0 { 1 } else { -1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ON: bool = true;
    const OFF: bool = false;

    fn told(steps: &[&[(u32, bool)]]) -> Sources {
        let mut s = Sources::new();
        steps.iter().for_each(|now| _ = s.are(now));
        s
    }

    #[test]
    fn the_one_that_began_last_shows() {
        assert_eq!(told(&[&[(1, ON)], &[(1, ON), (2, ON)]]).shown(), Some(2));
        assert_eq!(told(&[&[(1, ON), (2, ON)], &[(1, OFF), (2, ON)], &[(1, ON), (2, ON)]]).shown(), Some(1));
    }

    #[test]
    fn one_that_plays_goes_before_one_paused_later() {
        assert_eq!(told(&[&[(1, ON)], &[(1, ON), (2, ON)], &[(1, ON), (2, OFF)]]).shown(), Some(1));
    }

    #[test]
    fn with_none_playing_the_last_heard_shows() {
        // (The second began later, and the first went on after it.)
        assert_eq!(told(&[&[(1, ON)], &[(1, ON), (2, ON)], &[(1, ON), (2, OFF)], &[(1, OFF), (2, OFF)]]).shown(), Some(1));
        assert_eq!(told(&[&[(1, OFF), (2, OFF)]]).shown(), Some(1));
        assert_eq!(told(&[&[(1, ON)], &[]]).shown(), None);
    }

    #[test]
    fn of_two_that_begin_at_once_it_is_the_first() {
        assert_eq!(told(&[&[(7, ON), (3, ON)]]).shown(), Some(7));
    }

    #[test]
    fn the_one_gone_to_stays_while_it_plays() {
        let mut s = told(&[&[(1, ON), (2, OFF)]]);
        assert!(s.choose(2) && s.shown() == Some(2) && !s.choose(2));
        s.are(&[(1, ON), (2, ON)]);
        s.are(&[(1, ON), (2, ON), (3, ON)]);
        assert_eq!(s.shown(), Some(2));
    }

    #[test]
    fn the_one_gone_to_stays_paused_until_another_begins() {
        let mut s = told(&[&[(1, ON), (2, ON)]]);
        s.choose(2);
        s.are(&[(1, ON), (2, OFF)]);
        assert_eq!(s.shown(), Some(2));
        s.are(&[(1, OFF), (2, OFF)]);
        assert_eq!(s.shown(), Some(2));
        s.are(&[(1, ON), (2, OFF)]);
        assert_eq!(s.shown(), Some(1));
    }

    #[test]
    fn the_one_gone_to_ends() {
        let mut s = told(&[&[(1, ON), (2, OFF), (3, OFF)]]);
        s.choose(3);
        assert!(s.are(&[(1, ON), (2, OFF)]));
        assert_eq!(s.shown(), Some(1));
        assert!(!s.choose(3), "it is no longer there");
    }

    #[test]
    fn they_keep_their_order() {
        let mut s = told(&[&[(1, ON), (2, OFF)], &[(3, ON), (2, OFF), (1, ON)]]);
        assert_eq!(s.ids(), [1, 2, 3]);
        s.choose(1);
        assert!(s.are(&[(3, ON), (1, ON)]));
        assert_eq!(s.ids(), [1, 3]);
        assert!(!s.are(&[(1, ON), (3, ON)]), "nothing is another");
    }

    #[test]
    fn no_more_than_five_dots() {
        assert_eq!([(0, 1), (2, 3), (4, 5)].map(|(at, many)| dots(at, many)), [0..1, 0..3, 0..5]);
        assert_eq!([0, 2, 3, 6, 8, 9].map(|at| dots(at, 10)), [0..5, 0..5, 1..6, 4..9, 5..10, 5..10]);
    }

    #[test]
    fn a_third_of_the_way_or_a_throw() {
        assert_eq!([-90.0, -101.0, 90.0, 101.0].map(|by| lands(by, 0.0, 300.0)), [0, 1, 0, -1]);
        assert_eq!([lands(-20.0, -900.0, 300.0), lands(20.0, 900.0, 300.0)], [1, -1]);
        assert_eq!([lands(-150.0, 900.0, 300.0), lands(150.0, -900.0, 300.0), lands(0.0, 900.0, 300.0)], [0, 0, 0], "thrown back");
    }
}
