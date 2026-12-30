//! The outline of a logo, read from the letters and numbers a `path` of SVG is written in. Filling it is
//! `lumbak_compose`'s.

pub type Point = (f32, f32);

/// One stroke of the pen, each from where the last one ended. The numbers are the drawing's own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Move(Point),
    Line(Point),
    /// A curve, by the two points that pull it.
    Curve(Point, Point, Point),
    Arc { to: Point, radii: Point, turned: f32, large: bool, clockwise: bool },
    Close,
}

/// How many numbers each letter takes.
fn takes(letter: u8) -> Option<usize> {
    Some(match letter.to_ascii_uppercase() {
        b'M' | b'L' | b'T' => 2,
        b'H' | b'V' => 1,
        b'C' => 6,
        b'S' | b'Q' => 4,
        b'A' => 7,
        b'Z' => 0,
        _ => return None,
    })
}

/// All the steps of `path`. None: it isn't one.
pub fn path(path: &str) -> Option<Vec<Step>> {
    let (mut rest, mut steps) = (path, Vec::new());
    let (mut at, mut start) = ((0.0, 0.0), (0.0, 0.0));
    // What pulled the last curve, and whether it was one with two pulls: a smooth one goes on from it.
    let mut pulled: Option<(Point, bool)> = None;
    let mut letter = 0;
    loop {
        rest = rest.trim_start_matches(|c: char| c == ',' || c.is_ascii_whitespace());
        let Some(first) = rest.bytes().next() else { return (!steps.is_empty()).then_some(steps) };
        if first.is_ascii_alphabetic() {
            letter = first;
            rest = &rest[1..];
        } else if takes(letter)? == 0 {
            return None;
        }
        let mut n = [0f32; 7];
        for (i, number) in n.iter_mut().enumerate().take(takes(letter)?) {
            // (An arc's two answers are one figure each, and may come with nothing between them and what follows.)
            (*number, rest) = self::number(rest, letter.eq_ignore_ascii_case(&b'a') && (i == 3 || i == 4))?;
        }
        if steps.is_empty() && !letter.eq_ignore_ascii_case(&b'm') {
            return None;
        }
        let from = if letter.is_ascii_lowercase() { at } else { (0.0, 0.0) };
        let to = |i: usize| (from.0 + n[i], from.1 + n[i + 1]);
        let mirrored = |two: bool| pulled.filter(|p| p.1 == two).map_or(at, |(p, _)| (2.0 * at.0 - p.0, 2.0 * at.1 - p.1));
        // (A curve with one pull is the one with two that goes the same way.)
        let one = |pull: Point, end: Point| {
            let near = |p: Point| (p.0 + (pull.0 - p.0) * 2.0 / 3.0, p.1 + (pull.1 - p.1) * 2.0 / 3.0);
            Step::Curve(near(at), near(end), end)
        };
        let (step, pull) = match letter.to_ascii_uppercase() {
            b'M' => (Step::Move(to(0)), None),
            b'L' => (Step::Line(to(0)), None),
            b'H' => (Step::Line((from.0 + n[0], at.1)), None),
            b'V' => (Step::Line((at.0, from.1 + n[0])), None),
            b'C' => (Step::Curve(to(0), to(2), to(4)), Some((to(2), true))),
            b'S' => (Step::Curve(mirrored(true), to(0), to(2)), Some((to(0), true))),
            b'Q' => (one(to(0), to(2)), Some((to(0), false))),
            b'T' => (one(mirrored(false), to(0)), Some((mirrored(false), false))),
            b'A' => (Step::Arc { to: to(5), radii: (n[0].abs(), n[1].abs()), turned: n[2], large: n[3] != 0.0, clockwise: n[4] != 0.0 }, None),
            _ => (Step::Close, None),
        };
        pulled = pull;
        at = match step {
            Step::Move(to) | Step::Line(to) | Step::Curve(_, _, to) | Step::Arc { to, .. } => to,
            Step::Close => start,
        };
        if let Step::Move(to) = step {
            start = to;
            // More numbers after a move are lines.
            letter = if letter == b'm' { b'l' } else { b'L' };
        }
        steps.push(step);
    }
}

