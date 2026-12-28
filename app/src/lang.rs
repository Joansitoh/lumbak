//! The language lumbak speaks, and the one its dates are in. What the user chose is made into two marks at the start and
//! when it changes ([`choose`]), and nothing asks Windows after that.
//!
//! Every text is written where it is used, in English and in Spanish: `say("Language", "Idioma")`. Any other language is
//! a file in `lang/`, a table from those English lines to its own, which goes inside the program and is read when that
//! language is chosen, once ([`Table`]). For the first two a text is one read, as it always was; for the others it is
//! looked up, and what isn't in the table is said in English. How to add one: `docs/LANGUAGES.md`.
//!
//! A text already painted doesn't follow by itself. When the language changes the loop makes the bars again, as for
//! another look, so whatever a bar keeps is followed with nobody having to remember it. What outlives a bar, and keeps
//! words, has to be told there (`Said::Chosen` in main.rs): the signs' words and the settings window.
use lumbak_core::calc::Way;
use lumbak_core::settings::Language;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::Globalization::{ENUM_DATE_FORMATS_FLAGS, GetDateFormatEx, GetLocaleInfoEx, GetTimeFormatEx, GetUserDefaultLCID, GetUserDefaultUILanguage, LOCALE_IMEASURE, LOCALE_SDECIMAL, LOCALE_SSHORTTIME, LOCALE_STHOUSAND, LOCALE_STIMEFORMAT, TIME_FORMAT_FLAGS, TIME_NOSECONDS};
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
use windows::core::{PCWSTR, w};

#[cfg(test)]
mod texts;

struct Marks {
    /// The one spoken, by its place in `Language::ALL`.
    spoken: AtomicUsize,
    /// Dates are written as the user's region has them: it is of the language spoken, or was not asked to be.
    region: AtomicBool,
}

const ENGLISH: usize = 0;
const SPANISH: usize = 1;

#[cfg(not(test))]
fn marks<T>(ask: impl FnOnce(&Marks) -> T) -> T {
    static MARKS: Marks = Marks { spoken: AtomicUsize::new(ENGLISH), region: AtomicBool::new(true) };
    ask(&MARKS)
}

/// The tests run at once, each in its thread: the language one chooses is only its own.
#[cfg(test)]
fn marks<T>(ask: impl FnOnce(&Marks) -> T) -> T {
    thread_local!(static MARKS: Marks = const { Marks { spoken: AtomicUsize::new(ENGLISH), region: AtomicBool::new(true) } });
    MARKS.with(ask)
}

/// The tables read so far: at most one for each language there is, kept until the program ends.
static TABLES: [OnceLock<Table>; Language::ALL.len()] = [const { OnceLock::new() }; Language::ALL.len()];

/// What there is of a language besides its number.
pub struct Tongue {
    /// Its name as those who speak it write it, for whoever reads only that one; and in the language spoken.
    pub own: &'static str,
    pub name: &'static str,
    /// Whose dates it brings, as Windows calls them.
    locale: PCWSTR,
    /// Its lines: none for the two written in the code.
    lines: &'static str,
}

/// Another language is another line here.
pub fn tongue(language: Language) -> Tongue {
    let told = |own, name, locale, lines| Tongue { own, name, locale, lines };
    match language {
        Language::Auto => told(say("Automatic", "Automático"), say("As Windows", "Como Windows"), PCWSTR::null(), ""),
        Language::En => told("English", say("English", "Inglés"), w!("en-US"), ""),
        Language::Es => told("Español", say("Spanish", "Español"), w!("es-ES"), ""),
        Language::PtBr => told("Português (Brasil)", say("Portuguese (Brazil)", "Portugués (Brasil)"), w!("pt-BR"), include_str!("../../lang/pt-br.txt")),
    }
}

/// Speak that one from now on. Whether anything is said or written otherwise than before.
pub fn choose(language: Language) -> bool {
    let (windows, region) = unsafe { (GetUserDefaultUILanguage(), GetUserDefaultLCID() as u16) };
    let (spoken, own) = (language.spoken(windows), language.keeps_region(region));
    let n = Language::ALL.iter().position(|l| l.0 == spoken).unwrap_or(ENGLISH);
    if n > SPANISH {
        TABLES[n].get_or_init(|| Table::read(tongue(spoken).lines));
    }
    marks(|m| (m.spoken.swap(n, Relaxed), m.region.swap(own, Relaxed))) != (n, own)
}

/// The text in the user's language: one of the two here, or what the table of another has for the English one.
pub fn say<T: Words>(english: T, spanish: T) -> T {
    match marks(|m| m.spoken.load(Relaxed)) {
        ENGLISH => english,
        SPANISH => spanish,
        n => match TABLES[n].get() {
            Some(table) => english.told(&spanish, table),
            None => english,
        },
    }
}

