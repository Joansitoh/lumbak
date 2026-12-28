//! What a message's header says: who it is from, what about and when. It is written by whoever sent it, so nothing in it is
//! taken as good: what has no sense is left out, and what comes out is a short line with nothing hidden in it.
use crate::month::{self, Date};

/// What turns bytes of one of Windows' code pages into text. (`lumbak_platform::mail`'s; here only UTF-8 is known.)
pub type Decode<'a> = &'a dyn Fn(u32, &[u8]) -> String;

#[derive(Default)]
#[cfg_attr(test, derive(Debug, PartialEq))]
pub struct Header {
    /// The name, or the address if there is none.
    pub from: String,
    pub address: String,
    pub subject: String,
    pub at: Option<i64>,
}

/// Of each line, once unfolded. No honest one is so long.
const LONG: usize = 4096;
/// And of what is shown of a name, an address and a subject, in letters.
const NAME: usize = 100;
const ADDRESS: usize = 254;
const SUBJECT: usize = 250;

const UTF8: u32 = 65001;
/// What a page that isn't said most often is: Windows' own of the west.
const WEST: u32 = 1252;

pub fn read(raw: &[u8], decode: Decode) -> Header {
    let (from, address) = sender(&field(raw, "From"), decode);
    let at = String::from_utf8_lossy(&field(raw, "Date")).into_owned();
    Header { from, address, subject: clean(&words(&field(raw, "Subject"), decode), SUBJECT), at: date(&at) }
}

/// The first line with that name, with what goes on in the next ones. Empty: none.
pub(super) fn field(raw: &[u8], name: &str) -> Vec<u8> {
    let mut lines = raw.split(|b| *b == b'\n').map(|l| l.strip_suffix(b"\r").unwrap_or(l));
    let first = lines.by_ref().find_map(|line| {
        let colon = line.iter().position(|b| *b == b':')?;
        line[..colon].trim_ascii_end().eq_ignore_ascii_case(name.as_bytes()).then(|| &line[colon + 1..])
    });
    let mut whole = first.unwrap_or_default().to_vec();
    if first.is_some() {
        for more in lines.take_while(|l| l.starts_with(b" ") || l.starts_with(b"\t")) {
            if whole.len() > LONG {
                break;
            }
            whole.extend_from_slice(more);
        }
    }
    if whole.len() > LONG {
        // (Not in the middle of a letter: that would make the rest look like another page.)
        whole.truncate(LONG);
        while whole.pop_if(|b| matches!(*b, 0x80..=0xBF)).is_some() {}
        whole.pop_if(|b| *b >= 0xC0);
    }
    whole
}

/// Text with the words that are written in another way (RFC 2047) as they are read.
pub(super) fn words(raw: &[u8], decode: Decode) -> String {
    let mut out = String::new();
    // Words of one page that follow one another are read as one: some programs cut a letter in two between them.
    let mut run: Option<(u32, Vec<u8>)> = None;
    let tell = |out: &mut String, run: &mut Option<(u32, Vec<u8>)>| {
        if let Some((page, bytes)) = run.take() {
            *out += &said(page, &bytes, decode);
        }
    };
    let (mut at, mut from) = (0, 0);
    while at < raw.len() {
        let Some((page, bytes, long)) = encoded(&raw[at..]) else {
            at += 1;
            continue;
        };
        let between = &raw[from..at];
        // (What is between two of them isn't text.)
        if run.is_none() || !between.trim_ascii().is_empty() {
            tell(&mut out, &mut run);
            out += &plain(between, decode);
        }
        match &mut run {
            Some((is, all)) if *is == page => all.extend(bytes),
            _ => {
                tell(&mut out, &mut run);
                run = Some((page, bytes));
            }
        }
        at += long;
        from = at;
    }
    tell(&mut out, &mut run);
    out + &plain(&raw[from..], decode)
}

