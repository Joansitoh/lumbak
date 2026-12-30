//! The user's calendar: things on a day, some at a time of it, some with a reminder. They are in a file of their own, and nowhere
//! else: what one says is never told in an error or a log. And what a line says of when, in the three languages at once ([`read`]).
use crate::month::{self, Date};
use crate::search::fold;
use crate::store::{self, Value};
use std::io;
use std::ops::Range;
use std::path::Path;

const FILE: &str = "agenda.toml";
/// The most there can be, and how long each, in letters.
const MOST: usize = 2000;
pub const LONG: usize = 200;
/// The minute of its day what has no time is reminded of.
const MORNING: u16 = 9 * 60;

/// A day, and the minute of it: the clock on the wall, whatever zone it is in.
pub type Moment = (Date, u16);

/// (With no `Debug`, as all of these: it is what the user writes.)
#[derive(Clone, PartialEq)]
pub struct Thing {
    pub id: u32,
    pub day: Date,
    /// Of the day. None: it is for the whole of it.
    pub minute: Option<u16>,
    pub text: String,
    pub done: bool,
    pub remind: bool,
}

#[derive(Default)]
pub struct Agenda {
    pub things: Vec<Thing>,
    last: u32,
    /// There is a file, and nothing could be read of it, as in [`Notes`](crate::notes::Notes::unread).
    pub unread: bool,
}

/// When what is on that day at that minute is reminded of.
pub fn rings(day: Date, minute: Option<u16>) -> Moment {
    (day, minute.unwrap_or(MORNING))
}

impl Agenda {
    pub fn load(dir: &Path) -> Agenda {
        let (table, mut agenda) = (store::load(dir, FILE), Agenda::default());
        agenda.unread = table == store::Table::default() && std::fs::metadata(dir.join(FILE)).is_ok_and(|file| file.len() > 0);
        for of in table.lists("thing") {
            // (Whatever else is wrong in it, what it says is kept.)
            let Some(text) = of.last() else { continue };
            let has = |n: usize| of.get(n).is_some_and(|flag| flag == "x") && n + 1 < of.len();
            let id = of[0].parse().ok().filter(|id| *id < u32::MAX && agenda.things.iter().all(|t| t.id != *id)).unwrap_or(agenda.last + 1);
            agenda.last = agenda.last.max(id);
            let day = of.get(1).and_then(|day| {
                let mut parts = day.splitn(3, '-').map(|part| part.parse::<i32>().ok());
                valid(parts.next()??, parts.next()??, parts.next()??)
            });
            let minute = of.get(2).and_then(|minute| minute.parse().ok()).filter(|minute| *minute < 24 * 60);
            agenda.things.push(Thing { id, day: day.unwrap_or(month::date(0)), minute, text: text.clone(), done: has(3), remind: has(4) });
        }
        agenda
    }

    pub fn save(&self, dir: &Path) -> io::Result<()> {
        let flag = |on: bool| if on { "x" } else { "" }.to_string();
        let lines: Vec<(String, Value)> = self.things.iter().enumerate().map(|(i, t)| {
            let day = format!("{:04}-{:02}-{:02}", t.day.year, t.day.month, t.day.day);
            (format!("thing-{i}"), Value::List(vec![t.id.to_string(), day, t.minute.map_or(String::new(), |m| m.to_string()), flag(t.done), flag(t.remind), t.text.clone()]))
        }).collect();
        store::save(dir, FILE, &lines.iter().map(|(key, value)| (&**key, value.clone())).collect::<Vec<_>>())
    }

    /// What was written while the file couldn't be read joins what it had.
    pub fn joins(&mut self, read: Agenda) {
        let own = std::mem::replace(self, read);
        for mut thing in own.things {
            self.last += 1;
            thing.id = self.last;
            self.things.push(thing);
        }
    }