/// For what is written by a rule and not by a line: the amounts of money (`lumbak_core::ai::amount`).
// ponytail: another language writes them as English does ($1,234.50). The marks of each go in `Tongue` if that bothers anybody.
pub fn spanish() -> bool {
    marks(|m| m.spoken.load(Relaxed)) == SPANISH
}

/// What can be said: a text, one made with `format!`, or several together.
pub trait Words: Sized {
    fn told(self, spanish: &Self, table: &'static Table) -> Self;
}

impl Words for &str {
    fn told(self, spanish: &Self, table: &'static Table) -> Self {
        table.line(self, spanish).unwrap_or(self)
    }
}

impl Words for String {
    fn told(self, spanish: &Self, table: &'static Table) -> Self {
        table.line(&self, spanish).map(String::from).or_else(|| table.filled(&self)).unwrap_or(self)
    }
}

impl<T: Words, const N: usize> Words for [T; N] {
    fn told(self, spanish: &Self, table: &'static Table) -> Self {
        let mut spanish = spanish.iter();
        self.map(|text| match spanish.next() {
            Some(spanish) => text.told(spanish, table),
            None => text,
        })
    }
}

impl<A: Words, B: Words> Words for (A, B) {
    fn told(self, spanish: &Self, table: &'static Table) -> Self {
        (self.0.told(&spanish.0, table), self.1.told(&spanish.1, table))
    }
}

/// Between an English line and the Spanish one that tells which of two it is.
const WHICH: &str = " ← ";

/// The lines of a language, by the English ones. It holds no text: all of it is in the file, inside the program.
pub struct Table {
    lines: HashMap<&'static str, Line>,
    /// Those with holes to fill (`{name} is ready`), the ones with the most words first.
    holes: Vec<(&'static str, &'static str)>,
}

struct Line {
    said: &'static str,
    /// Where the Spanish is this, it is said like that: English has one word for what others have two ("All", of the
    /// monitors or of the drives).
    other: Option<(&'static str, &'static str)>,
}

impl Table {
    fn read(file: &'static str) -> Table {
        let (mut lines, mut holes) = (HashMap::<_, Line>::new(), Vec::new());
        for (english, which, said) in pairs(file) {
            match which {
                None => {
                    lines.entry(english).and_modify(|line| line.said = said).or_insert(Line { said, other: None });
                }
                Some(spanish) => lines.entry(english).or_insert(Line { said, other: None }).other = Some((spanish, said)),
            }
            // (With no word of its own it would take anything for it.)
            if english.contains('{') && words(english) > 0 {
                holes.push((english, said));
            }
        }
        lumbak_core::order::few(&mut holes, |(english, _)| std::cmp::Reverse(words(english)));
        Table { lines, holes }
    }

    fn line(&self, english: &str, spanish: &str) -> Option<&'static str> {
        let line = self.lines.get(english)?;
        Some(line.other.filter(|other| other.0 == spanish).map_or(line.said, |other| other.1))
    }

    /// A text that was made with `format!`, from the line it was made of: what is in its holes goes into ours.
    fn filled(&self, text: &str) -> Option<String> {
        self.holes.iter().find_map(|(english, said)| Some(fill(said, &found(text, english)?)))
    }
}

/// The lines of a file: English, which one of two if it says so, and what it is in that language. One line is the English
/// and the next one ours; the empty ones and those that start with `#` are for whoever reads it.
fn pairs(file: &str) -> impl Iterator<Item = (&str, Option<&str>, &str)> {
    let mut lines = file.lines().filter(|line| !line.is_empty() && !line.starts_with('#'));
    std::iter::from_fn(move || {
        let (english, said) = (lines.next()?, lines.next()?);
        let (english, which) = english.split_once(WHICH).map_or((english, None), |(english, spanish)| (english, Some(spanish)));
        Some((english, which, said))
    })
}

/// How much a line says out of its holes, in letters.
fn words(line: &str) -> usize {
    pieces(line).map(|(before, _)| before.chars().filter(|c| c.is_alphabetic()).count()).sum()
}

/// A line cut at its holes: what is before each, and its name (none after the last).
fn pieces(line: &str) -> impl Iterator<Item = (&str, Option<&str>)> {
    let mut rest = Some(line);
    std::iter::from_fn(move || {
        let line = rest.take()?;
        let Some((before, (hole, after))) = line.split_once('{').and_then(|(before, more)| Some((before, more.split_once('}')?))) else { return Some((line, None)) };
        rest = Some(after);
        Some((before, Some(hole)))
    })
}

