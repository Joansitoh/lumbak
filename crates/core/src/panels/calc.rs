//! A calculator: what is typed in it, key by key, and what that comes to. Pure, and never a panic, whatever is typed.
//!
//! It counts in tens, as people do, so 0.1 + 0.2 is 0.3. `%` is Windows' calculator's: 200 + 10 % is 220, and 249 × 15 % is 37.35.

/// The most that is typed, in bytes, and the most figures of a number: as many as are told.
const LONG: usize = 120;
const FIGURES: usize = 16;
/// The figures a number is kept with. (Two of them multiplied have to fit.)
const KEPT: u32 = 18;
/// How big a number may be, in powers of ten.
const FAR: i32 = 9999;

/// A key of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// 0 to 9.
    Figure(u8),
    Point,
    Add,
    Take,
    Times,
    Over,
    Open,
    Close,
    Percent,
    Equals,
    Back,
    Clear,
}

impl Key {
    /// The key of a letter that was typed. (Either sign is the decimal one: a keyboard's number pad has the one of its own language.)
    pub fn typed(letter: char) -> Option<Key> {
        Some(match letter {
            '0'..='9' => Key::Figure(letter as u8 - b'0'),
            '.' | ',' => Key::Point,
            '+' => Key::Add,
            '-' | '−' => Key::Take,
            '*' | '×' | 'x' | 'X' => Key::Times,
            '/' | '÷' => Key::Over,
            '(' => Key::Open,
            ')' => Key::Close,
            '%' => Key::Percent,
            '=' | '\r' => Key::Equals,
            '\u{8}' => Key::Back,
            _ => return None,
        })
    }

    /// What it writes.
    fn sign(self) -> char {
        match self {
            Key::Figure(n) => char::from(b'0' + n.min(9)),
            Key::Point => '.',
            Key::Add => '+',
            Key::Take => '-',
            Key::Times => '*',
            Key::Over => '/',
            Key::Open => '(',
            Key::Close => ')',
            Key::Percent => '%',
            Key::Equals | Key::Back | Key::Clear => ' ',
        }
    }
}

/// Why there is no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrong {
    /// It isn't finished, or makes no sense.
    Unfinished,
    ByZero,
    TooBig,
}

/// `n` times ten to the `e`, with no zeros at the end of `n` and [`KEPT`] figures at most. `whole`: none were lost on the way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Number {
    n: i128,
    e: i32,
    whole: bool,
}

fn figures(n: i128) -> u32 {
    n.unsigned_abs().checked_ilog10().map_or(0, |log| log + 1)
}

/// `n` with so many figures less, the last one rounded.
fn round(n: i128, less: u32) -> i128 {
    let of = 10i128.pow(less);
    (n + n.signum() * (of / 2)) / of
}

impl Number {
    fn new(mut n: i128, mut e: i32, mut whole: bool) -> Result<Number, Wrong> {
        while figures(n) > KEPT {
            let less = figures(n) - KEPT;
            whole &= n % 10i128.pow(less) == 0;
            // (Rounded, 99…9 has one more.)
            (n, e) = (round(n, less), e + less as i32);
        }
        if n == 0 {
            return Ok(Number { n: 0, e: 0, whole });
        }
        while n % 10 == 0 {
            (n, e) = (n / 10, e + 1);
        }
        match e + figures(n) as i32 {
            at if at > FAR => Err(Wrong::TooBig),
            at if at < -FAR => Ok(Number { n: 0, e: 0, whole: false }),
            _ => Ok(Number { n, e, whole }),
        }
    }

    fn minus(self) -> Number {
        Number { n: -self.n, ..self }
    }

