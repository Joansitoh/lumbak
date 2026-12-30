//! The language lumbak speaks, and the one its dates are in. What the user chose is made into two marks at the start and
//! when it changes ([`choose`]), and nothing asks Windows after that.
//!
//! Every text is written where it is used, in English and in Spanish: `say("Language", "Idioma")`. Any other language is
//! a file in `lang/`, a table from those English lines to its own, which goes packed inside the program (`tongues` in app/build.rs)
//! and is unpacked when that language is chosen, once ([`Table`]). For the first two a text is one read, as it always was; for the others it is
//! looked up, and what isn't in the table is said in English. How to add one: `docs/LANGUAGES.md`.
//!
//! A text already painted doesn't follow by itself. When the language changes the loop makes the bars again, as for
//! another look, so whatever a bar keeps is followed with nobody having to remember it. What outlives a bar, and keeps
//! words, has to be told there (`Said::Chosen` in `run/options.rs`): the signs' words and the settings window.
use lumbak_core::calc::Way;
use lumbak_core::settings::{Hours, Language};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering::Relaxed};
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::Globalization::{ENUM_DATE_FORMATS_FLAGS, GetDateFormatEx, GetLocaleInfoEx, GetTimeFormatEx, GetUserDefaultLCID, GetUserDefaultUILanguage, LOCALE_IMEASURE, LOCALE_S1159, LOCALE_S2359, LOCALE_SDECIMAL, LOCALE_SSHORTTIME, LOCALE_STHOUSAND, LOCALE_STIMEFORMAT, TIME_FORMAT_FLAGS};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
use windows::core::{PCWSTR, w};

#[cfg(test)]
mod texts;

struct Marks {
    /// The one spoken, by its place in `Language::ALL`.
    spoken: AtomicUsize,
    /// Dates are written as the user's region has them: it is of the language spoken, or was not asked to be.
    region: AtomicBool,
    /// The [`Hours`] of a day, by their number.
    hours: AtomicU8,
}

const ENGLISH: usize = 0;
const SPANISH: usize = 1;

#[cfg(not(test))]
fn marks<T>(ask: impl FnOnce(&Marks) -> T) -> T {
    static MARKS: Marks = Marks { spoken: AtomicUsize::new(ENGLISH), region: AtomicBool::new(true), hours: AtomicU8::new(0) };
    ask(&MARKS)
}

/// The tests run at once, each in its thread: the language one chooses is only its own.
#[cfg(test)]
fn marks<T>(ask: impl FnOnce(&Marks) -> T) -> T {
    thread_local!(static MARKS: Marks = const { Marks { spoken: AtomicUsize::new(ENGLISH), region: AtomicBool::new(true), hours: AtomicU8::new(0) } });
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
}

// (`OURS`, the lines of each by its code, and `KEYS`, the English ones they are of.)
include!(concat!(env!("OUT_DIR"), "/tongues.rs"));

/// Another language is another line here.
pub fn tongue(language: Language) -> Tongue {
    let told = |own, name, locale| Tongue { own, name, locale };
    match language {
        Language::Auto => told(say("Automatic", "Automático"), say("As Windows", "Como Windows"), PCWSTR::null()),
        Language::En => told("English", say("English", "Inglés"), w!("en-US")),
        Language::Es => told("Español", say("Spanish", "Español"), w!("es-ES")),
        Language::PtBr => told("Português (Brasil)", say("Portuguese (Brazil)", "Portugués (Brasil)"), w!("pt-BR")),
        Language::Ca => told("Català", say("Catalan", "Catalán"), w!("ca-ES")),
        Language::Fr => told("Français", say("French", "Francés"), w!("fr-FR")),
        Language::De => told("Deutsch", say("German", "Alemán"), w!("de-DE")),
        Language::It => told("Italiano", say("Italian", "Italiano"), w!("it-IT")),
        Language::Nl => told("Nederlands", say("Dutch", "Neerlandés"), w!("nl-NL")),
        Language::Pl => told("Polski", say("Polish", "Polaco"), w!("pl-PL")),
        Language::Cs => told("Čeština", say("Czech", "Checo"), w!("cs-CZ")),
        Language::Ru => told("Русский", say("Russian", "Ruso"), w!("ru-RU")),
        Language::Uk => told("Українська", say("Ukrainian", "Ucraniano"), w!("uk-UA")),
        Language::Tr => told("Türkçe", say("Turkish", "Turco"), w!("tr-TR")),
        Language::Ja => told("日本語", say("Japanese", "Japonés"), w!("ja-JP")),
        Language::Ko => told("한국어", say("Korean", "Coreano"), w!("ko-KR")),
        Language::ZhCn => told("简体中文", say("Chinese (Simplified)", "Chino (simplificado)"), w!("zh-CN")),
        Language::ZhTw => told("繁體中文", say("Chinese (Traditional)", "Chino (tradicional)"), w!("zh-TW")),
    }
}