/// What `text` has in each hole of `line`, if it was made of it.
fn found<'a>(text: &'a str, line: &'a str) -> Option<Vec<(&'a str, &'a str)>> {
    let (mut rest, mut hole, mut all) = (text, None, Vec::new());
    for (before, next) in pieces(line) {
        let Some(name) = hole else {
            (rest, hole) = (rest.strip_prefix(before)?, next);
            continue;
        };
        let (what, after) = if next.is_none() { (rest.strip_suffix(before)?, "") } else { rest.split_once(before)? };
        all.push((name, what));
        (rest, hole) = (after, next);
    }
    Some(all)
}

fn fill(line: &str, with: &[(&str, &str)]) -> String {
    pieces(line).flat_map(|(before, hole)| [before, hole.and_then(|name| with.iter().find(|w| w.0 == name)).map_or("", |w| w.1)]).collect()
}

/// Whose names and order dates have, as Windows calls it: the user's region (none), or the language's own.
pub fn locale() -> PCWSTR {
    if marks(|m| m.region.load(Relaxed)) { PCWSTR::null() } else { tongue(Language::ALL[marks(|m| m.spoken.load(Relaxed))].0).locale }
}

/// That time (none: now) as Windows writes it for the user. Whether the day has 12 hours or 24 is the region's habit in any
/// language: of the one chosen are only the letters after it.
pub fn time(at: Option<&SYSTEMTIME>, seconds: bool) -> String {
    let (mut text, mut how) = ([0u16; 80], [0u16; 80]);
    let at = at.map(std::ptr::from_ref);
    let n = unsafe {
        if marks(|m| m.region.load(Relaxed)) {
            GetTimeFormatEx(PCWSTR::null(), if seconds { TIME_FORMAT_FLAGS(0) } else { TIME_NOSECONDS }, at, None, Some(&mut text))
        } else {
            GetLocaleInfoEx(PCWSTR::null(), if seconds { LOCALE_STIMEFORMAT } else { LOCALE_SSHORTTIME }, Some(&mut how));
            GetTimeFormatEx(locale(), TIME_FORMAT_FLAGS(0), at, PCWSTR(how.as_ptr()), Some(&mut text))
        }
    };
    String::from_utf16_lossy(&text[..(n as usize).saturating_sub(1)]) // (it counts the 0 at the end)
}

/// Whether temperatures are told in Fahrenheit: where the user's region measures as the United States do. (Windows has no
/// setting for the degrees alone.) In any language: it is the region's habit.
pub fn fahrenheit() -> bool {
    let mut text = [0u16; 2];
    unsafe { GetLocaleInfoEx(PCWSTR::null(), LOCALE_IMEASURE, Some(&mut text)) > 0 && text[0] == u16::from(b'1') }
}

/// How the user's numbers are written, by their region: its decimal sign, and what goes between the thousands.
pub fn numbers() -> Way {
    let of = |what| {
        let mut text = [0u16; 8];
        let n = unsafe { GetLocaleInfoEx(PCWSTR::null(), what, Some(&mut text)) };
        String::from_utf16_lossy(&text[..(n as usize).saturating_sub(1)])
    };
    let (point, apart) = (of(LOCALE_SDECIMAL), of(LOCALE_STHOUSAND));
    Way { point: if point.is_empty() { ".".into() } else { point }, apart }
}

/// That day in the pattern of Windows' (`ddd`, `d MMM`), with the names of the user's language.
pub fn date(at: &SYSTEMTIME, how: PCWSTR) -> String {
    let mut text = [0u16; 80];
    let n = unsafe { GetDateFormatEx(locale(), ENUM_DATE_FORMATS_FLAGS(0), Some(at), how, Some(&mut text), None) };
    String::from_utf16_lossy(&text[..(n as usize).saturating_sub(1)]) // (it counts the 0 at the end)
}

