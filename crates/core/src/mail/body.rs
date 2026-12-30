//! What a message says: its text, out of the ways mail has of carrying one (RFC 2045 and the ones after it), and the names of what is
//! attached. All of it is somebody else's: it is read without a call inside a call, with a ceiling for each thing there can be too
//! many of, and what makes no sense is left out.
//!
//! Of a message that is also a page (HTML) the plain text is taken, and with only the page, its words: nothing in it is ever run,
//! fetched or followed, for there is nothing here that could.
use crate::line_up::LineUp;
use super::header::{self, Decode};

/// How much of a message is asked for and read, in bytes.
pub const CAP: usize = 256 << 10;
/// And of its text shown: letters, and lines.
const SHOWN: usize = 20_000;
const LINES: usize = 800;
/// Parts inside parts, all the parts looked at, and the files told.
const DEEP: usize = 8;
const PARTS: usize = 200;
const FILES: usize = 40;
/// Of a file's name, in letters.
const NAME: usize = 120;

#[derive(Clone, Default, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct Body {
    /// Its lines. Empty: it has no text (it may be all pictures).
    pub text: String,
    /// The text goes on, but there is a ceiling.
    pub more: bool,
    pub files: Vec<File>,
    /// The message goes on after what was read of it, so there may be other files.
    pub cut: bool,
}

#[derive(Clone, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct File {
    /// Empty: it has none.
    pub name: String,
    /// In bytes. None: not all of it was read.
    pub size: Option<usize>,
}

/// Something to look at.
struct Part<'a> {
    raw: &'a [u8],
    /// It is all there.
    whole: bool,
    deep: usize,
    /// The ways of saying the same that it is one of. 0: of none.
    among: usize,
}

/// A text that was found.
struct Said {
    text: String,
    page: bool,
    whole: bool,
    among: usize,
}

/// That message, or its beginning if it is as long as [`CAP`].
pub fn read(raw: &[u8], decode: Decode) -> Body {
    let cut = raw.len() >= CAP;
    let mut body = Body { cut, ..Body::default() };
    let (mut left, mut said, mut seen) = (vec![Part { raw, whole: !cut, deep: 0, among: 0 }], Vec::new(), 0);
    while let Some(part) = left.pop() {
        seen += 1;
        if seen > PARTS {
            body.cut = true;
            break;
        }
        let (head, inside) = split(part.raw);
        let about = parameters(&header::field(head, "Content-Type"));
        let kind = about.first().map(|(kind, _)| &**kind).filter(|kind| !kind.is_empty()).unwrap_or("text/plain");
        if kind.starts_with("multipart/") {
            let among = if kind == "multipart/alternative" { seen } else { part.among };
            match about.iter().find(|(key, _)| key == "boundary") {
                Some((_, mark)) if part.deep < DEEP && !mark.is_empty() => {
                    let parts = parts(inside, mark, part.whole);
                    left.extend(parts.into_iter().rev().map(|(raw, whole)| Part { raw, whole, deep: part.deep + 1, among }));
                }
                _ => body.cut = true,
            }
            continue;
        }
        let placed = parameters(&header::field(head, "Content-Disposition"));
        let name = [named(&placed, "filename", decode), named(&about, "name", decode)].into_iter().find(|name| !name.is_empty()).unwrap_or_default();
        let attached = placed.first().is_some_and(|(how, _)| how == "attachment");
        let text = matches!(kind, "text/plain" | "text/html");
        if text && !attached {
            let page = about.iter().find(|(key, _)| key == "charset").map_or(0, |(_, page)| header::code_page(&String::from_utf8_lossy(page)));
            let text = told(page, &carried(head, inside), part.whole, decode);
            let flows = about.iter().any(|(key, how)| key == "format" && how.eq_ignore_ascii_case(b"flowed"));
            let page = kind == "text/html";
            said.push(Said { text: if page { text } else { unwrapped(&text, flows) }, page, whole: part.whole, among: part.among });
        } else if attached || kind == "message/rfc822" || !name.is_empty() && header::field(head, "Content-ID").is_empty() {
            // (What has a number of its own is a picture that the page shows.)
            if body.files.len() < FILES {
                body.files.push(File { name, size: part.whole.then(|| carried(head, inside).len()) });
            } else {
                body.cut = true;
            }
        }
    }
    // Of the ways of saying the same, the plain one, if it says something.
    let plain: Vec<usize> = said.iter().filter(|s| !s.page && !s.text.chars().all(blank)).map(|s| s.among).collect();
    let mut all = String::new();
    for one in said.iter().filter(|s| !s.page || s.among == 0 || !plain.contains(&s.among)) {
        if !all.is_empty() {
            all += "\n\n";
        }
        all += &if one.page { words(&one.text) } else { one.text.clone() };
        body.more |= !one.whole;
    }
    let (text, more) = tidy(&all);
    Body { text, more: body.more || more, ..body }
}

