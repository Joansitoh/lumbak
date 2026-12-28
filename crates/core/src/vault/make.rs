//! A new password, a phrase of words or a name for an account, made of what the system has of random and of nothing else.
//!
//! Each choice is one of `n` with none likelier than another ([`below`]). How strong one is ([`Recipe::bits`]) is told by how it is
//! made, not by how it looks: whoever guesses knows the recipe, and what is counted is the least it can be.
use super::{Secret, wipe};

/// Capitals, small letters, digits and symbols, in the order the page has them. The first of each is what is left without
/// those that are taken for another (0 O, 1 l I), and the second is those.
const KINDS: [(&[u8], &[u8]); 4] = [(b"ABCDEFGHJKLMNPQRSTUVWXYZ", b"IO"), (b"abcdefghijkmnopqrstuvwxyz", b"l"), (b"23456789", b"01"), (b"!@#$%&*-_=+?^", b"")];
pub const CAPITALS: usize = 0;
pub const DIGITS: usize = 2;
pub const SYMBOLS: usize = 3;
/// How long a password may be, how many words a phrase has, and the most digits and symbols that may be asked for.
pub const LONG: (u8, u8) = (5, 128);
pub const WORDS: (u8, u8) = (3, 20);
pub const MOST: u8 = 9;
/// What goes between two words.
pub const BETWEEN: [char; 5] = ['-', '.', '_', ',', ' '];
/// How many letters and digits an address has of its own; and digits, a word.
const OWN: usize = 8;
const NUMBER: usize = 4;
/// The most of an address or a domain that is taken, in bytes: what mail allows.
const ADDRESS: usize = 254;

/// The EFF's long list (CC BY 3.0, THIRD-PARTY.md), in order: how many letters each shares with the one before, and the rest of it.
const LIST: &str = include_str!("../../../../assets/words/eff-long.txt");
const LISTED: u32 = 7776;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Password,
    Phrase,
    Name,
}

/// How a name for an account is made: a word; the user's address with something after a +; or one of the user's domain that takes them all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Name {
    Word,
    Plus,
    Any,
}

/// What is made and how. It is all that is remembered, and it has nothing of what came out, nor whose it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub what: What,
    pub long: u8,
    /// Which of the four kinds there are; how many digits and symbols at least; and whether those taken for another are left out.
    pub kinds: [bool; 4],
    pub digits: u8,
    pub symbols: u8,
    pub plain: bool,
    pub words: u8,
    pub between: char,
    /// Each word with a capital, and a digit after one of them.
    pub capital: bool,
    pub number: bool,
    pub name: Name,
}

impl Default for Recipe {
    fn default() -> Self {
        Recipe { what: What::Password, long: 20, kinds: [true; 4], digits: 1, symbols: 1, plain: true, words: 6, between: BETWEEN[0], capital: true, number: true, name: Name::Word }
    }
}

impl Recipe {
    /// As it can be: within what each thing may be, and long enough for all that it must have.
    pub fn sound(mut self) -> Recipe {
        if self.kinds == [false; 4] {
            self.kinds[1] = true;
        }
        (self.digits, self.symbols, self.words) = (self.digits.clamp(1, MOST), self.symbols.clamp(1, MOST), self.words.clamp(WORDS.0, WORDS.1));
        self.long = self.long.clamp(LONG.0, LONG.1).max(self.least().iter().sum());
        if !BETWEEN.contains(&self.between) {
            self.between = BETWEEN[0];
        }
        self
    }

    /// How many of each kind there are at least.
    fn least(&self) -> [u8; 4] {
        let mut least = [1, 1, self.digits, self.symbols];
        least.iter_mut().zip(self.kinds).filter(|(_, on)| !on).for_each(|(n, _)| *n = 0);
        least
    }

    fn of(&self, kind: usize) -> Vec<u8> {
        let (first, alike) = KINDS[kind];
        if self.plain { first.into() } else { [first, alike].concat() }
    }

    fn all(&self) -> Vec<u8> {
        (0..4).filter(|kind| self.kinds[*kind]).flat_map(|kind| self.of(kind)).collect()
    }