    fn plus(self, with: Number) -> Result<Number, Wrong> {
        let whole = self.whole && with.whole;
        let (high, low) = if self.e >= with.e { (self, with) } else { (with, self) };
        if high.n == 0 || low.n == 0 {
            return Ok(Number { whole, ..if high.n == 0 { low } else { high } });
        }
        let apart = high.e.abs_diff(low.e);
        // (So far apart, the small one is less than the last figure that is kept.)
        if apart + figures(high.n) > 2 * KEPT {
            return Ok(Number { whole: false, ..high });
        }
        let (a, b) = (high.n * 10i128.pow(apart), low.n);
        // What is left of two that should be the same but for a figure lost on the way, as 1 − 1 ÷ 3 × 3, is nothing.
        if !whole && figures(a + b) + FIGURES as u32 <= figures(a).max(figures(b)) {
            return Number::new(0, 0, false);
        }
        Number::new(a + b, low.e, whole)
    }

    fn times(self, by: Number) -> Result<Number, Wrong> {
        Number::new(self.n * by.n, self.e + by.e, self.whole && by.whole)
    }

    fn over(self, by: Number) -> Result<Number, Wrong> {
        if by.n == 0 {
            return Err(Wrong::ByZero);
        }
        let more = 2 * KEPT - figures(self.n);
        let n = self.n * 10i128.pow(more);
        Number::new(n / by.n, self.e - more as i32 - by.e, self.whole && by.whole && n % by.n == 0)
    }

    fn part(self) -> Result<Number, Wrong> {
        Number::new(self.n, self.e - 2, self.whole)
    }

    /// As it is written in a calculation: with [`FIGURES`] at most, and as 1.5e+30 if it is that far from 1.
    fn text(self) -> String {
        let (mut n, mut e) = (self.n, self.e);
        if let Some(less @ 1..) = figures(n).checked_sub(FIGURES as u32) {
            (n, e) = (round(n, less), e + less as i32);
        }
        while n != 0 && n % 10 == 0 {
            (n, e) = (n / 10, e + 1);
        }
        let (sign, all) = (if n < 0 { "-" } else { "" }, n.unsigned_abs().to_string());
        // Where the point goes, from the first figure.
        let at = e + all.len() as i32;
        if n == 0 {
            "0".into()
        } else if at > FIGURES as i32 || at < -5 {
            let (first, rest) = all.split_at(1);
            format!("{sign}{first}{}{rest}e{:+}", if rest.is_empty() { "" } else { "." }, at - 1)
        } else if at <= 0 {
            format!("{sign}0.{}{all}", "0".repeat(-at as usize))
        } else if at as usize >= all.len() {
            format!("{sign}{all}{}", "0".repeat(at as usize - all.len()))
        } else {
            let (before, after) = all.split_at(at as usize);
            format!("{sign}{before}.{after}")
        }
    }
}

/// The number a text begins with, as [`Number::text`] and the keys write it, and what comes after.
fn number(text: &str) -> Option<(&str, &str)> {
    let long = |text: &str, more: &str| text.find(|c: char| !c.is_ascii_digit() && !more.contains(c)).unwrap_or(text.len());
    let mut end = long(text, ".");
    if let Some(power) = text[end..].strip_prefix("e+").or_else(|| text[end..].strip_prefix("e-")) {
        end += 2 + long(power, "");
    }
    (end > 0).then(|| text.split_at(end))
}

/// What is being worked out, from its start.
struct Reader<'a> {
    rest: &'a str,
    held: Option<&'a (String, Number)>,
}