/// That moment, in seconds since 1970, by the clock of where the user is.
pub fn local(then: i64) -> SYSTEMTIME {
    let ticks = (then.max(0) as u64 + 11_644_473_600) * 10_000_000;
    let (mut utc, mut at) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    unsafe {
        _ = FileTimeToSystemTime(&FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 }, &mut utc);
        _ = SystemTimeToTzSpecificLocalTime(None, &utc, &mut at);
    }
    at
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    fn table(file: &'static str) -> &'static Table {
        Box::leak(Box::new(Table::read(file)))
    }

    #[test]
    fn what_is_said_and_written_follows_the_choice() {
        let at = SYSTEMTIME { wYear: 2026, wMonth: 1, wDay: 5, wHour: 16, wMinute: 7, ..Default::default() };
        let region = unsafe { GetUserDefaultLCID() } as u16;
        for (language, said) in [(Language::En, "Language"), (Language::Es, "Idioma"), (Language::PtBr, "Idioma")] {
            choose(language);
            assert_eq!(say("Language", "Idioma"), said);
            // (What no table has.)
            assert_eq!(say("one", "uno"), if language == Language::Es { "uno" } else { "one" });
            assert_eq!(locale().is_null(), language.keeps_region(region));
            assert!(time(Some(&at), false).contains("07") && time(Some(&at), true).contains("00"));
            assert!(!choose(language), "chosen again, nothing is other");
        }
        choose(Language::Auto);
        assert!(locale().is_null());
    }

    #[test]
    fn the_english_line_finds_ours_and_the_spanish_one_says_which() {
        let table = table("# a note\r\nAll\r\nTodos\r\n\r\nAll ← Todas\r\nTodas as\r\nDisk\r\nDisco\r\n");
        assert_eq!(["Todos", "Todas"].map(|spanish| "All".told(&spanish, table)), ["Todos", "Todas as"]);
        assert_eq!(["All", "Fan"].told(&["Todas", "Ventilador"], table), ["Todas as", "Fan"]);
        assert_eq!(("Disk", "All").told(&("Disco", "Todos"), table), ("Disco", "Todos"));
    }

    #[test]
    fn what_is_in_the_holes_of_a_line_goes_into_ours() {
        let table = table("{free} free of {total}\n{total}, com {free} livres\n{name} is ready\n{name} está pronta\n{day}, {n}\n{n}, {day}\n");
        let told = |text: &str| text.to_string().told(&String::new(), table);
        assert_eq!(told("3 GB free of 1 TB"), "1 TB, com 3 GB livres");
        assert_eq!(told("Version 2 is ready"), "Version 2 está pronta");
        // (One with nothing but holes is not looked for: it would take this one.)
        assert_eq!(told("Ready, or not"), "Ready, or not");
    }

    /// Every table is of lines the program says: one whose English changed, or went, is told here. Those that are missing
    /// are said in English and only counted: `cargo test -p lumbak translated -- --nocapture` lists them.
    #[test]
    fn what_is_translated_is_what_is_said() {
        let said = texts::all();
        let pairs_said: HashSet<(&str, &str)> = said.iter().map(|s| (&s.english[..], &s.spanish[..])).collect();
        let mut english: Vec<&str> = said.iter().map(|s| &s.english[..]).collect();
        let mut seen = HashSet::new();
        english.retain(|line| seen.insert(*line));
        assert!(english.len() > 300, "the source is read");
        for (language, code, _) in Language::ALL.into_iter().skip(SPANISH + 1) {
            let file = tongue(language).lines;
            let count = file.lines().filter(|line| !line.is_empty() && !line.starts_with('#')).count();
            assert!(count > 0 && count.is_multiple_of(2), "{code}: a line has no pair");
            let mut have = HashSet::new();
            for (line, which, ours) in pairs(file) {
                assert!(seen.contains(line) && which.is_none_or(|which| pairs_said.contains(&(line, which))), "{code}: nobody says \"{line}\" ({which:?})");
                assert!(have.insert((line, which)), "{code}: \"{line}\" is there twice");
                let holes = |line| pieces(line).filter_map(|(_, hole)| hole).collect::<HashSet<_>>();
                assert_eq!(holes(line), holes(ours), "{code}: \"{line}\"");
            }
            let missing: Vec<_> = said.iter().filter(|s| !have.contains(&(&s.english[..], None)) && seen.remove(&s.english[..])).collect();
            println!("{code}: {} of {} texts", english.len() - missing.len(), english.len());
            for s in &missing {
                println!("  missing: \"{}\" (\"{}\"), {}", s.english, s.spanish, s.file.file_name().unwrap_or_default().display());
                seen.insert(&s.english);
            }
        }
    }

    /// Of the lines with holes each is found by its own words, and by no other's.
    #[test]
    fn a_line_with_holes_is_not_taken_for_another() {
        let with = HashMap::from([("name", "Claude"), ("app", "Claude Code"), ("code", "503"), ("status", "503"), ("free", "120 GB"), ("total", "1.0 TB"), ("many", "4"), ("version", "10.20.30-nightly.5")]);
        for language in Language::ALL.map(|l| l.0) {
            let table = table(tongue(language).lines);
            for (english, ours) in &table.holes {
                let holes: Vec<_> = pieces(english).filter_map(|(_, hole)| hole).map(|hole| (hole, *with.get(hole).unwrap_or(&"7"))).collect();
                assert_eq!(table.filled(&fill(english, &holes)), Some(fill(ours, &holes)));
            }
        }
    }
}