    /// What somebody who knows how it is made has to guess, in bits, at the least: nothing is counted for the order in which what it must
    /// have comes. None: a name is not a secret.
    pub fn bits(&self) -> Option<f32> {
        let of = |n: usize| (n as f32).log2();
        match self.what {
            What::Password => {
                let least = self.least();
                let must: f32 = (0..4).map(|kind| f32::from(least[kind]) * of(self.of(kind).len())).sum();
                Some(must + f32::from(self.long - least.iter().sum::<u8>()) * of(self.all().len()))
            }
            What::Phrase => Some(f32::from(self.words) * (LISTED as f32).log2() + if self.number { of(10) + of(self.words.into()) } else { 0.0 }),
            What::Name => None,
        }
    }

    /// It, made: `with` is the user's address or domain, for a name that has one. None: the system gives nothing, or `with` isn't one.
    pub fn make(&self, with: &str, mut random: impl FnMut(&mut [u8]) -> bool) -> Option<Secret> {
        let (it, random) = (self.sound(), &mut random);
        match it.what {
            What::Password => it.password(random),
            What::Phrase => it.phrase(random),
            What::Name => it.called(with, random),
        }
    }

    /// First what it must have, then any, and then all of it shuffled: what must be is nowhere in particular.
    fn password(&self, random: &mut dyn FnMut(&mut [u8]) -> bool) -> Option<Secret> {
        let (all, least) = (self.all(), self.least());
        // (With its room from the start: grown, a part of it would be left behind.)
        let mut made = Wiped(Vec::with_capacity(self.long.into()));
        for (kind, many) in least.into_iter().enumerate() {
            let of = self.of(kind);
            for _ in 0..many {
                made.0.push(*one_of(&of, random)?);
            }
        }
        while made.0.len() < self.long.into() {
            made.0.push(*one_of(&all, random)?);
        }
        for n in (1..made.0.len()).rev() {
            made.0.swap(n, below(n as u32 + 1, random)? as usize);
        }
        made.text()
    }

    fn phrase(&self, random: &mut dyn FnMut(&mut [u8]) -> bool) -> Option<Secret> {
        let mut made = Wiped(Vec::with_capacity(usize::from(self.words) * 10 + 1));
        let numbered = if self.number { Some(below(self.words.into(), random)?) } else { None };
        for n in 0..u32::from(self.words) {
            if n > 0 {
                made.0.push(self.between as u8);
            }
            word(below(LISTED, random)?, self.capital, &mut made.0);
            if numbered == Some(n) {
                made.0.push(b'0' + below(10, random)? as u8);
            }
        }
        made.text()
    }

    fn called(&self, with: &str, random: &mut dyn FnMut(&mut [u8]) -> bool) -> Option<Secret> {
        let mut made = Wiped(Vec::with_capacity(ADDRESS + OWN + 2));
        let own = |made: &mut Vec<u8>, random: &mut dyn FnMut(&mut [u8]) -> bool| -> Option<()> {
            for _ in 0..OWN {
                made.push(*one_of(b"abcdefghijklmnopqrstuvwxyz0123456789", random)?);
            }
            Some(())
        };
        let whole = |text: &str| text.len() <= ADDRESS && !text.chars().any(|c| c.is_whitespace() || c.is_control() || c == '@');
        let with = with.trim();
        match self.name {
            Name::Word => {
                word(below(LISTED, random)?, self.capital, &mut made.0);
                for _ in 0..if self.number { NUMBER } else { 0 } {
                    made.0.push(b'0' + below(10, random)? as u8);
                }
            }
            Name::Plus => {
                let (name, of) = with.rsplit_once('@').filter(|(name, of)| !name.is_empty() && !of.is_empty() && whole(name) && whole(of))?;
                made.0.extend_from_slice(name.as_bytes());
                made.0.push(b'+');
                own(&mut made.0, random)?;
                made.0.push(b'@');
                made.0.extend_from_slice(of.as_bytes());
            }
            Name::Any => {
                let of = with.strip_prefix('@').unwrap_or(with);
                if of.is_empty() || !whole(of) {
                    return None;
                }
                own(&mut made.0, random)?;
                made.0.push(b'@');
                made.0.extend_from_slice(of.as_bytes());
            }
        }
        made.text()
    }