/// The header of a message or of a part of it, and the rest: after the first empty line.
fn split(raw: &[u8]) -> (&[u8], &[u8]) {
    let mut at = 0;
    for line in raw.split_inclusive(|b| *b == b'\n') {
        if line.trim_ascii().is_empty() {
            return (&raw[..at], &raw[at + line.len()..]);
        }
        at += line.len();
    }
    (raw, &[])
}

/// The parts between the lines that say `mark`, and whether each is all there. (With no last mark, the last goes on to the end.)
fn parts<'a>(raw: &'a [u8], mark: &[u8], whole: bool) -> Vec<(&'a [u8], bool)> {
    let (mut all, mut from, mut at) = (Vec::new(), None, 0);
    for line in raw.split_inclusive(|b| *b == b'\n') {
        let start = at;
        at += line.len();
        let Some(rest) = line.strip_prefix(b"--").and_then(|l| l.strip_prefix(mark)).map(<[u8]>::trim_ascii) else { continue };
        if !matches!(rest, b"" | b"--") {
            continue;
        }
        if let Some(from) = from.replace(at) {
            // (The end of the line before the mark is the mark's.)
            let part = &raw[from..start];
            let part = part.strip_suffix(b"\n").unwrap_or(part);
            all.push((part.strip_suffix(b"\r").unwrap_or(part), true));
        }
        if rest == b"--" || all.len() > PARTS {
            return all;
        }
    }
    all.extend(from.map(|from| (&raw[from..], whole)));
    all
}

/// `attachment; filename="a;b.pdf"`: each name in small letters, and what it is. What the line itself says is the first name.
fn parameters(line: &[u8]) -> Vec<(String, Vec<u8>)> {
    let (mut all, mut now, mut quoted, mut bytes) = (Vec::new(), Vec::new(), false, line.iter());
    while let Some(b) = bytes.next() {
        match b {
            b'"' => quoted ^= true,
            b'\\' if quoted => now.extend(bytes.next()),
            b';' if !quoted => all.push(std::mem::take(&mut now)),
            _ => now.push(*b),
        }
    }
    all.push(now);
    let pair = |one: Vec<u8>| {
        let end = one.iter().position(|b| *b == b'=').unwrap_or(one.len());
        let name = String::from_utf8_lossy(one[..end].trim_ascii()).to_ascii_lowercase();
        (name, one.get(end + 1..).unwrap_or_default().trim_ascii().to_vec())
    };
    all.into_iter().map(pair).collect()
}

/// The one called so, also if it is written as RFC 2231 has it: in pieces (`name*0`), and with its page (`name*=utf-8''%C3%B1`).
fn named(all: &[(String, Vec<u8>)], name: &str, decode: Decode) -> String {
    if let Some((_, plain)) = all.iter().find(|(key, _)| key == name) {
        return header::clean(&header::words(plain, decode), NAME);
    }
    let piece = |(key, value): &'_ (String, Vec<u8>)| {
        let n = key.strip_prefix(name)?.strip_prefix('*')?;
        let coded = n.is_empty() || n.ends_with('*');
        Some((n.trim_end_matches('*').parse::<u32>().unwrap_or(0), coded, value.clone()))
    };
    let mut pieces: Vec<_> = all.iter().filter_map(piece).collect();
    pieces.line_up_by_key(|piece| piece.0);
    let (mut page, mut bytes) = (0, Vec::new());
    for (n, coded, value) in pieces {
        let mut value = &value[..];
        if n == 0 && coded {
            let mut start = value.splitn(3, |b| *b == b'\'');
            if let (Some(of), Some(_), Some(rest)) = (start.next(), start.next(), start.next()) {
                (page, value) = (header::code_page(&String::from_utf8_lossy(of)), rest);
            }
        }
        // (The same as in a text, but for the sign.)
        let signs: Vec<u8> = value.iter().map(|b| if *b == b'%' { b'=' } else { *b }).collect();
        bytes.extend(if coded { header::quoted(&signs, false) } else { value.to_vec() });
    }
    header::clean(&header::said(page, &bytes, decode), NAME)
}