    /// Which one it is now. None: it says nothing, or there are too many.
    pub fn add(&mut self, day: Date, minute: Option<u16>, text: &str, remind: bool) -> Option<u32> {
        let text: String = text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(LONG).collect();
        if text.is_empty() || self.things.len() >= MOST {
            return None;
        }
        self.last += 1;
        self.things.push(Thing { id: self.last, day, minute, text, done: false, remind });
        Some(self.last)
    }

    /// Done, or not yet after all.
    pub fn turn(&mut self, id: u32) {
        self.things.iter_mut().filter(|t| t.id == id).for_each(|t| t.done = !t.done);
    }

    pub fn drop(&mut self, id: u32) {
        self.things.retain(|t| t.id != id);
    }

    /// Those whose time has come, which are not to be told again. (What is done needs no telling.)
    pub fn due(&mut self, now: Moment) -> Vec<&Thing> {
        let due = self.things.iter_mut().filter(|t| t.remind && !t.done && rings(t.day, t.minute) <= now);
        due.map(|t| { t.remind = false; &*t }).collect()
    }
}

// ---- What a line says

/// A line, without what it says of when.
#[derive(Clone, PartialEq)]
pub struct Read {
    pub text: String,
    pub day: Option<Date>,
    pub minute: Option<u16>,
}

/// What they stand after, and go with them.
const LEADS: &str = "on the next this for by el este esta proximo proxima para na dia";
/// After one of these it is said of something else, or of every one there is: "the notes of friday", "every monday", "Black Friday".
const OF: &str = "de del do da";
const EVERY: &str = "every each cada los todo todos toda todas black";
/// What may follow a number that is a day or an hour: any other word is what there are so many of.
const AFTER: &str = "with for to and at in on con para en y com em e a";
/// From Monday on: whole, short, and those that are words of their own too.
const DAYS: [[&str; 3]; 7] = [
    ["monday lunes segunda-feira", "mon lun", "segunda seg"],
    ["tuesday martes terca-feira", "tue tues", "terca ter mar"],
    ["wednesday miercoles quarta-feira", "wed mie", "quarta qua"],
    ["thursday jueves quinta-feira", "thu thur thurs jue", "quinta qui"],
    ["friday viernes sexta-feira", "fri vie", "sexta sex"],
    ["saturday sabado", "sab", "sat"],
    ["sunday domingo", "", "sun dom"],
];
const MONTHS: [&str; 12] = [
    "january enero janeiro jan ene",
    "february febrero fevereiro feb fev",
    "march marzo marco mar",
    "april abril apr abr",
    "may mayo maio",
    "june junio junho jun",
    "july julio julho jul",
    "august agosto aug",
    "september septiembre setiembre setembro sep sept",
    "october octubre outubro oct",
    "november noviembre novembro nov",
    "december diciembre dezembro dec dic dez",
];

/// Whether a word is one of those. (Looked up in a list: a comparison for each took twice the program.)
#[inline(never)]
fn one(word: &str, of: &str) -> bool {
    !word.is_empty() && of.split(' ').any(|one| one == word)
}

/// The words of a line, as they are and as they are compared.
struct Words<'a> {
    raw: Vec<&'a str>,
    said: Vec<String>,
    /// Where the time was, once it is out.
    cut: Option<usize>,
}

impl Words<'_> {
    /// The one there, or nothing: before the first, or after the last.
    fn at(&self, i: usize) -> &str {
        self.said.get(i).map_or("", |word| word)
    }

    fn before(&self, i: usize) -> &str {
        i.checked_sub(1).map_or("", |i| self.at(i))
    }

    /// Nothing comes there but the time.
    fn over(&self, i: usize) -> bool {
        i >= self.said.len() || self.cut == Some(i)
    }

    /// What comes there isn't what the number before it counts.
    fn apart(&self, i: usize) -> bool {
        self.over(i) || one(self.at(i), AFTER)
    }

    fn take(&mut self, of: Range<usize>) {
        self.raw.drain(of.clone());
        self.said.drain(of);
    }
}