impl Reader<'_> {
    fn takes(&mut self, sign: char) -> bool {
        let rest = self.rest.strip_prefix(sign);
        self.rest = rest.unwrap_or(self.rest);
        rest.is_some()
    }

    /// Those added and taken: what a percentage at this level is of is what they come to so far.
    fn sum(&mut self) -> Result<Number, Wrong> {
        let mut all = self.product()?.0;
        loop {
            let less = self.takes('-');
            if !less && !self.takes('+') {
                return Ok(all);
            }
            let (next, percent) = self.product()?;
            let next = if percent { all.times(next)? } else { next };
            all = all.plus(if less { next.minus() } else { next })?;
        }
    }

    /// Those multiplied and divided; and whether it is one alone, with a % after it.
    fn product(&mut self) -> Result<(Number, bool), Wrong> {
        let (mut all, mut percent) = self.one()?;
        loop {
            let over = self.takes('/');
            if !over && !self.takes('*') {
                return Ok((all, percent));
            }
            let (next, _) = self.one()?;
            (all, percent) = (if over { all.over(next)? } else { all.times(next)? }, false);
        }
    }

    fn one(&mut self) -> Result<(Number, bool), Wrong> {
        let mut less = false;
        while self.takes('-') {
            less = !less;
        }
        let mut of = if self.takes('(') {
            // (As deep as what is typed is long, which has its most.)
            let inside = self.sum()?;
            if !self.takes(')') {
                return Err(Wrong::Unfinished);
            }
            inside
        } else {
            let (text, rest) = number(self.rest).ok_or(Wrong::Unfinished)?;
            self.rest = rest;
            // The answer it goes on from has more figures than were told.
            match self.held.take() {
                Some((was, number)) if was == text => *number,
                _ => read(text)?,
            }
        };
        let mut percent = false;
        while self.takes('%') {
            (of, percent) = (of.part()?, true);
        }
        Ok((if less { of.minus() } else { of }, percent))
    }
}

fn read(text: &str) -> Result<Number, Wrong> {
    let (all, power) = text.split_once('e').unwrap_or((text, "0"));
    let (before, after) = all.split_once('.').unwrap_or((all, ""));
    if before.len() + after.len() == 0 || before.len() + after.len() > 2 * KEPT as usize {
        return Err(Wrong::Unfinished);
    }
    let (n, power) = (format!("{before}{after}").parse().ok(), power.parse::<i32>().ok().filter(|p| p.abs() <= FAR));
    let (Some(n), Some(power)) = (n, power) else { return Err(Wrong::Unfinished) };
    Number::new(n, power - after.len() as i32, true)
}

/// How the user's numbers are written: the decimal sign, and what goes between the thousands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Way {
    pub point: String,
    pub apart: String,
}

impl Default for Way {
    fn default() -> Self {
        Way { point: ".".into(), apart: ",".into() }
    }
}

impl Way {
    /// A number as this writes it. (One that is still being typed may end in its point.)
    fn number(&self, text: &str) -> String {
        let end = text.find(['.', 'e']).unwrap_or(text.len());
        let (whole, rest) = text.split_at(end);
        let mut out = String::new();
        for (n, figure) in whole.chars().enumerate() {
            if n > 0 && (whole.len() - n).is_multiple_of(3) {
                out += &self.apart;
            }
            out.push(figure);
        }
        out + &rest.replacen('.', &self.point, 1)
    }

    /// A calculation as people write it.
    fn all(&self, mut text: &str) -> String {
        let (mut out, mut after) = (String::new(), false); // (whether something is before the sign that comes)
        while let Some(sign) = text.chars().next() {
            if let Some((one, rest)) = number(text) {
                out += &self.number(one);
                (text, after) = (rest, true);
                continue;
            }
            match sign {
                '-' if !after => out.push('−'),
                '+' | '-' | '*' | '/' => {
                    let sign = match sign { '-' => '−', '*' => '×', '/' => '÷', _ => sign };
                    out.extend([' ', sign, ' ']);
                }
                _ => out.push(sign),
            }
            after = matches!(sign, ')' | '%');
            text = &text[1..];
        }
        out
    }

    /// A number somebody wrote, this way or another, as the keys have it. None: it isn't one.
    fn read(&self, text: &str) -> Option<String> {
        let text: String = text.trim().chars().filter(|c| !c.is_whitespace() && !matches!(c, '\'' | '’')).collect();
        let (less, text) = text.strip_prefix(['-', '−']).map_or((false, &*text), |rest| (true, rest));
        if text.is_empty() || !text.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',')) {
            return None;
        }
        // With both signs, the last is the decimal one. With one of them once, it is unless it is what this puts between the thousands
        // and there are three figures after it.
        let digits = |text: &str| text.chars().filter(char::is_ascii_digit).collect::<String>();
        let last = text.rfind(['.', ',']).unwrap_or(text.len());
        let sign = text.get(last..=last).unwrap_or_default();
        let both = text.contains('.') && text.contains(',');
        let thousands = sign.is_empty() || text.matches(sign).count() > 1 || !both && sign == self.apart && text.len() - last == 4;
        let (whole, after) = if thousands { (digits(text), "") } else { (digits(&text[..last]), &text[last + 1..]) };
        (whole.len() + after.len() > 0).then(|| format!("{}{whole}{}{after}", if less { "-" } else { "" }, if after.is_empty() { "" } else { "." }))
    }
}