/// The bytes that a part carries.
fn carried(head: &[u8], inside: &[u8]) -> Vec<u8> {
    match &*header::field(head, "Content-Transfer-Encoding").trim_ascii().to_ascii_lowercase() {
        b"base64" => header::base64(inside),
        b"quoted-printable" => header::quoted(inside, false),
        _ => inside.to_vec(),
    }
}

/// Those bytes in that page. One that isn't `whole` may end in half a letter.
fn told(page: u32, bytes: &[u8], whole: bool, decode: Decode) -> String {
    let mut end = bytes.len();
    if !whole && let Err(e) = std::str::from_utf8(bytes) && e.error_len().is_none() {
        end = e.valid_up_to();
    }
    header::said(page, &bytes[..end], decode)
}

/// The lines that whoever sent it cut to some 76 letters, in one again: here they are cut to another width. (`flows`: those that go on
/// say so, with a space at their end.)
fn unwrapped(text: &str, flows: bool) -> String {
    /// Hardly anybody cuts them to less than the first, nor to more than the second; and one shorter than the last wasn't cut.
    const CUT: (usize, usize, usize) = (72, 80, 40);
    // Or to another width, which is told by its lines: three at least that the next word would have made longer than any is.
    let long = |line: &str| line.trim_end().chars().count();
    let word = |line: &str| line.split(' ').next().unwrap_or_default().chars().count();
    let widest = text.lines().filter(|line| line.trim().contains(' ')).map(long).filter(|n| *n <= 120).max().unwrap_or(0);
    let is_full = |(line, next): &(&str, &str)| !next.is_empty() && long(line) <= widest && long(line) + 1 + word(next) > widest;
    let other = widest > 50 && !(CUT.0..=CUT.1).contains(&widest) && text.lines().zip(text.lines().skip(1)).filter(is_full).count() >= 3;
    let (least, most) = if other { (widest, widest) } else { (CUT.0, CUT.1) };
    let mut out = String::with_capacity(text.len());
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        out += line;
        let Some(next) = lines.peek() else { break };
        let (long, word) = (line.chars().count(), word(next));
        // The next word had no room there, so it was that line's.
        let full = long > CUT.2 && long <= most && long + 1 + word > least;
        let another = next.is_empty() || next.starts_with([' ', '\t', '>', '-', '*', '•', '|', '#', '_', '=', '+']) || line.starts_with('>');
        if !another && (full || flows && line.ends_with(' ') && line != "-- ") {
            if !line.ends_with(' ') {
                out.push(' ');
            }
        } else {
            out.push('\n');
        }
    }
    out
}

/// One that leaves nothing seen.
fn blank(c: char) -> bool {
    c.is_whitespace() || c.is_control() || matches!(c, '\u{200c}' | '\u{200d}' | '\u{2800}') || header::hidden(c)
}

/// A text with nothing hidden in it nor that turns it around, no two empty lines together, and an end. And whether there was more.
fn tidy(text: &str) -> (String, bool) {
    let (mut out, mut letters, mut lines, mut gap) = (String::new(), 0, 0, false);
    for line in text.replace("\r\n", "\n").split(['\n', '\r', '\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}']) {
        let line: String = line.chars().filter(|c| !header::hidden(*c)).map(|c| if c.is_whitespace() || c.is_control() { ' ' } else { c }).collect();
        let line = line.trim_end_matches(blank);
        if line.is_empty() {
            gap = true;
            continue;
        }
        if lines == LINES || letters >= SHOWN {
            return (out, true);
        }
        if !out.is_empty() {
            out += if gap { "\n\n" } else { "\n" };
        }
        if let Some((end, _)) = line.char_indices().nth(SHOWN - letters) {
            out.extend(line.get(..end));
            return (out, true);
        }
        out += line;
        (letters, lines, gap) = (letters + line.chars().count(), lines + 1, false);
    }
    (out, false)
}

