//! How a message is told in a list: the letter and the colour of who it is from, and which day it is under.
use super::super::month::{Date, days};

/// The letter of a sender: the first there is in the name, in capitals. With none, what `@` stands for.
pub fn letter(from: &str) -> String {
    let first = from.chars().find(|c| c.is_alphanumeric());
    // (Some have more than one in capitals, as ß.)
    first.map_or_else(|| "@".into(), |c| c.to_uppercase().take(1).collect())
}

/// Which of `many` colours is a sender's: always the same one, by the address, or by the name if there is none.
pub fn hue(address: &str, from: &str, many: usize) -> usize {
    let who = if address.is_empty() { from } else { address };
    let sum = who.bytes().fold(2_166_136_261u32, |sum, b| (sum ^ u32::from(b.to_ascii_lowercase())).wrapping_mul(16_777_619));
    sum as usize % many.max(1)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Day {
    Today,
    Yesterday,
    /// Of this year, or of another.
    Other { this_year: bool },
}

/// What day that is. (One from tomorrow, by a clock that is ahead, is today's.)
pub fn day(at: Date, today: Date) -> Day {
    match days(today) - days(at) {
        ..=0 => Day::Today,
        1 => Day::Yesterday,
        _ => Day::Other { this_year: at.year == today.year },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_letter_is_the_first_there_is() {
        assert_eq!(["ana", "\"Écija\"", "¡7 días!", "ßen", "...", "", "名前"].map(letter), ["A", "É", "7", "S", "@", "@", "名"]);
    }

    #[test]
    fn a_sender_has_always_the_same_colour() {
        assert_eq!(hue("Ana@example.com", "Ana", 8), hue("ana@EXAMPLE.com", "Ana Paz", 8));
        assert!(["a", "b", "c", "d", "e"].iter().map(|who| hue("", who, 8)).collect::<std::collections::HashSet<_>>().len() > 2);
        assert_eq!(hue("a", "", 0), 0);
    }

    #[test]
    fn the_day_is_by_the_calendar_and_not_by_the_hours() {
        let of = |year, month, day| Date { year, month, day };
        let today = of(2027, 1, 1);
        assert_eq!([of(2027, 1, 1), of(2027, 1, 2), of(2026, 12, 31), of(2026, 12, 30)].map(|at| day(at, today)), [Day::Today, Day::Today, Day::Yesterday, Day::Other { this_year: false }]);
        assert_eq!(day(of(2026, 12, 1), of(2026, 12, 9)), Day::Other { this_year: true });
    }
}
