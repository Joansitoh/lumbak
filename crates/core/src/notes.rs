//! The user's notes: which there are, in which notebook each is, and when they want to be reminded of one. They are in a file of their
//! own, and nowhere else: what a note says is `page`'s, and is never told in an error or a log.
use crate::line_up::LineUp;
use crate::page;
use crate::search::fold;
use crate::store::{self, Value};
use std::io;
use std::path::Path;

const FILE: &str = "notes.toml";
/// The most notes and notebooks there can be, and how long a notebook's name is, in letters.
const MOST: usize = 2000;
pub const BOOKS: usize = 12;
pub const NAME: usize = 40;
/// The one there always is: the program says its name.
pub const FIRST: u32 = 0;
/// An hour, and the hours of the day that are its evening and its morning.
const HOUR: i64 = 3600;
const EVENING: i64 = 20;
const MORNING: i64 = 9;

/// (With no `Debug`, as all of these: it is what the user writes.)
#[derive(Clone, PartialEq)]
pub struct Note {
    pub id: u32,
    pub book: u32,
    /// In seconds since 1970, as when its reminder is.
    pub changed: i64,
    pub remind: Option<i64>,
    pub text: String,
}

impl Note {
    pub fn title(&self) -> &str {
        self.text.split('\n').next().unwrap_or_default().trim()
    }

    /// The first thing it says under its title.
    pub fn line(&self) -> &str {
        self.text.split('\n').skip(1).map(|line| line.trim_start_matches([page::OPEN, page::DONE]).trim()).find(|line| !line.is_empty()).unwrap_or_default()
    }

    /// It says nothing at all.
    pub fn blank(&self) -> bool {
        self.text.chars().all(|c| c.is_whitespace() || c == page::OPEN || c == page::DONE)
    }
}

#[derive(Clone, PartialEq)]
pub struct Book {
    pub id: u32,
    pub name: String,
}

/// When to be reminded.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum When { Hour, Evening, Tomorrow }

impl When {
    pub const ALL: [When; 3] = [When::Hour, When::Evening, When::Tomorrow];

    /// In seconds since 1970, `past` seconds into the user's day. None: that is over by now, or about to.
    // ponytail: the night the clocks change, tomorrow is an hour off.
    pub fn at(self, now: i64, past: i64) -> Option<i64> {
        match self {
            When::Hour => Some(now + HOUR),
            When::Evening => (past + HOUR / 2 < EVENING * HOUR).then_some(now - past + EVENING * HOUR),
            When::Tomorrow => Some(now - past + (24 + MORNING) * HOUR),
        }
    }
}

#[derive(Default)]
pub struct Notes {
    pub books: Vec<Book>,
    pub all: Vec<Note>,
    last: u32,
    /// The one that was deleted last, and where it was.
    gone: Option<(usize, Note)>,
    /// There is a file, and nothing could be read of it: somebody has it. These aren't the user's, and `store` writes over nothing it
    /// couldn't read ([`joins`](Self::joins)).
    pub unread: bool,
}

impl Notes {
    // ponytail: all of them are one file, written whole; one file each if somebody ever has thousands of long ones.
    pub fn load(dir: &Path) -> Notes {
        let (table, mut notes) = (store::load(dir, FILE), Notes::default());
        notes.unread = table == store::Table::default() && std::fs::metadata(dir.join(FILE)).is_ok_and(|file| file.len() > 0);
        let number = |text: Option<&String>| text.and_then(|t| t.parse::<i64>().ok());
        for of in table.lists("book") {
            if let (Some(id), Some(name)) = (number(of.first()).and_then(|id| u32::try_from(id).ok()), of.get(1)) && id != FIRST && !notes.books.iter().any(|b| b.id == id) {
                notes.books.push(Book { id, name: name.clone() });
                notes.last = notes.last.max(id);
            }
        }
        for of in table.lists("note") {
            // (Whatever else is wrong in it, what it says is kept.)
            let Some(text) = of.last() else { continue };
            let own = number(of.first()).and_then(|id| u32::try_from(id).ok()).filter(|id| *id != FIRST && *id < u32::MAX && !notes.taken(*id));
            let id = own.unwrap_or(notes.last + 1);
            notes.last = notes.last.max(id);
            let book = number(of.get(1)).map(|id| id as u32).filter(|id| notes.books.iter().any(|b| b.id == *id)).unwrap_or(FIRST);
            notes.all.push(Note { id, book, changed: number(of.get(2)).unwrap_or(0), remind: number(of.get(3)), text: page::clean(text) });
        }
        notes
    }

