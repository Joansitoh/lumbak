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