/// The calculator.
#[derive(Default)]
pub struct Calc {
    text: String,
    /// What was asked for with =, and its answer, which is what is there now: a figure begins another, and a sign goes on from it.
    asked: Option<String>,
    /// The answer with all its figures, by how it was told.
    held: Option<(String, Number)>,
}

impl Calc {
    /// The figures of the number that is being typed.
    fn last(&self) -> &str {
        &self.text[self.text.rfind(|c: char| !c.is_ascii_digit() && c != '.').map_or(0, |n| n + 1)..]
    }

    /// A key is pressed. False: it means nothing there, and nothing changed.
    pub fn press(&mut self, key: Key) -> bool {
        let before = self.text.chars().next_back();
        let (figure, whole) = (before.is_some_and(|c| c.is_ascii_digit() || c == '.'), matches!(before, Some(')' | '%')));
        let done = self.asked.is_some();
        match key {
            Key::Clear => {
                let some = !self.text.is_empty() || done;
                *self = Calc::default();
                return some;
            }
            Key::Equals => return self.equals(),
            Key::Back => {
                self.asked = None;
                // (Of one written as 1.5e+30 there is nothing to take a part of.)
                let power = self.text.rfind('e').filter(|at| number(&self.text[at + 2..]).is_some_and(|(_, rest)| rest.is_empty()));
                let to = match power {
                    Some(at) => self.text[..at].rfind(|c: char| !c.is_ascii_digit() && c != '.').map_or(0, |n| n + 1),
                    None => self.text.len().saturating_sub(1),
                };
                let some = !self.text.is_empty();
                self.text.truncate(to);
                return some;
            }
            // Another calculation.
            Key::Figure(_) | Key::Point | Key::Open if done => {
                *self = Calc::default();
                return self.press(key);
            }
            _ => {}
        }
        if self.text.len() + 2 > LONG {
            return false;
        }
        match key {
            Key::Figure(_) | Key::Point => {
                let last = self.last();
                if key == Key::Point && last.contains('.') || last.bytes().filter(u8::is_ascii_digit).count() >= FIGURES {
                    return false;
                }
                if last == "0" && key != Key::Point {
                    if key == Key::Figure(0) {
                        return false;
                    }
                    self.text.pop();
                }
                let starts = last_is_empty(&self.text);
                if whole {
                    self.text.push('*');
                }
                if key == Key::Point && starts {
                    self.text.push('0');
                }
            }
            Key::Open if figure || whole => self.text.push('*'),
            Key::Open => {}
            Key::Close if (figure || whole) && self.text.matches('(').count() > self.text.matches(')').count() => {}
            Key::Percent if figure || before == Some(')') => {}
            // (A − before a number is part of it.)
            Key::Take if !matches!(before, Some('+' | '-')) => {}
            Key::Add | Key::Take | Key::Times | Key::Over if figure || whole => {}
            // One sign in the place of another.
            Key::Add | Key::Take | Key::Times | Key::Over => {
                let to = self.text.trim_end_matches(['+', '-', '*', '/']).len();
                if to == 0 || self.text[..to].ends_with('(') {
                    return false;
                }
                self.text.truncate(to);
            }
            _ => return false,
        }
        self.asked = None;
        self.text.push(key.sign());
        true
    }

    /// The answer takes the place of what was asked for. (With nothing to work out, or no answer, nothing changes.)
    fn equals(&mut self) -> bool {
        let Some(Ok(answer)) = self.answer() else { return false };
        let text = answer.text();
        self.held = Some((text.trim_start_matches('-').into(), Number { n: answer.n.abs(), ..answer }));
        self.asked = Some(std::mem::replace(&mut self.text, text));
        true
    }