/// `=?page?B or Q?text?=` at the start of that: its page, its bytes, and how long it is there.
fn encoded(raw: &[u8]) -> Option<(u32, Vec<u8>, usize)> {
    let mut parts = raw.strip_prefix(b"=?")?.splitn(4, |b| *b == b'?');
    let (page, how, text, rest) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    if page.is_empty() || page.len() > 40 || !rest.starts_with(b"=") {
        return None;
    }
    let bytes = match how {
        b"B" | b"b" => base64(text),
        b"Q" | b"q" => quoted(text, true),
        _ => return None,
    };
    let page = std::str::from_utf8(page).ok()?;
    Some((code_page(page.split('*').next().unwrap_or(page)), bytes, 2 + page.len() + 1 + how.len() + 1 + text.len() + 2))
}

pub(crate) fn base64(text: &[u8]) -> Vec<u8> {
    let (mut out, mut bits, mut many) = (Vec::with_capacity(text.len() * 3 / 4), 0u32, 0);
    for b in text {
        let six = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            _ => continue,
        };
        bits = bits << 6 | u32::from(six);
        many += 6;
        if many >= 8 {
            many -= 8;
            out.push((bits >> many) as u8);
        }
    }
    out
}

/// `word`: in a header, where a space is `_`. In a text, a line that ends in `=` goes on in the next one.
pub(super) fn quoted(text: &[u8], word: bool) -> Vec<u8> {
    let hex = |b: Option<&u8>| b.and_then(|b| (*b as char).to_digit(16)).map(|d| d as u8);
    let (mut out, mut at) = (Vec::with_capacity(text.len()), 0);
    while let Some(b) = text.get(at) {
        at += 1;
        match (b, hex(text.get(at)), hex(text.get(at + 1))) {
            (b'=', Some(high), Some(low)) => {
                out.push(high << 4 | low);
                at += 2;
            }
            (b'_', ..) if word => out.push(b' '),
            (b'=', ..) if !word && ends(text.get(at..).unwrap_or_default()).is_some() => at += ends(&text[at..]).unwrap_or(0),
            _ => out.push(*b),
        }
    }
    out
}

/// How long the end of the line is that starts there, with the spaces some servers leave before it. None: there is more in the line.
fn ends(text: &[u8]) -> Option<usize> {
    let spaces = text.iter().take_while(|b| matches!(b, b' ' | b'\t' | b'\r')).count();
    (text.get(spaces) == Some(&b'\n')).then_some(spaces + 1)
}

/// Windows' number for a page by its name in mail. 0: one that isn't known, and it is guessed.
pub(super) fn code_page(name: &str) -> u32 {
    let name = name.to_ascii_lowercase();
    let after = |start: &str| name.strip_prefix(start).and_then(|n| n.parse::<u32>().ok());
    // (What says it is Latin-1 is written with Windows' page, which has all of it and more.)
    match (after("iso-8859-"), after("windows-").or(after("cp"))) {
        (Some(1), _) => return WEST,
        (Some(n @ (2..=9 | 13 | 15)), _) => return 28590 + n,
        (_, Some(n @ (874 | 932 | 936 | 949 | 950 | 1250..=1258))) => return n,
        _ => {}
    }
    match &*name {
        "utf-8" | "utf8" => UTF8,
        "us-ascii" | "ascii" | "latin1" => WEST,
        "koi8-r" => 20866,
        "koi8-u" => 21866,
        "shift_jis" | "shift-jis" | "sjis" => 932,
        "iso-2022-jp" => 50220,
        "euc-jp" => 20932,
        "gb2312" | "gbk" => 936,
        "gb18030" => 54936,
        "big5" => 950,
        "euc-kr" | "ks_c_5601-1987" => 949,
        "tis-620" => 874,
        "macintosh" => 10000,
        _ => 0,
    }
}