    /// What was written while the file couldn't be read joins what it had. How much more each of its numbers is now.
    pub fn joins(&mut self, read: Notes) -> u32 {
        let (more, mut own) = (read.last, std::mem::replace(self, read));
        own.books.iter_mut().for_each(|b| b.id += more);
        own.all.iter_mut().chain(own.gone.as_mut().map(|gone| &mut gone.1)).for_each(|n| (n.id, n.book) = (n.id + more, if n.book == FIRST { FIRST } else { n.book + more }));
        self.last += own.last;
        self.books.append(&mut own.books);
        self.all.append(&mut own.all);
        self.gone = own.gone;
        more
    }

    fn taken(&self, id: u32) -> bool {
        self.all.iter().any(|n| n.id == id) || self.books.iter().any(|b| b.id == id)
    }

    /// All there is to write, for who writes it elsewhere. (A note that says nothing isn't kept.)
    pub fn told(&self) -> Told {
        let books = self.books.iter().enumerate().map(|(n, b)| (format!("book-{n}"), Value::List(vec![b.id.to_string(), b.name.clone()])));
        let notes = self.all.iter().filter(|n| !n.blank()).enumerate().map(|(i, n)| {
            (format!("note-{i}"), Value::List(vec![n.id.to_string(), n.book.to_string(), n.changed.to_string(), n.remind.map_or(String::new(), |at| at.to_string()), n.text.clone()]))
        });
        Told(books.chain(notes).collect())
    }

    pub fn of(&self, id: u32) -> Option<&Note> {
        self.all.iter().find(|n| n.id == id)
    }

    fn at(&mut self, id: u32) -> Option<&mut Note> {
        self.all.iter_mut().find(|n| n.id == id)
    }

    /// How many a notebook has.
    pub fn count(&self, book: u32) -> usize {
        self.all.iter().filter(|n| n.book == book && !n.blank()).count()
    }

    /// Those of a notebook, or, if something is searched, all that say it wherever they are: the last one changed first.
    pub fn list(&self, book: u32, searched: &str) -> Vec<&Note> {
        let words: Vec<String> = searched.split_whitespace().map(fold).collect();
        let says = |n: &Note| { let text = fold(&n.text); words.iter().all(|word| text.contains(word)) };
        let mut all: Vec<&Note> = self.all.iter().filter(|n| if words.is_empty() { n.book == book } else { says(n) }).collect();
        all.line_up_by_key(|n| (std::cmp::Reverse(n.changed), std::cmp::Reverse(n.id)));
        all
    }

    fn next(&mut self) -> u32 {
        self.last += 1;
        self.last
    }

    /// A new one, which says nothing yet. None: there are too many.
    pub fn add(&mut self, book: u32, now: i64) -> Option<u32> {
        if self.all.len() >= MOST {
            return None;
        }
        let id = self.next();
        self.all.push(Note { id, book, changed: now, remind: None, text: String::new() });
        Some(id)
    }

    /// What one says now. False: it did already.
    pub fn write(&mut self, id: u32, text: &str, now: i64) -> bool {
        let Some(note) = self.at(id).filter(|n| n.text != text) else { return false };
        (note.text, note.changed) = (text.into(), now);
        true
    }

    /// Those that say nothing go, but that one.
    pub fn sweep(&mut self, but: Option<u32>) {
        self.all.retain(|n| Some(n.id) == but || !n.blank());
    }

    pub fn delete(&mut self, id: u32) -> bool {
        let Some(at) = self.all.iter().position(|n| n.id == id) else { return false };
        self.gone = Some((at, self.all.remove(at)));
        true
    }

    /// The last one deleted is back. Which one it is.
    pub fn undelete(&mut self) -> Option<u32> {
        let (at, mut note) = self.gone.take()?;
        if note.book != FIRST && !self.books.iter().any(|b| b.id == note.book) {
            note.book = FIRST;
        }
        let id = note.id;
        self.all.insert(at.min(self.all.len()), note);
        Some(id)
    }

    /// And now it is gone for good.
    pub fn forget(&mut self) {
        self.gone = None;
    }

    pub fn remind(&mut self, id: u32, at: Option<i64>) {
        self.at(id).into_iter().for_each(|n| n.remind = at);
    }

    /// When the next reminder is.
    pub fn next_due(&self) -> Option<i64> {
        self.all.iter().filter_map(|n| n.remind).min()
    }