/// Speak that one from now on. Whether anything is said or written otherwise than before.
pub fn choose(language: Language) -> bool {
    let (windows, region) = unsafe { (GetUserDefaultUILanguage(), GetUserDefaultLCID() as u16) };
    let (spoken, own) = (language.spoken(windows), language.keeps_region(region));
    let n = Language::ALL.iter().position(|l| l.0 == spoken).unwrap_or(ENGLISH);
    if n > SPANISH {
        TABLES[n].get_or_init(|| Table::of(spoken.code()));
    }
    marks(|m| (m.spoken.swap(n, Relaxed), m.region.swap(own, Relaxed))) != (n, own)
}

/// Count the hours so from now on.
pub fn count(hours: Hours) {
    marks(|m| m.hours.store(hours as u8, Relaxed));
}

/// The day goes in two halves of twelve hours.
pub fn halves() -> bool {
    match marks(|m| m.hours.load(Relaxed)) {
        0 => counted(&pattern(LOCALE_SSHORTTIME)).contains('h'),
        n => n == Hours::Twelve as u8,
    }
}

/// How the user's region writes a time, as Windows calls it.
fn pattern(which: u32) -> String {
    let mut how = [0u16; 80];
    let n = unsafe { GetLocaleInfoEx(PCWSTR::null(), which, Some(&mut how)) };
    String::from_utf16_lossy(&how[..(n as usize).saturating_sub(1)])
}

/// Such a pattern without what it has between quotes, which is written as it is.
fn counted(how: &str) -> String {
    how.split('\'').step_by(2).collect()
}

/// That pattern with the day in halves, or whole: what else it has stays as it is.
fn recount(how: &str, halves: bool) -> String {
    let plain = counted(how);
    if plain.contains('h') == halves {
        return how.into();
    }
    // (What is between quotes is of the odd pieces.)
    let mut all: Vec<String> = how.split('\'').map(String::from).collect();
    for piece in all.iter_mut().step_by(2) {
        *piece = if halves { piece.replace("HH", "h").replace('H', "h") } else { piece.replace('h', "H").replace('t', "") };
    }
    let how = all.join("'");
    if halves && !plain.contains('t') { how + " tt" } else { how.trim().into() }
}