pub(super) fn said(page: u32, bytes: &[u8], decode: Decode) -> String {
    match page {
        UTF8 => String::from_utf8_lossy(bytes).into_owned(),
        0 => plain(bytes, decode),
        _ => decode(page, bytes),
    }
}

/// Bytes that don't say what they are: UTF-8 if they make sense so.
fn plain(bytes: &[u8], decode: Decode) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => decode(WEST, bytes),
    }
}

/// One that isn't seen, or that turns the text around.
pub(super) fn hidden(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{180e}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}')
}

/// One line that shows all it has: no control characters, none that turn the text around or that aren't seen, and an end.
pub fn clean(text: &str, most: usize) -> String {
    let mut out = String::new();
    let mut letters = 0;
    for c in text.chars().filter(|c| !hidden(*c)) {
        // (Whitespace has the ends of line in it, also Unicode's own.)
        let c = if c.is_whitespace() || c.is_control() { ' ' } else { c };
        if c == ' ' && (out.is_empty() || out.ends_with(' ')) {
            continue;
        }
        if letters == most {
            break;
        }
        out.push(c);
        letters += 1;
    }
    out.truncate(out.trim_end().len());
    out
}

/// Who sent it: the name and the address of the first there is.
fn sender(raw: &[u8], decode: Decode) -> (String, String) {
    // What is written as itself, in brackets (old programs' name) and in `<>`.
    const NAMED: usize = 0;
    const NOTED: usize = 1;
    const ANGLED: usize = 2;
    let mut parts: [Vec<u8>; 3] = Default::default();
    let (mut in_quotes, mut in_angle, mut depth, mut at) = (false, false, 0usize, 0);
    while let Some(&b) = raw.get(at) {
        at += 1;
        let into = if depth > 0 { NOTED } else if in_angle { ANGLED } else { NAMED };
        match b {
            b'\\' if in_quotes || depth > 0 => {
                parts[into].extend(raw.get(at));
                at += 1;
            }
            b'"' if depth == 0 => in_quotes ^= true,
            _ if in_quotes => parts[into].push(b),
            b'(' => depth += 1,
            b')' if depth > 0 => depth -= 1,
            _ if depth > 0 => parts[into].push(b),
            b'<' => in_angle = true,
            b'>' if in_angle => break,
            _ if in_angle => parts[into].push(b),
            // The end of the first; and before it, the name of a group.
            b',' | b';' if !parts[NAMED].trim_ascii().is_empty() => break,
            b',' | b';' => {}
            b':' => parts[NAMED].clear(),
            b'=' => match encoded(&raw[at - 1..]) {
                // (Whole: some have a comma in it.)
                Some((.., long)) => {
                    parts[NAMED].extend_from_slice(&raw[at - 1..at - 1 + long]);
                    at += long - 1;
                }
                None => parts[NAMED].push(b),
            },
            _ => parts[NAMED].push(b),
        }
    }
    let [name, note, angle] = parts;
    let (called, address) = if !angle.is_empty() {
        (if name.trim_ascii().is_empty() { &note } else { &name }, &angle)
    } else if name.contains(&b'@') {
        (&note, &name)
    } else {
        (&name, &angle)
    };
    let address: String = clean(&String::from_utf8_lossy(address), ADDRESS).split(' ').collect();
    let called = clean(&words(called, decode), NAME);
    (if called.is_empty() { address.clone() } else { called }, address)
}