/// The words of a page, in lines as its blocks have them. (Each of its letters is gone by once: no page is slow.)
fn words(page: &str) -> String {
    let (mut out, mut rest, mut kept) = (String::new(), page, false);
    loop {
        let (text, tag) = rest.split_at(rest.find('<').unwrap_or(rest.len()));
        says(&mut out, text, kept);
        let Some(tag) = tag.strip_prefix('<') else { break };
        if let Some(note) = tag.strip_prefix("!--") {
            rest = note.split_once("-->").map_or("", |n| n.1);
            continue;
        }
        let shuts = tag.starts_with('/');
        let name: String = tag.trim_start_matches('/').chars().take_while(char::is_ascii_alphanumeric).take(12).collect::<String>().to_ascii_lowercase();
        if name.is_empty() && !tag.starts_with(['/', '!', '?']) {
            out.push('<');
            rest = tag;
            continue;
        }
        let Some(end) = ends(tag) else { break };
        rest = tag.get(end + 1..).unwrap_or_default();
        match &*name {
            // What is in these isn't text. (Of a page's head there is nothing else to be read.)
            "script" | "style" | "title" | "template" if !shuts => {
                let last = format!("</{name}");
                let at = rest.as_bytes().windows(last.len()).position(|w| w.eq_ignore_ascii_case(last.as_bytes()));
                rest = at.and_then(|at| rest.get(at..)).unwrap_or_default();
            }
            "br" => out.push('\n'),
            "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "blockquote" => apart(&mut out, 2),
            "pre" => {
                kept = !shuts;
                apart(&mut out, 2);
            }
            "li" => {
                apart(&mut out, 1);
                if !shuts {
                    out += "• ";
                }
            }
            "div" | "tr" | "table" | "ul" | "ol" | "dl" | "dt" | "dd" | "hr" | "section" | "article" | "header" | "footer" | "main" | "center" | "option" => apart(&mut out, 1),
            "td" | "th" => says(&mut out, " ", false),
            _ => {}
        }
    }
    out
}

/// Where a tag ends: at its `>`, but for those within the marks of a value.
fn ends(tag: &str) -> Option<usize> {
    let (mut within, mut value) = (None, false);
    for (at, b) in tag.bytes().enumerate() {
        match (within, b) {
            (Some(mark), _) if mark == b => within = None,
            (Some(_), _) => {}
            (None, b'>') => return Some(at),
            (None, b'"' | b'\'') if value => within = Some(b),
            _ => {}
        }
        if !b.is_ascii_whitespace() {
            value = b == b'=';
        }
    }
    None
}

/// What comes next is so many lines under.
fn apart(out: &mut String, lines: usize) {
    out.truncate(out.trim_end_matches(' ').len());
    let has = out.bytes().rev().take_while(|b| *b == b'\n').count();
    if !out.is_empty() {
        (has..lines).for_each(|_| out.push('\n'));
    }
}

/// Text of a page: its spaces are one, unless they are `kept`, and `&eacute;` is a letter.
fn says(out: &mut String, text: &str, kept: bool) {
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let (c, long) = entity(rest).unwrap_or((c, c.len_utf8()));
        rest = rest.get(long..).unwrap_or_default();
        if !c.is_whitespace() || kept {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with([' ', '\n']) {
            out.push(' ');
        }
    }
}

