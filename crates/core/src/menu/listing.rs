//! The names of the files in the user's folders, as the search looks through them: one run of bytes, which is a file on
//! the disk and is looked at where it lies. There is nothing to read in, nor to build.
//!
//! It is lines. The first says when it was made and of what ([`head`]). One that starts with `\` is a folder, whole, and
//! those after it are what is in it: a name; after a `/`, the same as it is looked for ([`fold`]), if that is more than
//! its capitals; and three bytes with when it was changed and whether it is a folder. No name can have a `\`, a `/` nor
//! a line's end. Lines are only added: what is new goes at the end, under its folder again; and what is gone stays
//! until the next time all is written, so whoever finds something looks whether it is there.
//!
//! What is typed is looked for as bytes through all of it, sixteen at a time, and only the lines it is in are read.
use crate::line_up::LineUp;
use crate::search::fold;
use std::cmp::Reverse;

/// Another when the lines are others: what was written before is then no use.
const VERSION: u32 = 1;
/// How often whoever asked is asked whether it still matters, in bytes looked at: some tenths of a ms.
const PART: usize = 1 << 20;
/// The three bytes at the end of a name's line.
const STAMP: usize = 3;

/// The first line: when it was made, in hours, and of what (a number that is another for other folders or options).
pub fn head(hours: u32, of: u64) -> String {
    format!("*{VERSION}|{hours}|{of:x}\n")
}

/// Both, if that is one of ours.
pub fn read_head(data: &[u8]) -> Option<(u32, u64)> {
    let line = std::str::from_utf8(data.get(..data.iter().take(64).position(|b| *b == b'\n')?)?).ok()?;
    let mut parts = line.strip_prefix('*')?.split('|');
    (parts.next()?.parse() == Ok(VERSION)).then_some(())?;
    Some((parts.next()?.parse().ok()?, u64::from_str_radix(parts.next()?, 16).ok()?))
}

/// What comes now is in that folder.
pub fn write_folder(to: &mut Vec<u8>, path: &str) {
    to.push(b'\\');
    to.extend_from_slice(path.trim_end_matches('\\').as_bytes());
    to.push(b'\n');
}

/// One of its names, and when it was changed, in hours since 1970.
pub fn write_name(to: &mut Vec<u8>, name: &str, folder: bool, hours: u32) {
    if name.is_empty() || name.contains(['\\', '/', '\n']) || name.starts_with('*') {
        return; // (Windows has none so; another system that writes on the disk may.)
    }
    to.extend_from_slice(name.as_bytes());
    if !name.is_ascii() {
        to.push(b'/');
        to.extend_from_slice(fold(name).as_bytes());
    }
    // (With their first bit, none of the three is a line's end.)
    let stamp = hours.min((1 << 20) - 1) << 1 | u32::from(folder);
    to.extend([stamp >> 14, stamp >> 7, stamp].map(|part| (part & 0x7F) as u8 | 0x80));
    to.push(b'\n');
}

/// A file or a folder that was found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub path: String,
    pub folder: bool,
    pub hours: u32,
}

/// A name's line.
struct Line<'a> {
    name: &'a [u8],
    folded: &'a [u8],
    stamp: u32,
}

/// The line that byte `at` is in, with where it starts and where the next does; none for a folder's, or one cut short.
#[inline(always)]
fn line(data: &[u8], at: usize) -> (usize, usize, Option<Line<'_>>) {
    let start = data[..at].iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
    let Some(end) = seek(data, at, b"\n") else { return (start, data.len(), None) };
    let whole = &data[start..end];
    if whole.len() <= STAMP || matches!(whole[0], b'\\' | b'*') {
        return (start, end + 1, None);
    }
    let (names, stamp) = whole.split_at(whole.len() - STAMP);
    let mut both = names.splitn(2, |b| *b == b'/');
    let name = both.next().unwrap_or_default();
    let stamp = stamp.iter().fold(0, |all, part| all << 7 | u32::from(part & 0x7F));
    (start, end + 1, Some(Line { name, folded: both.next().unwrap_or(name), stamp }))
}

/// What the line that starts at `start` is, under the folder whose own starts at `head`.
fn place(data: &[u8], head: usize, start: usize) -> Option<Place> {
    let line = line(data, start).2?;
    let head = head + 1; // (its `\`)
    let folder = &data[head..head + data[head..].iter().position(|b| *b == b'\n')?];
    let path = format!("{}\\{}", String::from_utf8_lossy(folder), String::from_utf8_lossy(line.name));
    Some(Place { path, folder: line.stamp & 1 != 0, hours: line.stamp >> 1 })
}

