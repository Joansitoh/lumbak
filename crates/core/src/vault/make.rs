//! A new password, made of what the system has of random.
use super::{Secret, wipe};

/// Of each kind there is at least one. (Without those that are taken for another: 0 O, 1 l I.)
const KINDS: [&[u8]; 4] = [b"abcdefghijkmnopqrstuvwxyz", b"ABCDEFGHJKLMNPQRSTUVWXYZ", b"23456789", b"!@#$%&*-_=+?"];
/// The least it can have, for one of each to have room and it to be worth something.
pub const LEAST: usize = 8;
pub const MOST: usize = 64;

/// Of that many characters. `random` fills what it is given; None if it can't.
pub fn password(long: usize, mut random: impl FnMut(&mut [u8]) -> bool) -> Option<Secret> {
    let (long, all) = (long.clamp(LEAST, MOST), KINDS.concat());
    // (A byte past the last whole turn of them would make the first ones come more often: it is thrown away.)
    let fair = 256 - 256 % all.len();
    let mut pool = [0u8; 128];
    for _ in 0..1000 {
        let mut made = Vec::with_capacity(long);
        while made.len() < long {
            if !random(&mut pool) {
                wipe(&mut made);
                return None;
            }
            made.extend(pool.iter().filter(|b| (**b as usize) < fair).map(|b| all[*b as usize % all.len()]).take(long - made.len()));
        }
        wipe(&mut pool);
        if KINDS.iter().all(|kind| made.iter().any(|c| kind.contains(c))) {
            return String::from_utf8(made).ok().map(Secret::new);
        }
        wipe(&mut made);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Not random, and enough for this.
    fn from(mut seed: u32) -> impl FnMut(&mut [u8]) -> bool {
        move |out| {
            for b in out {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                *b = (seed >> 24) as u8;
            }
            true
        }
    }

    #[test]
    fn it_has_one_of_each_kind_and_as_many_as_asked() {
        for seed in 0..200 {
            let made = password(LEAST + seed as usize % 20, from(seed)).unwrap();
            assert_eq!(made.text().len(), LEAST + seed as usize % 20);
            assert!(KINDS.iter().all(|kind| made.text().bytes().any(|c| kind.contains(&c))));
        }
    }

    #[test]
    fn each_character_comes_as_often_as_the_rest() {
        let all = KINDS.concat();
        let mut times = vec![0u32; all.len()];
        for seed in 0..2000 {
            for c in password(MOST, from(seed)).unwrap().text().bytes() {
                times[all.iter().position(|a| *a == c).unwrap()] += 1;
            }
        }
        let fair = 2000.0 * MOST as f32 / all.len() as f32;
        assert!(times.iter().all(|n| (*n as f32 - fair).abs() < fair * 0.15), "{times:?}");
    }

    #[test]
    fn with_nothing_random_there_is_none() {
        assert!(password(20, |_| false).is_none());
        assert!(password(20, |out| { out.fill(0); true }).is_none());
    }
}