/// The letter that is written `&name;` or `&#123;` at the start of that, and how long it is there.
fn entity(text: &str) -> Option<(char, usize)> {
    /// Those of Latin-1 in their order, from 160.
    const LATIN: &str = "nbsp iexcl cent pound curren yen brvbar sect uml copy ordf laquo not shy reg macr deg plusmn sup2 sup3 acute micro para middot cedil sup1 ordm raquo frac14 frac12 frac34 iquest \
        Agrave Aacute Acirc Atilde Auml Aring AElig Ccedil Egrave Eacute Ecirc Euml Igrave Iacute Icirc Iuml ETH Ntilde Ograve Oacute Ocirc Otilde Ouml times Oslash Ugrave Uacute Ucirc Uuml Yacute THORN szlig \
        agrave aacute acirc atilde auml aring aelig ccedil egrave eacute ecirc euml igrave iacute icirc iuml eth ntilde ograve oacute ocirc otilde ouml divide oslash ugrave uacute ucirc uuml yacute thorn yuml";
    const REST: [(&str, char); 23] = [
        ("amp", '&'), ("lt", '<'), ("gt", '>'), ("quot", '"'), ("apos", '\''), ("euro", '€'), ("hellip", '…'), ("ndash", '–'), ("mdash", '—'), ("lsquo", '‘'), ("rsquo", '’'), ("sbquo", '‚'),
        ("ldquo", '“'), ("rdquo", '”'), ("bdquo", '„'), ("bull", '•'), ("trade", '™'), ("rarr", '→'), ("larr", '←'), ("ensp", ' '), ("emsp", ' '), ("zwnj", '\u{200c}'), ("zwj", '\u{200d}'),
    ];
    let name = text.strip_prefix('&')?;
    let end = name.bytes().take(12).position(|b| b == b';')?;
    let name = name.get(..end)?;
    let letter = if let Some(number) = name.strip_prefix('#') {
        let hex = number.strip_prefix(['x', 'X']);
        char::from_u32(hex.map_or_else(|| number.parse(), |hex| u32::from_str_radix(hex, 16)).ok()?)?
    } else {
        let latin = || LATIN.split_ascii_whitespace().position(|n| n == name).and_then(|n| char::from_u32(160 + n as u32));
        REST.iter().find(|(n, _)| *n == name).map(|r| r.1).or_else(latin)?
    };
    Some((letter, end + 2))
}

#[cfg(test)]
mod tests {
    use super::super::header::tests::latin;
    use super::*;

    fn text(raw: &str) -> String { read(raw.as_bytes(), &latin).text }

    fn page(html: &str) -> String { tidy(&words(html)).0 }

    /// A message as most are: a text and its page, with a picture that is the page's; and two files.
    const FULL: &str = "From: a@example.com\r\nContent-Type: multipart/mixed; boundary=\"out;er\"\r\n\r\nfor old programs\r\n\
        --out;er\r\nContent-Type: multipart/alternative;\r\n boundary=inner\r\n\r\n\
        --inner\r\nContent-Type: text/plain; charset=\"utf-8\"\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n=C2=A1Hola, Vera!=20\r\nEs un tex=\r\nto.\r\n\
        --inner\r\nContent-Type: multipart/related; boundary=rel\r\n\r\n--rel\r\nContent-Type: text/html\r\n\r\n<b>not this one</b>\r\n--rel\r\nContent-Type: image/png; name=logo.png\r\nContent-ID: <1>\r\n\r\nxx\r\n--rel--\r\n--inner--\r\n\
        --out;er\r\nContent-Type: application/pdf; name=\"other.pdf\"\r\nContent-Disposition: attachment; filename=\"=?utf-8?Q?a=C3=B1o;_1.pdf?=\"\r\nContent-Transfer-Encoding: base64\r\n\r\nQUJD\r\nREU=\r\n\
        --out;er\r\nContent-Type: text/plain\r\nContent-Disposition: ATTACHMENT; filename*0*=utf-8''na%C3%AF; filename*1=\"ve.txt\"\r\n\r\nnot the text\r\n--out;er--\r\nafter all\r\n";

    #[test]
    fn a_whole_message_is_its_plain_text_and_the_names_of_its_files() {
        let file = |name: &str, size| File { name: name.into(), size: Some(size) };
        assert_eq!(read(FULL.as_bytes(), &latin), Body { text: "¡Hola, Vera!\nEs un texto.".into(), more: false, files: vec![file("año; 1.pdf", 5), file("naïve.txt", 12)], cut: false });
    }

    #[test]
    fn one_with_no_parts_is_all_text() {
        assert_eq!(text("Subject: a\r\n\r\nHello\r\nthere"), "Hello\nthere");
        assert_eq!([text(""), text("Subject: a"), text("\r\n")], ["", "", ""]);
    }

    #[test]
    fn it_is_read_in_its_page() {
        let of = |how: &str, bytes: &[u8]| read(&[format!("Content-Type: text/plain; charset={how}\r\n\r\n").as_bytes(), bytes].concat(), &latin).text;
        assert_eq!((of("iso-8859-1", b"a\xF1o"), of("utf-8", "año".as_bytes()), of("x-odd", b"a\xF1o"), of("koi8-r", b"abc")), ("año".into(), "año".into(), "año".into(), "[20866:3]".into()));
        assert_eq!(text("Content-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: BASE64 \r\n\r\nwqFIb2xh\r\nIQ==\r\n"), "¡Hola!");
    }

