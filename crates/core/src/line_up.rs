//! Lists put in order. The standard library's sort is made again for each kind of list and each way to compare: 4 KB of program a
//! time, and there were over forty. Here one sort orders the places, whatever is in them, and the things then go to theirs.
use std::cmp::Ordering;

/// As the standard library's `sort` and its kin: of two that tie, the one that was first stays first.
pub trait LineUp<T> {
    fn line_up_by(&mut self, how: impl FnMut(&T, &T) -> Ordering);

    fn line_up_by_key<K: Ord>(&mut self, mut key: impl FnMut(&T) -> K) {
        self.line_up_by(|a, b| key(a).cmp(&key(b)));
    }

    /// The same, for a key that takes work: each is made once.
    fn line_up_by_cached_key<K: Ord>(&mut self, key: impl FnMut(&T) -> K);

    fn line_up(&mut self)
    where
        T: Ord,
    {
        self.line_up_by(T::cmp);
    }
}

impl<T> LineUp<T> for [T] {
    fn line_up_by(&mut self, mut how: impl FnMut(&T, &T) -> Ordering) {
        let from = places(self.len(), &mut |a, b| how(&self[a], &self[b]));
        settle(self, from);
    }

    fn line_up_by_cached_key<K: Ord>(&mut self, key: impl FnMut(&T) -> K) {
        let keys: Vec<K> = self.iter().map(key).collect();
        settle(self, places(keys.len(), &mut |a, b| keys[a].cmp(&keys[b])));
    }
}

/// Which goes first, which second…: the only sort in the program.
fn places(count: usize, how: &mut dyn FnMut(usize, usize) -> Ordering) -> Vec<usize> {
    let mut from: Vec<usize> = (0..count).collect();
    from.sort_by(|&a, &b| how(a, b));
    from
}

/// Each thing to its place, a round of them at a time: every one moves once.
fn settle<T>(list: &mut [T], mut from: Vec<usize>) {
    for first in 0..list.len() {
        let mut at = first;
        loop {
            let next = std::mem::replace(&mut from[at], at);
            if next == first || next == at {
                break;
            }
            list.swap(at, next);
            at = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_orders_as_the_standard_one_does() {
        // (Made-up numbers with many that tie, each with where it was: a tie changed round would show.)
        let mut seed = 7u32;
        for count in (0..40).chain([257, 5000]) {
            let list: Vec<(u32, usize)> = (0..count).map(|n| {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                ((seed >> 16) % 23, n)
            }).collect();
            let (mut ours, mut std) = (list.clone(), list.clone());
            ours.line_up_by_key(|one| one.0);
            std.sort_by_key(|one| one.0);
            assert_eq!(ours, std, "{count}");
            ours.line_up_by_cached_key(|one| (one.0 % 5).to_string());
            std.sort_by_cached_key(|one| (one.0 % 5).to_string());
            assert_eq!(ours, std, "{count}");
            ours.line_up_by(|a, b| b.cmp(a));
            std.sort_by(|a, b| b.cmp(a));
            assert_eq!(ours, std, "{count}");
            ours.line_up();
            std.sort();
            assert_eq!(ours, std, "{count}");
        }
    }
}