    /// What it comes to so far: with what is left open closed, and without a sign that has nothing after it. None: there is nothing to
    /// work out in it.
    fn answer(&self) -> Option<Result<Number, Wrong>> {
        let end = self.text.trim_end_matches(['+', '-', '*', '/', '(']);
        // (A number alone, even below 0, is itself.)
        let worked = end.strip_prefix('-').unwrap_or(end);
        if self.asked.is_some() || number(worked).is_none_or(|(_, rest)| rest.is_empty()) && !worked.starts_with(['(', '-']) {
            return None;
        }
        let open = end.matches('(').count().saturating_sub(end.matches(')').count());
        let whole = format!("{end}{}", ")".repeat(open));
        // (Only what it begins with can be the answer that was there.)
        let held = self.held.as_ref().filter(|(was, _)| number(worked).is_some_and(|(first, _)| first == was));
        let mut reader = Reader { rest: &whole, held };
        let all = reader.sum();
        Some(if reader.rest.is_empty() || all.is_err() { all } else { Err(Wrong::Unfinished) })
    }

    /// What is typed, as the user writes it.
    pub fn says(&self, way: &Way) -> String {
        way.all(&self.text)
    }

    /// What was asked for, while its answer is there.
    pub fn asked(&self, way: &Way) -> Option<String> {
        self.asked.as_ref().map(|text| format!("{} =", way.all(text)))
    }

    /// What it comes to so far, or why it comes to nothing. None: there is nothing to work out, or no sense in it yet.
    pub fn told(&self, way: &Way) -> Option<Result<String, Wrong>> {
        match self.answer()? {
            Ok(answer) => Some(Ok(way.all(&answer.text()))),
            Err(Wrong::Unfinished) => None,
            Err(why) => Some(Err(why)),
        }
    }

    /// What there is to copy: the answer, or the number there is, with nothing between its thousands.
    pub fn copied(&self, way: &Way) -> Option<String> {
        let text = match self.answer() {
            Some(answer) => answer.ok()?.text(),
            None => self.text.clone(),
        };
        let one = text.strip_prefix('-').unwrap_or(&text);
        number(one).filter(|(_, rest)| rest.is_empty())?;
        Some(text.replacen('.', &way.point, 1))
    }

    /// A number that was copied is typed, wherever a number can be. False: it is none, or it can't.
    pub fn paste(&mut self, text: &str, way: &Way) -> bool {
        let Some(text) = way.read(text) else { return false };
        let some = self.asked.is_some();
        if some {
            *self = Calc::default();
        }
        // (One below 0 begins only what has nothing yet, or comes after a sign.)
        let mut changed = some;
        for key in text.chars().filter_map(Key::typed) {
            changed |= self.press(key);
        }
        changed
    }
}