    /// As a line, to be remembered.
    pub fn line(&self) -> String {
        let what = match self.what { What::Password => "password", What::Phrase => "phrase", What::Name => "name" };
        let name = match self.name { Name::Word => "word", Name::Plus => "plus", Name::Any => "any" };
        let kinds: String = self.kinds.iter().zip("Aa0!".chars()).filter(|(on, _)| **on).map(|(_, kind)| kind).collect();
        let between = BETWEEN.iter().position(|c| *c == self.between).unwrap_or(0);
        format!("{what} {} {kinds} {} {} {} {} {between} {} {} {name}", self.long, self.digits, self.symbols, u8::from(self.plain), self.words, u8::from(self.capital), u8::from(self.number))
    }

    /// What such a line says; what it doesn't, as it is to begin with.
    pub fn read(line: &str) -> Recipe {
        let (all, own): (Vec<&str>, Recipe) = (line.split_whitespace().collect(), Recipe::default());
        let number = |n: usize, or: u8| all.get(n).and_then(|text| text.parse().ok()).unwrap_or(or);
        let flag = |n: usize, or: bool| number(n, or.into()) != 0;
        Recipe {
            what: match all.first() { Some(&"phrase") => What::Phrase, Some(&"name") => What::Name, _ => What::Password },
            long: number(1, own.long),
            kinds: all.get(2).map_or(own.kinds, |kinds| ['A', 'a', '0', '!'].map(|kind| kinds.contains(kind))),
            digits: number(3, own.digits),
            symbols: number(4, own.symbols),
            plain: flag(5, own.plain),
            words: number(6, own.words),
            between: BETWEEN.get(usize::from(number(7, 0))).copied().unwrap_or(own.between),
            capital: flag(8, own.capital),
            number: flag(9, own.number),
            name: match all.get(10) { Some(&"plus") => Name::Plus, Some(&"any") => Name::Any, _ => Name::Word },
        }.sound()
    }
}

/// How hard one is to guess, for who reads it: by who has what a server keeps of it and tries a million million a second, some minutes, some
/// years, longer than anybody waits, and never.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum Strength {
    Weak,
    Fair,
    Strong,
    Great,
}

pub fn strength(bits: f32) -> Strength {
    match bits {
        ..50.0 => Strength::Weak,
        ..70.0 => Strength::Fair,
        ..100.0 => Strength::Strong,
        _ => Strength::Great,
    }
}

/// What is being made. It goes with nothing left of it.
struct Wiped(Vec<u8>);

impl Wiped {
    fn text(mut self) -> Option<Secret> {
        String::from_utf8(std::mem::take(&mut self.0)).ok().map(Secret::new)
    }
}

impl Drop for Wiped {
    fn drop(&mut self) {
        wipe(&mut self.0);
    }
}

/// One of the `n` first numbers, none likelier than another; none if there is nothing random.
fn below(n: u32, random: &mut dyn FnMut(&mut [u8]) -> bool) -> Option<u32> {
    // (Past the last whole turn of `n` the first ones would come more often: such a one is thrown away. It is less than one in two that is, so
    // that a hundred running are never: what gives them isn't random.)
    let fair = u32::MAX - u32::MAX % n;
    let mut four = [0u8; 4];
    let found = (0..100).find_map(|_| {
        if !random(&mut four) {
            return Some(None);
        }
        let one = u32::from_le_bytes(four);
        (one < fair).then_some(Some(one % n))
    });
    wipe(&mut four);
    found?
}

fn one_of<'a>(all: &'a [u8], random: &mut dyn FnMut(&mut [u8]) -> bool) -> Option<&'a u8> {
    all.get(below(all.len() as u32, random)? as usize)
}