/// `Mon, 21 Dec 2026 09:55:06 -0600`, also as it was written of old, in seconds since 1970.
pub(super) fn date(text: &str) -> Option<i64> {
    const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
    let mut parts = text.split('(').next()?.split([' ', '\t', ',']).filter(|p| !p.is_empty()).peekable();
    parts.next_if(|p| p.starts_with(|c: char| c.is_ascii_alphabetic())); // the day of the week
    let number = |t: &str, most: u32| t.bytes().all(|b| b.is_ascii_digit()).then(|| t.parse::<u32>().ok()).flatten().filter(|n| *n <= most);
    let day = number(parts.next()?, 31).filter(|d| *d > 0)?;
    let month = parts.next()?.get(..3)?.to_ascii_lowercase();
    let month = MONTHS.iter().position(|m| *m == month)? + 1;
    let year = parts.next()?;
    let year = match (year.len(), number(year, 9999)?) {
        (2, y @ 0..=49) => 2000 + y,
        (2 | 3, y) => 1900 + y,
        (_, y) => y,
    };
    let mut clock = parts.next()?.split(':');
    let (hour, minute) = (number(clock.next()?, 23)?, number(clock.next()?, 59)?);
    let second = clock.next().map_or(Some(0), |s| number(s, 60))?;
    let zone = parts.next().map_or(0, zone);
    if year < 1970 {
        return None;
    }
    let days = month::days(Date { year: year as i32, month: month as u8, day: day as u8 });
    Some(days * 86400 + i64::from(hour * 3600 + minute * 60 + second) - zone)
}