/// What a line says of when, and the rest of it: "Dentist tomorrow 15:00", "Cena con Maya el viernes a las 20". What isn't sure to be
/// a day or a time stays in the text.
pub fn read(line: &str, today: Date) -> Read {
    let raw: Vec<&str> = line.split_whitespace().collect();
    let said = raw.iter().map(|word| fold(word).trim_matches([',', '.', ';', ':', '!', '?', '(', ')']).to_string()).collect();
    let mut words = Words { raw, said, cut: None };
    let mut minute = None;
    if let Some((of, at)) = time(&words) {
        words.cut = Some(of.start);
        words.take(of);
        minute = Some(at);
    }
    let mut day = None;
    if let Some((of, at)) = (0..words.said.len()).find_map(|i| date(&words, i, today)) {
        words.take(of);
        day = Some(at);
    }
    let text = words.raw.join(" ");
    let text = text.trim_matches([' ', ',', ';', ':', '-', '–']);
    // (With nothing else in it, it is what it is called.)
    Read { text: if text.is_empty() { line.trim() } else { text }.into(), day, minute }
}

/// The first time there is.
fn time(words: &Words) -> Option<(Range<usize>, u16)> {
    for i in 0..words.said.len() {
        let raw = words.raw[i].to_lowercase();
        let (lead, sure) = match (words.at(i), words.at(i + 1)) {
            ("a", "las" | "la") => (2, true),
            ("at", _) => (1, false),
            // (The one with its accent; without it, only before what is a time by itself.)
            ("as", _) if raw != "as" => (1, true),
            _ => (0, false),
        };
        let from = i + lead;
        let Some((mut to, hour, minute, half)) = clock(words, from) else { continue };
        let zero = words.at(from).starts_with('0');
        if !(minute.is_some() || half.is_some() || lead > 0 && (sure || words.apart(to) || when(words, to)) || words.at(to - 1).ends_with(['h', 's']) && hour >= 7) {
            continue;
        }
        let mut minute = minute.unwrap_or(0);
        if lead > 0 && minute == 0 && one(words.at(to), "y e") && let Some(more) = match words.at(to + 1) { "media" | "meia" => Some(30), "cuarto" => Some(15), _ => None } {
            (minute, to) = (more, to + 2);
        }
        // From one time to another, or a quarter to it: this reads neither.
        if words.at(to) == "menos" || one(words.at(to), "- – to a ate until hasta") && words.at(to + 1).starts_with(|c: char| c.is_ascii_digit()) {
            return None;
        }
        let part = match (words.at(to), words.at(to + 1)) {
            ("de", "la") | ("in", "the") => 2,
            ("da", _) => 1,
            _ => 0,
        };
        let late = match words.at(to + part) {
            word if part > 0 && one(word, "manana manha morning madrugada") => Some(false),
            word if part > 0 && hour != 12 && one(word, "tarde noche noite afternoon evening") => Some(true),
            _ => None,
        };
        to += if late.is_some() { part + 1 } else { 0 };
        let hour = match half.or(late) {
            Some(late) if hour <= 12 => hour % 12 + if late { 12 } else { 0 },
            // ("At 3" is in the afternoon; "03:00" isn't.)
            None if lead > 0 && !zero && (1..7).contains(&hour) => hour + 12,
            _ => hour,
        };
        return Some((i..to, hour * 60 + minute));
    }
    None
}

/// Whether a day is said there.
fn when(words: &Words, i: usize) -> bool {
    one(words.at(i), "today tomorrow hoy manana hoje amanha") || weekday(words.at(i)).is_some_and(|(_, sure)| sure)
}