/// That pattern with `letters` written in it, where it asks for Windows' own.
fn lettered(how: &str, letters: &str) -> String {
    let pieces = how.split('\'').enumerate().map(|(i, piece)| if i % 2 == 0 { piece.replace("tt", "t").replace('t', &format!("'{letters}'")) } else { piece.into() });
    pieces.collect::<Vec<_>>().join("'")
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

/// The lines of a language, by the English ones.
pub struct Table {
    lines: HashMap<&'static str, Line>,
    /// Those with holes to fill (`{name} is ready`), the ones with the most words first.
    holes: Vec<(&'static str, &'static str)>,
}

struct Line {
    said: &'static str,
    /// Where the Spanish is this, it is said like that: English has one word for what others have two ("All", of the
    /// monitors or of the drives).
    others: Vec<(&'static str, &'static str)>,
}

impl Table {
    /// The one of the language of that code, unpacked: its text stays until the program ends, some 100 KB. (Of one that is not there
    /// all is said in English.)
    fn of(code: &str) -> Table {
        let text = |packed| -> &'static str { lumbak_compose::unpack(packed).ok().and_then(|text| String::from_utf8(text).ok()).unwrap_or_default().leak() };
        let ours = OURS.iter().find(|ours| ours.0 == code).map_or("", |ours| text(ours.1));
        Table::read(text(KEYS).lines().zip(ours.lines()).filter(|(_, ours)| !ours.is_empty()).map(|(english, ours)| which(english, ours)))
    }

    fn read(pairs: impl Iterator<Item = (&'static str, Option<&'static str>, &'static str)>) -> Table {
        let (mut lines, mut holes) = (HashMap::<_, Line>::new(), Vec::new());
        for (english, which, said) in pairs {
            match which {
                None => {
                    lines.entry(english).and_modify(|line| line.said = said).or_insert(Line { said, others: Vec::new() });
                }
                Some(spanish) => lines.entry(english).or_insert(Line { said: english, others: Vec::new() }).others.push((spanish, said)),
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
        Some(line.others.iter().find(|other| other.0 == spanish).map_or(line.said, |other| other.1))
    }

    /// A text that was made with `format!`, from the line it was made of: what is in its holes goes into ours.
    fn filled(&self, text: &str) -> Option<String> {
        self.holes.iter().find_map(|(english, said)| Some(fill(said, &found(text, english)?)))
    }
}

/// An English line, which one of two if it says so, and ours.
fn which<'a>(english: &'a str, said: &'a str) -> (&'a str, Option<&'a str>, &'a str) {
    let (english, which) = english.split_once(WHICH).map_or((english, None), |(english, spanish)| (english, Some(spanish)));
    (english, which, said)
}

/// The lines of a file: English, which one of two if it says so, and what it is in that language. One line is the English
/// and the next one ours; the empty ones and those that start with `#` are for whoever reads it.
#[cfg(test)]
fn pairs(file: &str) -> impl Iterator<Item = (&str, Option<&str>, &str)> {
    let mut lines = file.lines().filter(|line| !line.is_empty() && !line.starts_with('#'));
    std::iter::from_fn(move || Some(which(lines.next()?, lines.next()?)))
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

/// That time (none: now) as Windows writes it for the user. Whether the day has 12 hours or 24 is what they chose, or the region's habit in
/// any language: of the one chosen are only the letters after it.
pub fn time(at: Option<&SYSTEMTIME>, seconds: bool) -> String {
    let how = pattern(if seconds { LOCALE_STIMEFORMAT } else { LOCALE_SSHORTTIME });
    let mut how = recount(&how, halves());
    // (Many a region that counts to 24 has no letters for the halves: chosen here, ten in the morning and at night were the same.)
    if marks(|m| m.hours.load(Relaxed)) == Hours::Twelve as u8 {
        let hour = at.map_or_else(|| unsafe { GetLocalTime() }.wHour, |at| at.wHour);
        let (which, letters) = if hour < 12 { (LOCALE_S1159, "AM") } else { (LOCALE_S2359, "PM") };
        if unsafe { GetLocaleInfoEx(locale(), which, None) } <= 1 {
            how = lettered(&how, letters);
        }
    }
    let how: Vec<u16> = how.encode_utf16().chain([0]).collect();
    let mut text = [0u16; 80];
    let n = unsafe { GetTimeFormatEx(locale(), TIME_FORMAT_FLAGS(0), at.map(std::ptr::from_ref), PCWSTR(how.as_ptr()), Some(&mut text)) };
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

/// The languages the tests that lay things out go through: ours, the ones with the longest words and one with no spaces.
/// With `LUMBAK_LANGUAGES=all`, or some of their codes, those: for when a table changes.
#[cfg(test)]
pub fn measured() -> Vec<(Language, &'static str, u16)> {
    let asked = std::env::var("LUMBAK_LANGUAGES").unwrap_or_else(|_| "en es pt-br de ru ja".into());
    Language::ALL.into_iter().filter(|l| asked == "all" || asked.split(' ').any(|code| code == l.1)).collect()
}

/// Whether that text has the room it takes. With `LUMBAK_CUT` naming a file it always has, and those that don't go there, a line each: its
/// language, what it takes, what there is and the text. (To see at once all that a new table has too long.)
#[cfg(test)]
pub fn fits(what: &str, takes: f32, room: f32) -> bool {
    let Some(path) = std::env::var_os("LUMBAK_CUT").filter(|_| takes > room) else { return takes <= room };
    let line = format!("{}\t{takes:.0}\t{room:.0}\t{}\n", Language::ALL[marks(|m| m.spoken.load(Relaxed))].1, what.replace('\n', " "));
    std::fs::OpenOptions::new().append(true).create(true).open(path).and_then(|mut file| std::io::Write::write_all(&mut file, line.as_bytes())).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    fn table(file: &'static str) -> &'static Table {
        Box::leak(Box::new(Table::read(pairs(file))))
    }

    fn file(code: &str) -> &'static str {
        std::fs::read_to_string(format!("{}/../lang/{code}.txt", env!("CARGO_MANIFEST_DIR"))).unwrap_or_else(|e| panic!("{code}: {e}")).leak()
    }

    #[test]
    fn the_day_is_counted_in_halves_or_whole_as_it_is_chosen() {
        for (how, halves, whole) in [
            ("H:mm", "h:mm tt", "H:mm"),
            ("HH:mm:ss", "h:mm:ss tt", "HH:mm:ss"),
            ("h:mm tt", "h:mm tt", "H:mm"),
            ("hh:mm:ss tt", "hh:mm:ss tt", "HH:mm:ss"),
            ("tth:mm", "tth:mm", "H:mm"),
            ("HH 'h' mm", "h 'h' mm tt", "HH 'h' mm"),
        ] {
            assert_eq!([recount(how, true), recount(how, false)], [halves, whole], "{how}");
        }
        assert_eq!([lettered("h:mm tt", "PM"), lettered("h 'tt' mm t", "AM")], ["h:mm 'PM'", "h 'tt' mm 'AM'"]);
        let at = SYSTEMTIME { wYear: 2026, wMonth: 12, wDay: 30, wHour: 15, wMinute: 7, ..Default::default() };
        count(Hours::Twelve);
        assert_ne!(time(Some(&at), false), time(Some(&SYSTEMTIME { wHour: 3, ..at }), false), "the afternoon isn't the night, in any region");
        assert!(halves() && time(Some(&at), false).contains("3:07") && !time(Some(&at), false).contains("15"));
        count(Hours::Whole);
        assert!(!halves() && time(Some(&at), false).contains("15:07"));
        count(Hours::Windows);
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
        let table = table("# a note\r\nAll\r\nTodos\r\n\r\nAll ← Todas\r\nTodas as\r\nAll ← Todo\r\nTudo\r\nDisk\r\nDisco\r\n");
        assert_eq!(["Todos", "Todas", "Todo"].map(|spanish| "All".told(&spanish, table)), ["Todos", "Todas as", "Tudo"]);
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
        for (_, code, _) in Language::ALL.into_iter().skip(SPANISH + 1) {
            let (file, packed) = (file(code), Table::of(code));
            let count = file.lines().filter(|line| !line.is_empty() && !line.starts_with('#')).count();
            assert!(count > 0 && count.is_multiple_of(2), "{code}: a line has no pair");
            let mut have = HashSet::new();
            for (line, which, ours) in pairs(file) {
                assert!(seen.contains(line) && which.is_none_or(|which| pairs_said.contains(&(line, which))), "{code}: nobody says \"{line}\" ({which:?})");
                assert_eq!(packed.line(line, which.unwrap_or_default()).unwrap_or(line), ours, "{code}: as it is packed");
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
        for (_, code, _) in Language::ALL.into_iter().skip(SPANISH + 1) {
            let table = Table::of(code);
            for (english, ours) in &table.holes {
                let holes: Vec<_> = pieces(english).filter_map(|(_, hole)| hole).map(|hole| (hole, *with.get(hole).unwrap_or(&"7"))).collect();
                assert_eq!(table.filled(&fill(english, &holes)), Some(fill(ours, &holes)));
            }
        }
    }
}