/// How far a zone is from Greenwich, in seconds. One that isn't known is Greenwich, as the rules say.
fn zone(text: &str) -> i64 {
    let hours = match text {
        "EDT" => -4,
        "EST" | "CDT" => -5,
        "CST" | "MDT" => -6,
        "MST" | "PDT" => -7,
        "PST" => -8,
        _ => {
            let Some(digits) = text.strip_prefix(['+', '-']).filter(|d| d.len() == 4 && d.bytes().all(|b| b.is_ascii_digit())) else { return 0 };
            let both: i64 = digits.parse().unwrap_or(0);
            let far = (both / 100 * 60 + both % 100) * 60;
            return if text.starts_with('-') { -far } else { far };
        }
    };
    hours * 3600
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// Windows' part in these tests: Latin-1, and the page's number for any other.
    pub fn latin(page: u32, bytes: &[u8]) -> String {
        if page == WEST { bytes.iter().map(|b| *b as char).collect() } else { format!("[{page}:{}]", bytes.len()) }
    }

    fn subject(raw: &[u8]) -> String { read(&[b"Subject: ", raw, b"\r\n\r\n"].concat(), &latin).subject }

    fn from(raw: &str) -> (String, String) {
        let h = read(format!("From: {raw}\r\n").as_bytes(), &latin);
        (h.from, h.address)
    }

    fn pair(name: &str, address: &str) -> (String, String) { (name.into(), address.into()) }

    #[test]
    fn a_header_says_who_what_and_when() {
        let raw = b"DATE: Thu, 01 Jan 1970 01:00:10 +0100\r\nsubject:Hello\r\n there\r\nFrom: Ana <ana@example.com>\r\nSubject: another\r\n\r\n";
        assert_eq!(read(raw, &latin), Header { from: "Ana".into(), address: "ana@example.com".into(), subject: "Hello there".into(), at: Some(10) });
    }

    #[test]
    fn encoded_words_are_read() {
        assert_eq!(subject(b"=?UTF-8?B?wqFIb2xhIQ==?="), "¡Hola!");
        assert_eq!(subject(b"=?iso-8859-1?q?Caf=E9_con_le?= =?ISO-8859-1*es?Q?che?= hoy"), "Café con leche hoy");
        assert_eq!(subject(b"Re: =?utf-8?Q?=C3=B1?=, yes"), "Re: ñ, yes");
    }

    #[test]
    fn a_letter_cut_between_two_words_is_whole() {
        assert_eq!(subject(b"=?utf-8?Q?a=C3?=\r\n =?utf-8?Q?=B1o?="), "año");
    }

    #[test]
    fn other_pages_are_windows_to_read() {
        assert_eq!(subject(b"=?Shift_JIS?B?QUJD?= =?koi8-r?B?QUI=?= =?windows-1251?Q?A?="), "[932:3][20866:2][1251:1]");
    }

    #[test]
    fn a_page_nobody_knows_is_guessed() {
        assert_eq!((subject(b"=?x-odd?Q?=C3=B1?="), subject(b"=?x-odd?Q?=F1?=")), ("ñ".into(), "ñ".into()));
    }

    #[test]
    fn bytes_with_no_word_of_their_page_are_read() {
        assert_eq!(["año".as_bytes(), b"a\xF1o", b"caf\xE9"].map(subject), ["año", "año", "café"]);
    }

    #[test]
    fn a_word_that_is_no_word_stays_as_it_is() {
        for odd in ["=?utf-8?Q?abc", "=?utf-8?X?abc?=", "=??Q?abc?=", "=?=?=?", "a =? b"] {
            assert_eq!(subject(odd.as_bytes()), odd);
        }
    }

    #[test]
    fn nothing_hidden_nor_turned_around_is_left() {
        assert_eq!(subject("in\u{202e}voice\u{200b}\u{2066}\t\u{7}\u{2028}exe\u{feff}".as_bytes()), "invoice exe");
        assert_eq!(subject(b"=?utf-8?Q?a=00=0D=0Ab=E2=80=AE?="), "a b");
        assert_eq!(from("=?utf-8?Q?A=E2=80=AEb?= <a@b.example>").0, "Ab");
    }

    #[test]
    fn what_is_long_has_an_end() {
        assert_eq!(subject("ñ".repeat(9000).as_bytes()), "ñ".repeat(SUBJECT));
    }

    #[test]
    fn a_sender_is_read_however_it_is_written() {
        assert_eq!(from("ana@example.com"), pair("ana@example.com", "ana@example.com"));
        assert_eq!(from("<ana@example.com>"), pair("ana@example.com", "ana@example.com"));
        assert_eq!(from("\"Paz, \\\"Ana\\\"\" <ana@example.com>, b@example.com"), pair("Paz, \"Ana\"", "ana@example.com"));
        assert_eq!(from("ana@example.com (Ana (Paz))"), pair("Ana Paz", "ana@example.com"));
        assert_eq!(from("=?utf-8?Q?P=C3=A9rez,_Ana?= <ana@example.com>"), pair("Pérez, Ana", "ana@example.com"));
        assert_eq!(from("\"=?utf-8?Q?=C3=91?=\" <n@example.com>"), pair("Ñ", "n@example.com"));
        assert_eq!(from("Some people: ana@example.com, b@example.com;"), pair("ana@example.com", "ana@example.com"));
        assert_eq!(from("undisclosed-recipients:;"), pair("", ""));
        assert_eq!(from("Nobody"), pair("Nobody", ""));
    }

    #[test]
    fn dates_with_their_zones() {
        let at = |t| date(t);
        assert_eq!(at("Mon, 21 Dec 2026 09:55:06 -0600"), Some(1_797_868_506));
        assert_eq!(at("21 Dec 2026 15:55:06 GMT (a comment)"), Some(1_797_868_506));
        assert_eq!(at("Mon,21 dec 26 10:55 EST"), Some(1_797_868_500));
        assert_eq!(at("Mon, 21 Dec 2026 21:25:06 +0530"), Some(1_797_868_506));
        assert_eq!(at("1 Jan 70 00:00:00"), Some(0));
    }

    #[test]
    fn what_is_no_date_is_none() {
        for bad in ["", "yesterday", "Mon", "32 Dec 2026 10:00 GMT", "0 Dec 2026 10:00 GMT", "1 Foo 2026 10:00", "1 Déc 2026 10:00", "1 Dec 99999 10:00", "1 Dec 2026", "1 Dec 2026 25:00", "1 Dec 2026 10", "1 Dec 1900 10:00", "+1 Dec 2026 10:00", "1 Dec 2026 10:-1"] {
            assert_eq!(date(bad), None, "{bad:?}");
        }
        assert_eq!(date("1 Jan 1970 00:00:00 +99999"), Some(0));
    }
}