    #[test]
    fn only_a_page_is_its_words() {
        assert_eq!(text("Content-Type: text/html\r\n\r\n<p>Hi</p>"), "Hi");
        // A plain part that says nothing doesn't count, and a foot that was added after the page does.
        let mixed = "Content-Type: multipart/mixed; boundary=m\r\n\r\n--m\r\nContent-Type: multipart/alternative; boundary=a\r\n\r\n--a\r\n\r\n \r\n--a\r\nContent-Type: text/html\r\n\r\nThe page\r\n--a--\r\n--m\r\n\r\nThe list's foot\r\n--m--";
        assert_eq!(text(mixed), "The page\n\nThe list's foot");
    }

    #[test]
    fn a_page_is_told_in_lines() {
        let html = "<!DOCTYPE html><html><head><title>No</title><STYLE>p > b { color: red }</STYLE></head><body>\n <div>One\n  <b>two</b></div><p class=\"a>b\">Three&nbsp;&amp; &eacute;&#241;&#x20AC;</p>\
            <!-- not <p>this</p> --><ul><li>first</li><li>second</li></ul><script>if (a < b) { '</p>' }</script><table><tr><td>a</td><td>b</td></tr></table>x<br>y<br/><br>z 1 < 2 &unknown; &";
        assert_eq!(page(html), "One two\n\nThree & éñ€\n\n• first\n• second\na b\nx\ny\n\nz 1 < 2 &unknown; &");
        assert_eq!(page("<pre>a\n  b</pre>c"), "a\n  b\n\nc");
    }

    #[test]
    fn what_never_ends_in_a_page_is_nothing_worse() {
        assert_eq!([page("a<b"), page("a<!-- b"), page("a<script>b"), page("a<p title=\"b>c"), page("<"), page("a</")], ["a", "a", "a", "a", "<", "a"]);
    }

    #[test]
    fn the_letters_with_a_name_are_the_ones_they_are() {
        let of = |name: &str| entity(&format!("&{name};")).map(|e| e.0);
        assert_eq!([of("nbsp"), of("iquest"), of("Ntilde"), of("szlig"), of("ntilde"), of("yuml"), of("euro")], [Some('\u{a0}'), Some('¿'), Some('Ñ'), Some('ß'), Some('ñ'), Some('ÿ'), Some('€')]);
        assert_eq!([of(""), of("#"), of("#x"), of("#xD800"), of("#99999999999")], [None; 5]);
    }

    #[test]
    fn nothing_hidden_nor_turned_around_is_left() {
        assert_eq!(tidy("in\u{202e}voice\u{200b}\u{7}exe\u{feff}").0, "invoice exe");
        assert_eq!(page("a&#8238;b&#0;c&#x200B;"), "ab c");
        // (What some fill the first line of a list with.)
        assert_eq!(tidy("Hello \u{200c}\u{a0}\u{200c}\u{a0}\n\u{200c}\u{a0}\n\n\n\nyou").0, "Hello\n\nyou");
    }

    #[test]
    fn lines_cut_for_another_width_are_one() {
        let long = "This is a line that whoever sent it has cut because it was too long for\nthem, and it goes on here.\nThis is another.\n\n- one\n- two";
        assert_eq!(unwrapped(long, false), "This is a line that whoever sent it has cut because it was too long for them, and it goes on here.\nThis is another.\n\n- one\n- two");
        assert_eq!(unwrapped("It flows \non.\n-- \nVera", true), "It flows on.\n-- \nVera");
        // To any other width too, if enough of them say so; and a few short lines are as they were written.
        let words = "one two three four five six seven eight nine ten eleven twelve thirteen ".repeat(6);
        for width in [60, 76, 98] {
            let (mut cut, mut at) = (String::new(), 0);
            for word in words.split_whitespace() {
                if at > 0 && at + 1 + word.len() > width {
                    cut += "\n";
                    at = 0;
                } else if at > 0 {
                    cut += " ";
                    at += 1;
                }
                cut += word;
                at += word.len();
            }
            assert_eq!(unwrapped(&format!("{cut}\n\nBye"), false), format!("{}\n\nBye", words.trim()), "{width}");
        }
        let verse = "A line that somebody ended where they wanted to end it\nand another\nand one more that is about as long as the first one is";
        assert_eq!(unwrapped(verse, false), verse);
    }