/// The word with that number goes after what `made` has. (It is told along the list, so that all take as long as each other.)
fn word(n: u32, capital: bool, made: &mut Vec<u8>) {
    let (mut now, mut found) = (Wiped(Vec::with_capacity(32)), Wiped(Vec::with_capacity(32)));
    let mut at = 0;
    for rest in LIST.as_bytes().chunk_by(|_, next| !next.is_ascii_digit()) {
        now.0.truncate((rest[0] - b'0').into());
        now.0.extend_from_slice(&rest[1..]);
        if at == n {
            found.0.extend_from_slice(&now.0);
        }
        at += 1;
    }
    if capital && let Some(first) = found.0.first_mut() {
        first.make_ascii_uppercase();
    }
    made.extend_from_slice(&found.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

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

    fn many(text: &str, kind: usize) -> usize {
        text.bytes().filter(|c| KINDS[kind].0.contains(c) || KINDS[kind].1.contains(c)).count()
    }

    #[test]
    fn it_has_what_was_asked_and_nothing_else() {
        for seed in 0..400u32 {
            let bit = |n: u32| seed >> n & 1 == 1;
            let recipe = Recipe { long: 5 + (seed % 124) as u8, kinds: [bit(0), bit(1), bit(2), bit(3)], digits: 1 + (seed % 9) as u8, symbols: 1 + (seed / 9 % 9) as u8, plain: bit(4), ..Recipe::default() }.sound();
            let made = recipe.make("", from(seed)).unwrap();
            let text = made.text();
            assert_eq!(text.len(), usize::from(recipe.long));
            let least = recipe.least();
            for (kind, least) in least.into_iter().enumerate() {
                assert!(many(text, kind) >= least.into() && (recipe.kinds[kind] || many(text, kind) == 0), "{recipe:?}");
            }
            assert!(!recipe.plain || !text.contains(['0', 'O', '1', 'l', 'I']));
        }
        // The shortest and the longest; and one too short for what it must have gets longer.
        let long = |long, digits, symbols| Recipe { long, digits, symbols, ..Recipe::default() }.sound().long;
        assert_eq!([long(1, 1, 1), long(255, 1, 1), long(5, 9, 9)], [5, 128, 20]);
        assert_eq!(Recipe { kinds: [false; 4], ..Recipe::default() }.sound().kinds, [false, true, false, false]);
    }

    /// Far from fair by chance no more than once in a good many million times.
    fn is_fair(times: &[u32], what: &str) {
        let fair = times.iter().sum::<u32>() as f32 / times.len() as f32;
        let off: f32 = times.iter().map(|n| (*n as f32 - fair).powi(2) / fair).sum();
        let free = times.len() as f32 - 1.0;
        assert!(fair > 20.0 && off < free + 6.0 * (2.0 * free).sqrt(), "{what}: {off} of {free}, {times:?}");
    }

    #[test]
    fn no_character_nor_place_is_likelier_than_another() {
        // (Of numbers that don't divide what there is of random, the worst.)
        for n in [3, 10, 62, 75, 7776] {
            let (mut times, mut random) = (vec![0; n as usize], from(n));
            (0..n * 40).for_each(|_| times[below(n, &mut random).unwrap() as usize] += 1);
            is_fair(&times, "below");
        }
        // Nor the only digit there must be, at any place.
        let recipe = Recipe { long: 12, kinds: [false, true, true, false], ..Recipe::default() };
        let (all, mut random) = (recipe.all(), from(7));
        let (mut places, mut letters) = ([0; 12], vec![0; all.len()]);
        for _ in 0..4000 {
            let made = recipe.make("", &mut random).unwrap();
            for (n, c) in made.text().bytes().enumerate() {
                places[n] += u32::from(c.is_ascii_digit());
                letters[all.iter().position(|a| *a == c).unwrap()] += 1;
            }
        }
        is_fair(&places, "places");
        is_fair(&letters[..25], "letters");
        is_fair(&letters[25..], "digits");
    }

    #[test]
    fn the_first_numbers_come_no_more_than_the_last() {
        // One past the last whole turn is thrown away, and never taken for another.
        let mut given = [u32::MAX, u32::MAX - 1, 7775].into_iter();
        let mut random = |out: &mut [u8]| { out.copy_from_slice(&given.next().unwrap().to_le_bytes()); true };
        assert_eq!(below(LISTED, &mut random), Some(7775));
        assert_eq!(given.next(), None);
    }

    #[test]
    fn a_phrase_has_its_words() {
        let mut all = HashSet::new();
        for n in 0..LISTED {
            let mut one = Vec::new();
            word(n, false, &mut one);
            let one = String::from_utf8(one).unwrap();
            assert!((3..=9).contains(&one.len()) && one.bytes().all(|c| c.is_ascii_lowercase() || c == b'-'), "{one}");
            all.insert(one);
        }
        assert_eq!(all.len(), LISTED as usize);
        assert!(["abacus", "drop-down", "yo-yo", "zoom"].iter().all(|word| all.contains(*word)));
        for (n, between) in BETWEEN.into_iter().enumerate() {
            let recipe = Recipe { what: What::Phrase, words: 3 + n as u8, between, ..Recipe::default() };
            let made = recipe.make("", from(n as u32)).unwrap();
            let text = made.text();
            assert!(text.chars().filter(|c| *c == between).count() >= n + 2 && text.chars().filter(char::is_ascii_uppercase).count() == n + 3 && text.chars().filter(char::is_ascii_digit).count() == 1, "{text}");
            let plain = Recipe { capital: false, number: false, ..recipe }.make("", from(9)).unwrap();
            assert!(plain.text().chars().all(|c| c.is_ascii_lowercase() || c == '-' || c == between));
        }
    }

    #[test]
    fn a_name_is_of_the_users_own() {
        let of = |name, with: &str| Recipe { what: What::Name, name, ..Recipe::default() }.make(with, from(3)).map(|made| made.text().to_string());
        let word = of(Name::Word, "").unwrap();
        assert!(word.starts_with(|c: char| c.is_ascii_uppercase()) && word.chars().rev().take(4).all(|c| c.is_ascii_digit()));
        let plus = of(Name::Plus, " vera@example.com ").unwrap();
        assert!(plus.starts_with("vera+") && plus.ends_with("@example.com") && plus.len() == "vera+@example.com".len() + OWN);
        for with in ["example.com", "@example.com"] {
            let any = of(Name::Any, with).unwrap();
            assert!(any.ends_with("@example.com") && any.len() == "@example.com".len() + OWN);
        }
        let long = "a".repeat(300);
        for with in ["", "vera", "@example.com", "vera@", "ve ra@example.com", "a@b@example.com", &format!("vera@{long}")] {
            assert!(of(Name::Plus, with).is_none(), "{with}");
        }
        for with in ["", "@", "a@example.com", "exam ple.com", &long[..]] {
            assert!(of(Name::Any, with).is_none(), "{with}");
        }
    }

    #[test]
    fn what_is_told_of_its_strength_is_the_least_it_is() {
        let of = |recipe: Recipe| recipe.sound().bits().unwrap();
        let only = Recipe { long: 8, kinds: [false, false, true, false], plain: false, ..Recipe::default() };
        // Eight digits are eight digits.
        assert!((of(only) - 8.0 * 10f32.log2()).abs() < 0.01 && strength(of(only)) == Strength::Weak);
        // What it must have is less than any: the more there is of that, the less there is to guess.
        let own = Recipe::default();
        assert!(of(Recipe { digits: 9, ..own }) < of(own) && of(own) < 20.0 * 70f32.log2() && strength(of(own)) == Strength::Great);
        let phrase = Recipe { what: What::Phrase, number: false, ..own };
        assert!((of(phrase) - 6.0 * 12.925).abs() < 0.01 && strength(of(phrase)) == Strength::Strong);
        assert!(strength(of(Recipe { words: 3, ..phrase })) == Strength::Weak && Recipe { what: What::Name, ..own }.bits().is_none());
    }

    #[test]
    fn it_is_remembered_and_what_is_wrong_in_it_is_put_right() {
        for (n, what) in [What::Password, What::Phrase, What::Name].into_iter().enumerate() {
            let recipe = Recipe { what, long: 40, kinds: [true, false, true, false], digits: 3, symbols: 2, plain: false, words: 9, between: BETWEEN[n + 2], capital: false, number: false, name: [Name::Word, Name::Plus, Name::Any][n] };
            assert_eq!(Recipe::read(&recipe.line()), recipe);
        }
        for line in ["", "something else", "password 900 Zz 0 0 7 0 99 x y z", "phrase"] {
            let read = Recipe::read(line);
            assert_eq!(read, read.sound());
            assert!(read.make("", from(1)).is_some());
        }
        assert_eq!(Recipe::read(""), Recipe::default());
    }

    #[test]
    fn with_nothing_random_there_is_none() {
        for what in [What::Password, What::Phrase, What::Name] {
            let recipe = Recipe { what, ..Recipe::default() };
            assert!(recipe.make("", |_| false).is_none());
            assert!(recipe.make("", |out| { out.fill(255); true }).is_none());
        }
    }
}