/// A time as a number says it: up to which word, its hour, its minutes, and whether it says that it is after noon.
fn clock(words: &Words, i: usize) -> Option<(usize, u16, Option<u16>, Option<bool>)> {
    let word = words.at(i);
    let digits = word.bytes().take_while(u8::is_ascii_digit).count();
    let hour: u16 = word.get(..digits).filter(|_| digits <= 2)?.parse().ok().filter(|hour| *hour < 24)?;
    let mut rest = &word[digits..];
    let minutes = rest.strip_prefix([':', 'h']).filter(|rest| rest.len() >= 2 && rest.is_char_boundary(2) && rest.as_bytes()[..2].iter().all(u8::is_ascii_digit));
    let minute = minutes.and_then(|minutes| minutes[..2].parse().ok());
    if let Some(minutes) = minutes {
        rest = &minutes[2..];
    }
    let mut to = i + 1;
    if rest.is_empty() && one(words.at(to), "am pm a.m p.m h hs hrs") {
        (rest, to) = (words.at(to), to + 1);
    }
    let half = match rest {
        "am" | "a.m" => Some(false),
        "pm" | "p.m" => Some(true),
        "" | "h" | "hs" | "hrs" => None,
        _ => return None,
    };
    (minute.is_none_or(|minute| minute < 60) && (half.is_none() || (1..13).contains(&hour))).then_some((to, hour, minute, half))
}

/// The day that is said there, with all that goes with it.
fn date(words: &Words, i: usize, today: Date) -> Option<(Range<usize>, Date)> {
    let after = |days: i64| month::date(month::days(today) + days);
    let before = words.before(i);
    let (mut to, day) = match (words.at(i), words.at(i + 1), words.at(i + 2)) {
        (word, ..) if one(word, "today hoy hoje") => (i + 1, today),
        ("day", "after", "tomorrow") | ("depois", "de", "amanha") => (i + 3, after(2)),
        ("pasado", "manana", _) => (i + 2, after(2)),
        ("tomorrow" | "amanha", ..) => (i + 1, after(1)),
        // (The other one is the morning.)
        ("manana", ..) if !one(before, "la esta una") => (i + 1, after(1)),
        _ => named(words, i, today).or_else(|| numbered(words, i, today))?,
    };
    let mut from = i;
    if one(before, OF) {
        // ("At 3 of tomorrow" is of the time, which is out.)
        if words.cut != Some(i - 1) {
            return None;
        }
        from -= 1;
    } else if one(before, EVERY) {
        return None;
    }
    if words.at(to) == "que" && one(words.at(to + 1), "viene vem") {
        to += 2;
    }
    while from > 0 && (one(words.at(from - 1), LEADS) || words.at(from - 1) == "no" && one(words.at(from), "dia sabado domingo")) {
        from -= 1;
    }
    Some((from..to, day))
}

fn weekday(word: &str) -> Option<(u8, bool)> {
    (0..).zip(&DAYS).find_map(|(n, [whole, short, odd])| if one(word, whole) || one(word, short) { Some((n, true)) } else { one(word, odd).then_some((n, false)) })
}

/// A day of the week, the next there is; and with a number, the next that is both.
fn named(words: &Words, i: usize, today: Date) -> Option<(usize, Date)> {
    let (name, mut sure) = weekday(words.at(i))?;
    let mut to = i + 1;
    if words.at(to) == "feira" {
        (to, sure) = (to + 1, true);
    }
    if words.at(to) == "santo" {
        return None;
    }
    let more = to + usize::from(one(words.at(to), "the dia"));
    if let Some((to, day)) = dated(words, more, today) {
        return Some((to, day));
    }
    let next = (1..8).map(|n| month::date(month::days(today) + n)).find(|day| month::weekday(*day) == name)?;
    if let Some(number) = number(words.at(more)).or(ordinal(words.at(more))).filter(|_| words.apart(more + 1)) {
        let both = (0..400).map(|n| month::date(month::days(today) + n)).find(|day| day.day == number && month::weekday(*day) == name);
        return both.map(|day| (more + 1, day));
    }
    let asked = one(words.before(i), "on next proximo proxima na") && words.apart(to);
    (sure || asked || words.cut == Some(to)).then_some((to, next))
}