    #[test]
    fn what_is_long_has_an_end() {
        assert_eq!(tidy(&"ñ".repeat(SHOWN + 5)), ("ñ".repeat(SHOWN), true));
        assert_eq!(tidy(&"ñ".repeat(SHOWN)), ("ñ".repeat(SHOWN), false));
        let (lines, more) = tidy(&"a\n".repeat(LINES + 1));
        assert!(more && lines.lines().count() == LINES);
        // One that is as long as what is read of it is cut, and not in the middle of a letter.
        let raw = [&b"Content-Type: text/plain; charset=utf-8\r\n\r\n"[..], "ñ".repeat(CAP).as_bytes()].concat();
        let body = read(&raw[..CAP], &latin);
        assert!(body.more && body.cut);
        assert!(!told(65001, &"ñ".as_bytes()[..1], false, &latin).contains('\u{fffd}'));
        // A file that doesn't end there has no size, and the text before it is whole.
        let body = read([FULL.split("QUJD").next().unwrap(), &"QUJD".repeat(CAP / 4)].concat().get(..CAP).unwrap().as_bytes(), &latin);
        assert_eq!((body.text.lines().count(), body.more, body.files.len(), body.files[0].size, body.cut), (2, false, 1, None, true));
    }

    #[test]
    fn parts_within_parts_and_many_of_them_have_an_end() {
        let deep: String = (0..5000).map(|n| format!("Content-Type: multipart/mixed; boundary=b{n}\r\n\r\n--b{n}\r\n")).collect();
        assert!(read(deep.as_bytes(), &latin).cut);
        // (Each inside itself.)
        assert!(read(format!("Content-Type: multipart/mixed; boundary=b\r\n\r\n{}", "--b\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n".repeat(4000)).as_bytes(), &latin).files.is_empty());
        let many = format!("Content-Type: multipart/mixed; boundary=b\r\n\r\n{}", "--b\r\nContent-Disposition: attachment\r\n\r\n".repeat(5000));
        assert_eq!(read(many.as_bytes(), &latin).files.len(), FILES);
        let raw = [b"\r\n".as_slice(), &b"<a \"".repeat(60_000)].concat();
        assert!(read(&[b"Content-Type: text/html\r\n", &raw[..]].concat(), &latin).text.is_empty());
    }

    /// Cut at every byte, and with each byte changed: it may say less, and no more.
    #[test]
    fn no_message_is_too_wrong() {
        let page = "Content-Type: text/html; charset=utf-8\r\n\r\n<style>a</style><p title='x'>¡Hola! &eacute;&#241;<br><!-- a --><li>b</li>";
        let mut seed = 1u32;
        for good in [FULL.as_bytes(), page.as_bytes()] {
            for at in 0..good.len() {
                _ = read(&good[..at], &latin);
                _ = read(&good[at..], &latin);
                let mut other = good.to_vec();
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                other[at] = (seed >> 24) as u8;
                _ = read(&other, &latin);
            }
        }
    }

    /// The same with noise made of what is looked for.
    #[test]
    fn noise_is_not_too_much() {
        const PIECES: [&str; 28] = ["\r\n", "\r\n\r\n", "--b", "--b--", "Content-Type: ", "multipart/mixed; boundary=b", "text/html", "text/plain; charset=big5", "Content-Disposition: attachment; filename*=", "utf-8''%", "%C3", "=C3", "=\r\n", "=", "\"", ";", "<", ">", "</", "<!--", "-->", "<script>", "<li", "&", "&#x", "&amp;", "ñ", "\u{202e}"];
        let mut seed = 7u32;
        for _ in 0..20_000 {
            let mut noise = String::from("Content-Type: ");
            for _ in 0..14 {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                noise += PIECES[(seed >> 16) as usize % PIECES.len()];
            }
            let body = read(noise.as_bytes(), &latin);
            assert!(!body.text.contains(header::hidden));
            _ = page(&noise);
        }
    }
}