    /// Those whose time has come, which are not to be told again.
    pub fn due(&mut self, now: i64) -> Vec<&Note> {
        let due = self.all.iter_mut().filter(|n| n.remind.is_some_and(|at| at <= now));
        due.map(|n| { n.remind = None; &*n }).collect()
    }

    /// A new notebook. None: it has no name, or there are too many.
    pub fn new_book(&mut self, name: &str) -> Option<u32> {
        let name: String = name.trim().chars().take(NAME).collect();
        if name.is_empty() || self.books.len() + 1 >= BOOKS {
            return None;
        }
        let id = self.next();
        self.books.push(Book { id, name });
        Some(id)
    }

    /// A notebook with nothing in it goes. False: it has something, or it is the one there always is.
    pub fn drop_book(&mut self, id: u32) -> bool {
        let empty = id != FIRST && self.count(id) == 0;
        if empty {
            self.books.retain(|b| b.id != id);
            // (Those it still has say nothing.)
            self.all.retain(|n| n.book != id);
        }
        empty
    }
}

/// What there is to write.
pub struct Told(Vec<(String, Value)>);

impl Told {
    pub fn save(self, dir: &Path) -> io::Result<()> {
        let values: Vec<(&str, Value)> = self.0.iter().map(|(key, value)| (&**key, value.clone())).collect();
        store::save(dir, FILE, &values)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> std::path::PathBuf {
        let dir = store::default_dir().join(name);
        _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn with(notes: &mut Notes, book: u32, text: &str, now: i64) -> u32 {
        let id = notes.add(book, now).unwrap();
        notes.write(id, text, now);
        id
    }

    #[test]
    fn what_is_written_is_there_the_next_time() {
        let dir = dir("notes");
        assert!(Notes::load(&dir).all.is_empty());
        let mut notes = Notes::default();
        let work = notes.new_book("  Client \"work\" ").unwrap();
        let a = with(&mut notes, FIRST, "Shopping\n☑milk\n☐bread \\ more", 100);
        let b = with(&mut notes, work, "Ñandú\n\nline\u{2028}x", 200);
        notes.remind(b, Some(500));
        notes.add(FIRST, 300);
        notes.told().save(&dir).unwrap();
        let mut read = Notes::load(&dir);
        assert!(read.books == notes.books && read.all == notes.all[..2]);
        assert_eq!((read.count(FIRST), read.count(work), read.next_due()), (1, 1, Some(500)));
        // A new one is no other's.
        assert!(![a, b, work].contains(&read.add(FIRST, 1).unwrap()));
        assert_eq!((read.of(a).unwrap().title(), read.of(a).unwrap().line(), read.of(b).unwrap().line()), ("Shopping", "milk", "line\u{2028}x"));
    }

    #[test]
    fn a_file_that_makes_no_sense_is_set_aside() {
        let dir = dir("notes-bad");
        std::fs::write(dir.join(FILE), "what is this").unwrap();
        assert!(Notes::load(&dir).all.is_empty());
        assert_eq!(std::fs::read_to_string(dir.join("notes.toml.bad")).unwrap(), "what is this");
        // One with some lines wrong: a copy, and all that can be read of it, however odd.
        let odd = "book-0 = [\"3\", \"Work\"]\nnote-0 = [\"3\", \"9\", \"x\", \"\", \"one\"]\nnote-1 = [\"alone\"]\nnote-2 = [broken\nnote-3 = [\"7\", \"3\", \"5\", \"9\", \"☐T\\u000Amore\"]\n";
        std::fs::write(dir.join(FILE), odd).unwrap();
        let notes = Notes::load(&dir);
        assert_eq!(notes.all.iter().map(|n| (n.book, n.text.as_str())).collect::<Vec<_>>(), [(0, "one"), (0, "alone"), (3, "T\nmore")]);
        assert!(notes.all.iter().all(|n| notes.all.iter().filter(|o| o.id == n.id).count() == 1 && n.id != 3));
        assert_eq!(std::fs::read_to_string(dir.join("notes.toml.bad")).unwrap(), odd);
    }

    /// Somebody has the file open as nobody else may read it.
    #[test]
    fn what_is_written_while_the_file_cannot_be_read_joins_it() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = dir("notes-held");
        let mut notes = Notes::default();
        let (work, a) = (notes.new_book("Work").unwrap(), with(&mut notes, FIRST, "a", 1));
        notes.told().save(&dir).unwrap();
        let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(dir.join(FILE)).unwrap();
        let mut own = Notes::load(&dir);
        assert!(own.unread && own.all.is_empty());
        let mine = own.new_book("Mine").unwrap();
        let b = with(&mut own, mine, "b", 2);
        assert!(own.told().save(&dir).is_err());
        drop(held);
        let read = Notes::load(&dir);
        assert!(!read.unread);
        let more = own.joins(read);
        own.told().save(&dir).unwrap();
        let all = Notes::load(&dir);
        assert_eq!(all.all.iter().map(|n| (n.id, n.book, n.text.as_str())).collect::<Vec<_>>(), [(a, FIRST, "a"), (b + more, mine + more, "b")]);
        assert_eq!(all.books.iter().map(|b| b.id).collect::<Vec<_>>(), [work, mine + more]);
    }

    #[test]
    fn the_last_changed_is_first_and_a_search_looks_in_all() {
        let mut notes = Notes::default();
        let work = notes.new_book("Work").unwrap();
        let (a, b, c) = (with(&mut notes, FIRST, "Canción\nuna", 1), with(&mut notes, FIRST, "Other", 2), with(&mut notes, work, "A plan\nuna cancion", 3));
        let of = |notes: &Notes, book, searched| notes.list(book, searched).iter().map(|n| n.id).collect::<Vec<_>>();
        assert_eq!((of(&notes, FIRST, ""), of(&notes, FIRST, " CANCION  una "), of(&notes, FIRST, "zz")), (vec![b, a], vec![c, a], vec![]));
        assert!(notes.write(a, "Canción\ndos", 9) && !notes.write(a, "Canción\ndos", 10));
        assert_eq!(of(&notes, FIRST, ""), [a, b]);
    }

    #[test]
    fn one_deleted_can_come_back() {
        let mut notes = Notes::default();
        let work = notes.new_book("Work").unwrap();
        let (a, b) = (with(&mut notes, work, "a", 1), with(&mut notes, FIRST, "b", 2));
        assert!(!notes.drop_book(work) && !notes.drop_book(FIRST) && notes.delete(a) && !notes.delete(a));
        assert!(notes.drop_book(work));
        assert!(notes.undelete() == Some(a) && notes.undelete().is_none());
        assert_eq!(notes.all.iter().map(|n| (n.id, n.book)).collect::<Vec<_>>(), [(a, FIRST), (b, FIRST)]);
        notes.delete(a);
        notes.forget();
        assert!(notes.undelete().is_none());
        let empty = notes.add(FIRST, 5).unwrap();
        notes.write(empty, " \n☐", 6);
        assert_eq!(notes.count(FIRST), 1);
        notes.sweep(Some(empty));
        assert_eq!(notes.all.len(), 2);
        notes.sweep(None);
        assert_eq!(notes.all.len(), 1);
    }

    #[test]
    fn a_reminder_is_told_once() {
        let mut notes = Notes::default();
        let (a, b) = (with(&mut notes, FIRST, "a", 1), with(&mut notes, FIRST, "b", 2));
        notes.remind(a, Some(100));
        notes.remind(b, Some(50));
        assert_eq!(notes.next_due(), Some(50));
        assert!(notes.due(49).is_empty());
        assert_eq!(notes.due(70).iter().map(|n| n.id).collect::<Vec<_>>(), [b]);
        assert_eq!((notes.next_due(), notes.due(1000).len(), notes.next_due()), (Some(100), 1, None));
    }

    #[test]
    fn the_times_offered_are_still_to_come() {
        let (day, hour) = (1_000 * 24 * HOUR, HOUR);
        let at = |past: i64| When::ALL.map(|when| when.at(day + past, past).map(|at| (at - day) as f32 / hour as f32));
        assert_eq!(at(10 * hour), [Some(11.0), Some(20.0), Some(33.0)]);
        assert_eq!(at(19 * hour + 1800), [Some(20.5), None, Some(33.0)]);
        assert_eq!(at(0), [Some(1.0), Some(20.0), Some(33.0)]);
    }

    #[test]
    fn there_are_only_so_many_notebooks() {
        let mut notes = Notes::default();
        assert!(notes.new_book("  ").is_none());
        (0..99).for_each(|_| _ = notes.new_book(&"ñ".repeat(99)));
        assert!(notes.books.len() == BOOKS - 1 && notes.books[0].name.chars().count() == NAME);
    }
}