/// A number that is a day: "the 25th", "el 25", "25/12", "25 dec".
fn numbered(words: &Words, i: usize, today: Date) -> Option<(usize, Date)> {
    let (word, before) = (words.at(i), words.before(i));
    if let Some(found) = dated(words, i, today) {
        return Some(found);
    }
    let led = one(before, "on the el dia");
    if let Some((day, rest)) = word.split_once('/') {
        let (month, year) = rest.split_once('/').map_or((rest, None), |(month, year)| (month, Some(year)));
        let (day, month) = (day.parse::<i32>().ok()?, month.parse::<i32>().ok()?);
        // (Part of something; or always.)
        if year.is_none() && !led && words.cut != Some(i + 1) && (day < month && month <= 4 || (day, month) == (24, 7)) {
            return None;
        }
        let (day, month) = if month > 12 { (month, day) } else { (day, month) };
        let found = match year {
            Some(year) => valid(year.parse::<i32>().ok().map(|y| if y < 100 { y + 2000 } else { y })?, month, day),
            None => yearly(month, day, today),
        };
        return found.map(|day| (i + 1, day));
    }
    let apart = words.apart(i + 1);
    let day = match (ordinal(word), number(word)) {
        (Some(day), _) if apart => day,
        (_, Some(day)) if before == "dia" || before == "el" && (apart || i == 1) || before == "on" && apart || words.cut == Some(i + 1) => day,
        _ => return None,
    };
    let (mut year, mut month) = (today.year, today.month);
    for _ in 0..12 {
        if let Some(day) = valid(year, month.into(), day.into()).filter(|day| *day >= today) {
            return Some((i + 1, day));
        }
        (year, month) = month::next(year, month);
    }
    None
}

/// A day with its month: "25 dec", "25 de diciembre de 2026", "December 25th".
fn dated(words: &Words, i: usize, today: Date) -> Option<(usize, Date)> {
    let month = |word: &str| (1..).zip(MONTHS).find(|(_, all)| one(word, all)).map(|(n, _)| n);
    let day = |word: &str| number(word).or(ordinal(word)).map(i32::from);
    let (mut to, day, month) = if let Some(day) = day(words.at(i)) {
        let of = usize::from(one(words.at(i + 1), "de of"));
        let name = words.at(i + 1 + of);
        // (Three that are English words by themselves.)
        let odd = match name { "ago" => Some(8), "set" => Some(9), "out" => Some(10), _ => None }.filter(|_| words.at(i + 1) == "de");
        (i + 2 + of, day, month(name).or(odd)?)
    } else {
        let (month, day) = (month(words.at(i))?, day(words.at(i + 1))?);
        if i > 0 && !words.apart(i + 2) {
            return None;
        }
        (i + 2, day, month)
    };
    let of = usize::from(words.at(to) == "de");
    let year = words.at(to + of).parse::<i32>().ok().filter(|year| (1900..2200).contains(year));
    if year.is_some() {
        to += of + 1;
    }
    let found = match year {
        Some(year) => valid(year, month, day),
        None => yearly(month, day, today),
    };
    found.map(|day| (to, day))
}

fn number(word: &str) -> Option<u8> {
    word.parse().ok().filter(|n| (1..32).contains(n) && word.len() <= 2)
}

fn ordinal(word: &str) -> Option<u8> {
    ["st", "nd", "rd", "th"].iter().find_map(|end| number(word.strip_suffix(end)?))
}

/// That day, if there is one.
fn valid(year: i32, month: i32, day: i32) -> Option<Date> {
    let of = Date { year, month: month.try_into().ok()?, day: day.try_into().ok()? };
    ((1..=9999).contains(&year) && (1..13).contains(&month) && month::date(month::days(of)) == of).then_some(of)
}

/// The next one there is of a day that comes each year, or each four.
fn yearly(month: i32, day: i32, today: Date) -> Option<Date> {
    (today.year..today.year + 9).filter_map(|year| valid(year, month, day)).find(|day| *day >= today)
}

#[cfg(test)]
mod tests;