/// The number `text` starts with, and what follows: one ends where a sign or a second point begins another.
fn number(text: &str, flag: bool) -> Option<(f32, &str)> {
    let text = text.trim_start_matches(|c: char| c == ',' || c.is_ascii_whitespace());
    if flag {
        return Some((match text.bytes().next()? { b'0' => 0.0, b'1' => 1.0, _ => return None }, &text[1..]));
    }
    let (mut point, mut power) = (false, false);
    let mut last = b' ';
    let end = text.bytes().position(|b| {
        let goes_on = match b {
            b'0'..=b'9' => true,
            b'+' | b'-' => last == b' ' || last == b'e',
            b'.' => !std::mem::replace(&mut point, true) && !power,
            b'e' | b'E' => !std::mem::replace(&mut power, true),
            _ => false,
        };
        last = b.to_ascii_lowercase();
        !goes_on
    });
    let (number, rest) = text.split_at(end.unwrap_or(text.len()));
    Some((number.parse().ok().filter(|n: &f32| n.is_finite())?, rest))
}

#[cfg(test)]
mod tests {
    use super::Step::*;
    use super::*;

    #[test]
    fn letters_and_numbers_are_read_however_close_they_are_written() {
        assert_eq!(path("M1.5.5L-2-3,4 5h1v-1H0V0z").unwrap(), [Move((1.5, 0.5)), Line((-2.0, -3.0)), Line((4.0, 5.0)), Line((5.0, 5.0)), Line((5.0, 4.0)), Line((0.0, 4.0)), Line((0.0, 0.0)), Close]);
        assert_eq!(path("m1e1-1E-1").unwrap(), [Move((10.0, -0.1))]);
    }

    #[test]
    fn small_letters_go_from_where_the_pen_is() {
        // More numbers after a move are lines; after the end the pen is where that outline began.
        assert_eq!(path("m1 1 2 0zl3 3").unwrap(), [Move((1.0, 1.0)), Line((3.0, 1.0)), Close, Line((4.0, 4.0))]);
    }

    #[test]
    fn an_arcs_two_answers_need_nothing_between() {
        let arc = |to, large, clockwise| Arc { to, radii: (2.0, 2.0), turned: 0.0, large, clockwise };
        assert_eq!(path("M0 0a2 2 0 013.5-1A2 2 0 1 0 5 5a2 2 0 00.5.5").unwrap(), [Move((0.0, 0.0)), arc((3.5, -1.0), false, true), arc((5.0, 5.0), true, false), arc((5.5, 5.5), false, false)]);
    }

    #[test]
    fn a_smooth_curve_goes_on_from_the_last_pull() {
        assert_eq!(path("M0 0C0 1 1 2 2 2S4 3 4 4").unwrap()[2], Curve((3.0, 2.0), (4.0, 3.0), (4.0, 4.0)));
        // After anything else it pulls from where it is.
        assert_eq!(path("M1 1s1 0 2 2").unwrap()[1], Curve((1.0, 1.0), (2.0, 1.0), (3.0, 3.0)));
        let Curve(a, b, end) = path("M0 0q3 0 3 3t3 3").unwrap()[1] else { panic!() };
        assert_eq!((a, b, end), ((2.0, 0.0), (3.0, 1.0), (3.0, 3.0)));
    }

    #[test]
    fn what_is_not_a_path_is_refused() {
        for bad in ["", " ", "L1 1", "M1", "M1 x", "M1 1 z 2", "M1 1a1 1 0 2 0 1 1", "M--1 1", "Mñ", "M1 1Lñ"] {
            assert_eq!(path(bad), None, "{bad:?}");
        }
    }
}