/// No number is being typed at its end.
fn last_is_empty(text: &str) -> bool {
    !text.ends_with(|c: char| c.is_ascii_digit() || c == '.')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(keys: &str) -> Calc {
        let mut calc = Calc::default();
        keys.chars().filter_map(Key::typed).for_each(|key| _ = calc.press(key));
        calc
    }

    /// What it comes to, without pressing =.
    fn comes(keys: &str) -> String {
        match typed(keys).told(&Way { apart: String::new(), ..Way::default() }) {
            Some(Ok(text)) => text,
            Some(Err(why)) => format!("{why:?}"),
            None => String::new(),
        }
    }

    #[test]
    fn it_counts() {
        for (keys, is) in [
            ("1+2*3", "7"), ("(1+2)*3", "9"), ("8/4/2", "1"), ("10-4-3", "3"), ("2*(3+4)*5", "70"),
            ("-5+2", "−3"), ("2*-3", "−6"), ("-(2+3)", "−5"), ("7--2", "5"), ("0.1+0.2", "0.3"), ("1-0.9-0.1", "0"),
            ("1/3*3", "1"), ("1-1/3*3", "0"), ("1/3+1/3+1/3-1", "0"), ("2/3", "0.6666666666666667"), ("1/7*7-1", "0"),
            ("9999999999999999-9999999999999998", "1"), ("9999999999999999+1", "1e+16"),
            ("0.1*3", "0.3"), ("1.10*2", "2.2"), ("4.35*100", "435"), ("1.005*1000", "1005"), ("0/5", "0"),
        ] {
            assert_eq!(comes(keys), is, "{keys}");
        }
    }

    #[test]
    fn a_percentage_is_windows_calculators() {
        for (keys, is) in [("249*15%", "37.35"), ("200+10%", "220"), ("200-10%", "180"), ("50/10%", "500"), ("15%", "0.15"), ("100+50+10%", "165"), ("100+10*5%", "100.5"), ("(100+20)*10%", "12"), ("200+(5+5)%", "220"), ("200+10%*2", "200.2"), ("-200+10%", "−220")] {
            assert_eq!(comes(keys), is, "{keys}");
        }
    }

    #[test]
    fn what_has_no_answer_says_why() {
        for (keys, is) in [("5/0", "ByZero"), ("5/(3-3)", "ByZero"), ("0/0", "ByZero"), ("5", ""), ("-5", ""), ("", ""), ("(", ""), ("-", ""), ("5/", ""), ("5+3*", "8"), ("(2+3", "5"), ("2*(3+(4", "14")] {
            assert_eq!(comes(keys), is, "{keys}");
        }
        // Squared again and again, it ends by being too big, and not in a panic.
        let mut calc = typed("9999999999999999*9999999999999999=");
        let mut told = None;
        for _ in 0..20 {
            let text = calc.copied(&Way::default()).unwrap();
            calc.text = format!("{text}*{text}");
            calc.asked = None;
            told = calc.told(&Way::default());
            if !calc.press(Key::Equals) {
                break;
            }
        }
        assert_eq!(told, Some(Err(Wrong::TooBig)));
        // And so small, nothing.
        assert_eq!(Number::new(1, -FAR - 5, true).unwrap().n, 0);
    }

    #[test]
    fn the_answer_goes_on_with_all_its_figures() {
        let way = Way::default();
        let mut calc = typed("1/3=");
        assert_eq!((calc.says(&way), calc.asked(&way), calc.told(&way)), ("0.3333333333333333".into(), Some("1 ÷ 3 =".into()), None));
        assert!(calc.press(Key::Times) && calc.press(Key::Figure(3)));
        assert_eq!((calc.says(&way), calc.told(&way)), ("0.3333333333333333 × 3".into(), Some(Ok("1".into()))));
        // Below 0 too; and a figure begins another.
        let mut calc = typed("-1/3=*3");
        assert_eq!(calc.told(&way), Some(Ok("−1".into())));
        calc.press(Key::Equals);
        assert!(calc.press(Key::Figure(7)) && calc.says(&way) == "7" && calc.asked(&way).is_none());
        // = with nothing to work out, or no answer, does nothing.
        assert!(!typed("5").press(Key::Equals) && !typed("5/0").press(Key::Equals) && !Calc::default().press(Key::Equals));
    }

    #[test]
    fn what_makes_no_sense_is_not_typed() {
        let way = Way::default();
        for (keys, says) in [
            ("007", "7"), ("0.50", "0.50"), ("1..2", "1.2"), (".5", "0.5"), ("5+*3", "5 × 3"), ("5*-3", "5 × −3"), ("5*-+3", "5 + 3"), ("+5", "5"), ("*", ""), ("(*5", "(5"),
            ("2(3)", "2 × (3)"), ("(2)3", "(2) × 3"), ("5%3", "5% × 3"), ("(2).5", "(2) × 0.5"), (")5", "5"), ("(2))", "(2)"), ("()", "("), ("5%%", "5%"), ("%", ""), ("1234567.891", "1,234,567.891"), ("--5", "−5"),
        ] {
            assert_eq!(typed(keys).says(&way), says, "{keys}");
        }
        assert_eq!(typed(&"9".repeat(50)).text.len(), FIGURES);
        assert!(typed(&"1+".repeat(500)).text.len() <= LONG && typed(&"(".repeat(500)).text.len() <= LONG);
    }

    #[test]
    fn backspace_takes_a_key_and_c_all_of_it() {
        let way = Way::default();
        let mut calc = typed("12+3\u{8}\u{8}");
        assert_eq!(calc.says(&way), "12");
        assert!(calc.press(Key::Clear) && calc.says(&way).is_empty() && !calc.press(Key::Clear) && !calc.press(Key::Back));
        // An answer written with its power goes whole.
        let mut calc = typed("9999999999999999*9999999999999999=");
        assert_eq!(calc.says(&way), "9.999999999999998e+31");
        assert!(calc.press(Key::Back) && calc.says(&way).is_empty());
        let mut calc = typed("9999999999999999*9999999999999999=/2\u{8}");
        assert_eq!(calc.says(&way), "9.999999999999998e+31 ÷ ");
        assert!(calc.press(Key::Back) && calc.says(&way) == "9.999999999999998e+31");
    }

    #[test]
    fn numbers_are_the_users() {
        let spain = Way { point: ",".into(), apart: ".".into() };
        assert_eq!(typed("1234,5*2").says(&spain), "1.234,5 × 2");
        assert_eq!(typed("1234,5*2").told(&spain), Some(Ok("2.469".into())));
        assert_eq!(typed("1234,5*2=").copied(&spain).as_deref(), Some("2469"));
        assert_eq!(typed("1/4").copied(&spain).as_deref(), Some("0,25"));
        assert_eq!((typed("5/0").copied(&spain), typed("").copied(&spain), typed("(2").copied(&spain).as_deref()), (None, None, Some("2")));
        let paste = |text: &str, way: &Way| {
            let mut calc = Calc::default();
            calc.paste(text, way);
            calc.text
        };
        let us = Way::default();
        for (text, way, is) in [
            ("1.234,56", &spain, "1234.56"), ("1,234.56", &spain, "1234.56"), ("1.234", &spain, "1234"), ("1.23", &spain, "1.23"), ("1,234", &spain, "1.234"), ("1,234", &us, "1234"), ("1.234.567", &us, "1234567"),
            (" -12,5 \r\n", &spain, "-12.5"), ("−7", &us, "-7"), ("1 234 567,8", &spain, "1234567.8"), ("42", &us, "42"), ("0", &us, "0"), (".5", &us, "0.5"),
            ("abc", &us, ""), ("", &us, ""), ("1e5", &us, ""), ("5 €", &us, ""), (".", &us, ""), ("-", &us, ""),
        ] {
            assert_eq!(paste(text, way), is, "{text:?}");
        }
        // In the middle of a calculation, and after an answer.
        let mut calc = typed("2+");
        assert!(calc.paste("3.5", &us) && calc.told(&us) == Some(Ok("5.5".into())));
        calc.press(Key::Equals);
        assert!(calc.paste("8", &us) && calc.says(&us) == "8" && !calc.paste("x", &us));
    }

    /// Any keys at all, in any order: no panic, and what shows can always be read.
    #[test]
    fn any_keys_are_survived() {
        let keys: Vec<char> = "0123456789..+-*/()%%=\u{8}00".chars().collect();
        let mut seed = 7u32;
        for _ in 0..3000 {
            let mut calc = Calc::default();
            for _ in 0..60 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                calc.press(Key::typed(keys[(seed >> 16) as usize % keys.len()]).unwrap());
                let way = Way::default();
                assert!(calc.told(&way) != Some(Err(Wrong::Unfinished)) && calc.text.len() <= LONG + 30, "{}", calc.text);
                _ = (calc.says(&way), calc.copied(&way), calc.asked(&way));
                assert!(calc.answer() != Some(Err(Wrong::Unfinished)), "{}", calc.text);
            }
        }
    }
}