/// The best so far, by a number: how good, and where its folder's line and its own start. Each name of a folder once, however
/// many times it was added: a file that is saved often is so each time.
struct Best<'a> {
    data: &'a [u8],
    most: usize,
    all: Vec<(u32, usize, usize)>,
    /// The worst of them, once there are as many as wanted.
    least: Option<u32>,
    /// The folder's line there was before the last one taken, and that: the next is from there on.
    known: (usize, usize),
}

impl<'a> Best<'a> {
    fn new(data: &'a [u8], most: usize) -> Best<'a> {
        Best { data, most, all: Vec::with_capacity(most + 1), least: None, known: (0, 0) }
    }

    /// The lines come in their order.
    fn take(&mut self, worth: u32, start: usize) {
        if self.least.is_some_and(|least| worth <= least) {
            return;
        }
        let (data, (last, from)) = (self.data, self.known);
        let head = data[from..start].windows(2).rposition(|two| two == b"\n\\").map_or(last, |at| from + at + 1);
        self.known = (head, start - 1);
        let text = |at: usize| &data[at..seek(data, at, b"\n").unwrap_or(at)];
        let name = text(start).split_last_chunk::<STAMP>().map_or(&[][..], |parts| parts.0);
        let is = |at: usize| data[at..].starts_with(name) && data.get(at + name.len() + STAMP) == Some(&b'\n');
        let same = |one: &&mut (u32, usize, usize)| is(one.2) && (one.1 == head || text(one.1) == text(head));
        match self.all.iter_mut().find(same) {
            Some(one) if one.0 < worth => *one = (worth, head, start),
            Some(_) => return,
            None => self.all.push((worth, head, start)),
        }
        self.all.line_up_by_key(|one| Reverse(one.0));
        self.all.truncate(self.most);
        self.least = self.all.last().filter(|_| self.all.len() == self.most).map(|one| one.0);
    }

    fn places(self) -> Vec<Place> {
        self.all.iter().filter_map(|(_, head, start)| place(self.data, *head, *start)).collect()
    }
}

/// Of the names in `data` with all the words typed, the `most` that have them best and, of those as good, the last
/// changed. One word of a single letter finds nothing: it would half of them. Empty too once `stop` says so.
pub fn find(data: &[u8], typed: &str, most: usize, stop: &dyn Fn() -> bool) -> Vec<Place> {
    let typed = fold(typed);
    let mut words: Vec<&[u8]> = typed.split_whitespace().map(str::as_bytes).collect();
    words.line_up_by_key(|w| Reverse(w.len()));
    let Some(longest) = words.first().filter(|w| w.len() > 1) else { return Vec::new() };
    let whole = typed.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut best = Best::new(data, most);
    let mut from = 0;
    while from < data.len() {
        // (What begins in this part may end in the next.)
        let until = (from + PART).min(data.len());
        let part = &data[..(until + longest.len() - 1).min(data.len())];
        while let Some(at) = seek(part, from, longest) {
            let (start, next, line) = line(data, at);
            if let Some(line) = line {
                // (Where the longest was seen, if it is in what is looked through.)
                let seen = (at + line.folded.len() + STAMP + 1).checked_sub(next).unwrap_or(0);
                let worth = worth(&line, &words, whole.as_bytes(), seen);
                if worth > 0 {
                    best.take(worth << 20 | line.stamp >> 1, start);
                }
            }
            from = next;
            if from >= until {
                break;
            }
        }
        from = from.max(until);
        if stop() {
            return Vec::new();
        }
    }
    best.places()
}

/// Of the files in `data` whose name ends in one of those (`txt`), the last changed.
pub fn newest(data: &[u8], ends: &[&str], most: usize, stop: &dyn Fn() -> bool) -> Vec<Place> {
    let mut all: Vec<(Reverse<u32>, usize, usize)> = Vec::new();
    let (mut at, mut asked, mut head) = (0, 0, 0);
    while at < data.len() {
        let (start, next, line) = line(data, at);
        if data[start] == b'\\' {
            head = start;
        }
        if let Some(line) = line.filter(|line| line.stamp & 1 == 0)
            && let Some(dot) = line.name.iter().rposition(|b| *b == b'.')
            && ends.iter().any(|end| line.name[dot + 1..].eq_ignore_ascii_case(end.as_bytes()))
        {
            all.push((Reverse(line.stamp >> 1), head, start));
        }
        at = next;
        if at - asked > PART {
            asked = at;
            if stop() {
                return Vec::new();
            }
        }
    }
    all.line_up();
    all.into_iter().take(most).filter_map(|(_, head, start)| place(data, head, start)).collect()
}

/// How well those words are in that name; 0 if one isn't. All of it, its start, each at the start of a word, or anywhere;
/// one of two letters is only looked for at a word's start. The first word isn't before `seen`.
#[inline(always)]
fn worth(line: &Line, words: &[&[u8]], whole: &[u8], seen: usize) -> u32 {
    let text = line.folded;
    let mut starts = true;
    for (n, word) in words.iter().enumerate() {
        let (mut from, mut inside, mut first) = (if n == 0 { seen } else { 0 }, false, false);
        while let Some(at) = seek(text, from, word) {
            if begins(line, at) {
                first = true;
                break;
            }
            (inside, from) = (true, at + 1);
        }
        if !first && !(inside && word.len() > 2) {
            return 0;
        }
        starts &= first;
    }
    let stem = text.iter().rposition(|b| *b == b'.').map_or(text, |dot| &text[..dot]);
    match () {
        _ if stem.eq_ignore_ascii_case(whole) || text.eq_ignore_ascii_case(whole) => 4,
        _ if text.len() >= whole.len() && text[..whole.len()].eq_ignore_ascii_case(whole) => 3,
        _ if starts => 2,
        _ => 1,
    }
}

/// Whether a word starts there: after what is no letter, and at the capital of "myNotes".
#[inline(always)]
fn begins(line: &Line, at: usize) -> bool {
    let text = line.folded;
    let Some(before) = at.checked_sub(1).map(|i| text[i]) else { return true };
    !before.is_ascii_alphanumeric() && before < 0x80 || before.is_ascii_lowercase() && text[at].is_ascii_uppercase() || before.is_ascii_digit() != text[at].is_ascii_digit()
}

/// Whether all those words, folded, are in that text, whatever the capitals. (Accents have to be as they are typed.)
pub fn inside(text: &[u8], words: &[&str]) -> bool {
    words.iter().all(|word| !word.is_empty() && seek(text, 0, word.as_bytes()).is_some())
}

/// Where `word`, in small letters, is in `text` from `from` on, whatever the capitals there.
#[inline(always)]
fn seek(text: &[u8], from: usize, word: &[u8]) -> Option<usize> {
    let last = text.len().checked_sub(word.len())?;
    let is = |at: usize| text[at..at + word.len()].eq_ignore_ascii_case(word);
    let mut at = from;
    #[cfg(target_arch = "x86_64")]
    {
        use std::arch::x86_64::{_mm_and_si128, _mm_cmpeq_epi8, _mm_loadu_si128, _mm_movemask_epi8, _mm_or_si128, _mm_set1_epi8};
        // The places where both the first letter and the last are, sixteen at a time. (Every x64 has this.)
        // SAFETY: what is read is from `at` and from `at + word.len() - 1`, 16 bytes of each, and the last of those is
        // before `last + word.len()`, which is the end of the text.
        unsafe {
            let small = _mm_set1_epi8(0x20);
            let ends = [word[0], word[word.len() - 1]].map(|b| _mm_set1_epi8((b | 0x20) as i8));
            while at + 15 <= last {
                let same = |at: usize, end| _mm_cmpeq_epi8(_mm_or_si128(_mm_loadu_si128(text.as_ptr().add(at).cast()), small), end);
                let mut bits = _mm_movemask_epi8(_mm_and_si128(same(at, ends[0]), same(at + word.len() - 1, ends[1]))) as u32;
                while bits != 0 {
                    let one = at + bits.trailing_zeros() as usize;
                    if is(one) {
                        return Some(one);
                    }
                    bits &= bits - 1;
                }
                at += 16;
            }
        }
    }
    (at..=last).find(|at| is(*at))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made(folders: &[(&str, &[&str])]) -> Vec<u8> {
        let mut data = head(7, 0xAB).into_bytes();
        for (folder, names) in folders {
            write_folder(&mut data, folder);
            // (Each newer than the one before.)
            for (n, name) in names.iter().enumerate() {
                write_name(&mut data, name.trim_end_matches('\\'), name.ends_with('\\'), 100 + n as u32);
            }
        }
        data
    }

    fn found(data: &[u8], typed: &str) -> Vec<String> {
        find(data, typed, 9, &|| false).into_iter().map(|p| p.path).collect()
    }

    #[test]
    fn a_name_is_found_with_its_folder_the_best_first() {
        let data = made(&[(r"C:\Made up", &["Notes\\", "keynotes.txt", "my notes.txt", "MyNotes.md"]), (r"D:\", &["notes.txt", "Notes 2.txt", "España.txt", "x"])]);
        assert_eq!(read_head(&data), Some((7, 0xAB)));
        // All the name; its start; a word's, the last changed first; and the middle of one.
        assert_eq!(found(&data, "NOTES"), [r"C:\Made up\Notes", r"D:\notes.txt", r"D:\Notes 2.txt", r"C:\Made up\MyNotes.md", r"C:\Made up\my notes.txt", r"C:\Made up\keynotes.txt"]);
        let place = &find(&data, "notes", 9, &|| false)[0];
        assert_eq!((place.folder, place.hours), (true, 100));
        assert_eq!([found(&data, "espana"), found(&data, "ESPAÑA"), found(&data, "txt 2")], [[r"D:\España.txt"], [r"D:\España.txt"], [r"D:\Notes 2.txt"]]);
    }

    #[test]
    fn little_typed_finds_little() {
        let data = made(&[(r"C:\Made up", &["abc", "xab", "my-ab.txt", "myAb", "a"])]);
        assert!(found(&data, "").is_empty() && found(&data, "a").is_empty() && found(&data, "made").is_empty());
        assert_eq!(found(&data, "ab").len(), 3); // not inside a word
        assert_eq!(found(&data, "xab"), [r"C:\Made up\xab"]);
        assert_eq!(found(&data, "ab a").len(), 3);
    }

    #[test]
    fn what_was_added_is_found_and_what_was_cut_short_is_not_read() {
        let mut data = made(&[(r"C:\Made up", &["one.txt"])]);
        data.extend_from_slice(b"\nhalf a na");
        assert!(found(&data, "half").is_empty());
        data.push(b'\n');
        write_folder(&mut data, r"C:\Other");
        write_name(&mut data, "one more.txt", false, 500);
        assert_eq!(found(&data, "one"), [r"C:\Made up\one.txt", r"C:\Other\one more.txt"]);
        // Saved again and again, it is still one, as it was the last time; and leaves room for others.
        for n in 0..50 {
            write_folder(&mut data, r"C:\Made up");
            write_name(&mut data, "one.txt", false, 600 + n);
        }
        let all = find(&data, "one", 9, &|| false);
        assert_eq!(all.iter().map(|p| (&*p.path, p.hours)).collect::<Vec<_>>(), [(r"C:\Made up\one.txt", 649), (r"C:\Other\one more.txt", 500)]);
        // What no name can be is not written.
        let long = data.len();
        ["a\nb", r"a\b", "a/b", "", "*"].iter().for_each(|name| write_name(&mut data, name, false, 1));
        assert_eq!(data.len(), long);
        assert!(read_head(b"*0|1|2\n").is_none() && read_head(b"").is_none() && read_head(b"C:\\").is_none());
    }

    #[test]
    fn it_is_seen_wherever_it_falls() {
        // At each place of the sixteen, and over the edge of a part.
        for at in (0..40).chain(PART - 20..PART + 20) {
            let mut text = vec![b'.'; PART + 64];
            text[at..at + 5].copy_from_slice(b"NeEdl");
            assert_eq!(seek(&text, 0, b"needl"), Some(at));
            assert_eq!(seek(&text, at + 1, b"needl"), None);
        }
        assert_eq!([seek(b"ab", 0, b"abc"), seek(b"abc", 0, b"abc"), seek(b"{", 0, b"[")], [None, Some(0), None]);
        let mut data = made(&[(r"C:\Made up", &[])]);
        while data.len() < 2 * PART + 100 {
            write_name(&mut data, "some name or other.bin", false, 1);
            if data.len() > PART - 60 && data.len() < PART + 60 {
                let name = format!("needle {}", data.len());
                write_name(&mut data, &name, false, 1);
            }
        }
        assert!(found(&data, "needle").len() > 1);
        assert!(find(&data, "needle", 9, &|| true).is_empty()); // nobody wants it any more
    }

    #[test]
    fn the_last_changed_of_a_kind() {
        let data = made(&[(r"C:\Made up", &["a.txt", "b.TXT", "c.png", "d.txt\\", "txt", "e.md"])]);
        assert_eq!(newest(&data, &["txt", "md"], 2, &|| false).iter().map(|p| &*p.path).collect::<Vec<_>>(), [r"C:\Made up\e.md", r"C:\Made up\b.TXT"]);
        assert!(inside(b"Some WORDS here", &["words", "some"]) && !inside(b"Some words", &["word", "none"]));
    }
}
