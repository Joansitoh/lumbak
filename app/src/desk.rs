//! The user's notes while they are open in the quick settings, and when the next reminder is. What there is of them is
//! `lumbak_core::notes`'s, how one is written `lumbak_core::page`'s, and how all of it looks `bar/quick/subview/notes.rs`'s.
//!
//! They are read when their subview opens and dropped when it closes: meanwhile only the time of the next reminder is known, which the
//! loop's minute looks at. What changes is written a moment later on a worker, whole and beside the old file (`store`); if that fails (a full
//! disk) nothing is dropped, and it is tried again each minute and at the end. What a note says is never told anywhere else: not in
//! an error, and nothing here has a `Debug`.
use crate::{WM_PAD, pad, post};
use lumbak_core::field::Field;
use lumbak_core::notes::{FIRST, NAME, Note, Notes, When};
use lumbak_core::page::{self, Page};
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

/// How long after a change it is written, and how long one that was deleted can come back, ms.
const SOON: u32 = 700;
const BACK: u32 = 7000;

/// What a click on something of them does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Does {
    Book(u32),
    /// A new notebook, whose name is written; and one with nothing in it goes.
    NewBook,
    DropBook(u32),
    /// The box of the search, and that of the name; and what the note says, wherever in it.
    Search,
    Name,
    Text,
    Add,
    Open(u32),
    /// The line is a thing to do, or no more.
    Check,
    /// The times to be reminded at are offered, or not any more; one of them; and none.
    Remind,
    At(When),
    Never,
    Copy,
    Delete,
    Undelete,
}

/// What has the keyboard.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum On { Page, Search, Name }

/// The quiet word under a note.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Word { Nothing, Saving, Saved, Failed, Copied }

pub struct Desk {
    pub notes: Notes,
    pub book: u32,
    /// The note that is open. (There is always one: a new one, if there is no other.)
    pub open: u32,
    pub page: Page,
    pub search: Field,
    pub name: Field,
    pub on: On,
    /// Where there is no room for both, the note is in the place of the list.
    pub reading: bool,
    pub asks: bool,
    pub word: Word,
    /// The last one deleted can still come back.
    pub gone: bool,
    /// It has just been.
    again: bool,
    /// Something isn't written yet; and how many times it is being.
    changed: bool,
    writing: u32,
}

#[derive(Default)]
struct State {
    /// Where they are kept. (None, in a trial: nowhere.)
    dir: Option<PathBuf>,
    desk: Option<Desk>,
    /// Their subview is open.
    shown: bool,
    /// When the next reminder is, in seconds since 1970.
    next: Option<i64>,
    /// What there was of them when they were last in memory.
    about: About,
    saves: usize,
    forgets: usize,
}

/// What their tile says of them: how many there are, the last one's title, and when the next reminder is, with its note's.
#[derive(Clone, Default)]
pub struct About {
    pub many: usize,
    pub last: String,
    pub next: Option<(i64, String)>,
    /// Every reminder there is, for the calendar: when, of which note, and its title.
    pub all: Vec<(i64, u32, String)>,
}

impl About {
    fn of(notes: &Notes) -> About {
        let title = |n: &Note| n.title().trim_start_matches([page::OPEN, page::DONE]).trim().to_string();
        let written = || notes.all.iter().filter(|n| !n.blank());
        let all: Vec<_> = notes.all.iter().filter_map(|n| Some((n.remind?, n.id, title(n)))).collect();
        let next = all.iter().min_by_key(|(at, ..)| *at).map(|(at, _, title)| (*at, title.clone()));
        About { many: written().count(), last: written().max_by_key(|n| (n.changed, n.id)).map_or_else(String::new, title), next, all }
    }
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

/// One writes at a time, and nothing older than what is written already: which was the last, of those `State::save` counts.
static WRITTEN: Mutex<u64> = Mutex::new(0);
/// How it went, for the loop.
static WENT: Mutex<Vec<bool>> = Mutex::new(Vec::new());

fn state<T>(does: impl FnOnce(&mut State) -> T) -> T {
    STATE.with_borrow_mut(does)
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |t| t.as_secs() as i64)
}

/// They are kept there; and the time of the next reminder is known from now on.
pub fn begin(dir: Option<PathBuf>) {
    let notes = dir.as_deref().map(Notes::load).unwrap_or_default();
    state(|s| *s = State { dir, next: notes.next_due(), about: About::of(&notes), ..State::default() });
}

pub fn about() -> About {
    state(|s| s.desk.as_ref().map_or_else(|| s.about.clone(), |desk| About::of(&desk.notes)))
}

/// Something is done with the notes, which are read if they weren't.
pub fn with<T>(does: impl FnOnce(&mut Desk) -> T) -> T {
    state(|s| {
        s.shown = true;
        let dir = &s.dir;
        let desk = s.desk.get_or_insert_with(|| Desk::new(dir.as_deref().map(Notes::load).unwrap_or_default()));
        if desk.open == 0 {
            desk.first();
        }
        let done = does(desk);
        let (changed, gone, again) = (desk.changed, desk.gone, std::mem::take(&mut desk.again));
        unsafe {
            if changed && s.saves == 0 {
                s.saves = SetTimer(None, 0, SOON, None);
            }
            // (Each one deleted has all of its time.)
            if s.forgets != 0 && (!gone || again) {
                _ = KillTimer(None, std::mem::take(&mut s.forgets));
            }
            if gone && s.forgets == 0 {
                s.forgets = SetTimer(None, 0, BACK, None);
            }
        }
        done
    })
}

/// One of its timers fired. True if it was: what is shown may be another.
pub fn ticks(timer: usize) -> bool {
    state(|s| {
        if timer == 0 || (timer != s.saves && timer != s.forgets) {
            return false;
        }
        unsafe { _ = KillTimer(None, timer) };
        if timer == s.saves {
            s.saves = 0;
            s.save();
        } else {
            s.forgets = 0;
            if let Some(desk) = &mut s.desk {
                desk.gone = false;
                desk.notes.forget();
            }
        }
        true
    })
}

/// Their subview is no more: what isn't written is now, and once it is they are out of memory.
pub fn leave() {
    STATE.with(|state| {
        // (What shows them may be dropped in the middle of anything.)
        let Ok(mut s) = state.try_borrow_mut() else { return };
        if !std::mem::take(&mut s.shown) {
            return;
        }
        if let Some(desk) = &mut s.desk {
            desk.notes.sweep(None);
            desk.notes.forget();
            desk.gone = false;
            // (One that couldn't be written stays, and opens as it was.)
            (desk.on, desk.reading, desk.asks) = (On::Page, false, false);
            if desk.notes.of(desk.open).is_none() {
                desk.open = 0;
            }
        }
        s.save();
        s.rest();
    });
}

/// A worker has said how it went. True if one had.
pub fn went() -> bool {
    let went = std::mem::take(&mut *WENT.lock().unwrap_or_else(PoisonError::into_inner));
    went.iter().for_each(|well| state(|s| s.wrote(*well)));
    !went.is_empty()
}

/// The loop's minute. What there is to be reminded of now, if anything, of the notes and of the calendar: its title, and what else it says.
pub fn minute() -> Option<(String, String)> {
    let mut due = notes_due();
    due.append(&mut crate::plan::due());
    let named = |title: String| if title.is_empty() { crate::say("Reminder", "Recordatorio").to_string() } else { title };
    match due.len() {
        0 => None,
        1 => due.pop().map(|(title, line)| (named(title), line)),
        n => Some((crate::say(format!("{n} reminders"), format!("{n} recordatorios")), due.into_iter().map(|(title, _)| named(title)).collect::<Vec<_>>().join(" · "))),
    }
}

/// The notes whose time has come: the title and the first line of each.
fn notes_due() -> Vec<(String, String)> {
    state(|s| {
        // What couldn't be written is tried again.
        if s.desk.as_ref().is_some_and(|desk| desk.word == Word::Failed) {
            s.heal();
            s.save();
        }
        let now = now();
        if s.next().is_none_or(|at| at > now) {
            return Vec::new();
        }
        let dir = &s.dir;
        let desk = s.desk.get_or_insert_with(|| Desk::new(dir.as_deref().map(Notes::load).unwrap_or_default()));
        let due: Vec<(String, String)> = desk.notes.due(now).iter().map(|n| (n.title().to_string(), n.line().to_string())).collect();
        desk.changed |= !due.is_empty();
        s.next = None;
        s.save();
        s.rest();
        due
    })
}

/// lumbak ends, or Windows does: what isn't written is, now and here.
pub fn end() {
    crate::plan::end();
    // (It may come in the middle of something.)
    _ = STATE.try_with(|state| {
        let Ok(mut s) = state.try_borrow_mut() else { return };
        s.heal();
        let State { dir: Some(dir), desk: Some(desk), .. } = &mut *s else { return };
        if desk.changed || desk.writing > 0 {
            // (What a worker is writing is waited for; and one that comes later has nothing newer.)
            let mut last = WRITTEN.lock().unwrap_or_else(PoisonError::into_inner);
            *last = next_of_all();
            desk.changed = desk.notes.told().save(dir).is_err();
        }
    });
}

/// The number of a writing: later ones have a higher one.
fn next_of_all() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl State {
    fn next(&self) -> Option<i64> {
        self.desk.as_ref().map_or(self.next, |desk| desk.notes.next_due())
    }

    /// What has changed is written, on a worker.
    fn save(&mut self) {
        let Some(desk) = self.desk.as_mut().filter(|desk| desk.changed) else { return };
        desk.changed = false;
        desk.writing += 1;
        let Some(dir) = self.dir.clone() else { return self.wrote(true) };
        let (told, number) = (desk.notes.told(), next_of_all());
        let writes = move || {
            let mut last = WRITTEN.lock().unwrap_or_else(PoisonError::into_inner);
            let well = *last > number || told.save(&dir).is_ok();
            if well {
                *last = number.max(*last);
            }
            drop(last);
            WENT.lock().unwrap_or_else(PoisonError::into_inner).push(well);
            post(WM_PAD);
        };
        if std::thread::Builder::new().spawn(writes).is_err() {
            self.wrote(false);
        }
    }

    fn wrote(&mut self, well: bool) {
        let Some(desk) = &mut self.desk else { return };
        desk.writing = desk.writing.saturating_sub(1);
        desk.changed |= !well;
        if !well {
            desk.word = Word::Failed;
        } else if !desk.changed && desk.writing == 0 && desk.word != Word::Copied {
            desk.word = Word::Saved;
        }
        self.rest();
    }

    /// Out of memory, if nobody sees them and all is written.
    fn rest(&mut self) {
        if !self.shown && self.desk.as_ref().is_some_and(|desk| !desk.changed && desk.writing == 0) {
            self.next = self.next();
            self.about = self.desk.as_ref().map(|desk| About::of(&desk.notes)).unwrap_or_default();
            self.desk = None;
        }
    }

    /// The file that couldn't be read may be read now: what has been written meanwhile joins it.
    fn heal(&mut self) {
        let (Some(dir), Some(desk)) = (&self.dir, self.desk.as_mut().filter(|desk| desk.notes.unread)) else { return };
        let read = Notes::load(dir);
        if !read.unread {
            let more = desk.notes.joins(read);
            desk.open += more;
            desk.book += if desk.book == FIRST { 0 } else { more };
        }
    }
}

impl Desk {
    fn new(notes: Notes) -> Desk {
        // (A file nobody could read is no reason to think that there are none.)
        let word = if notes.unread { Word::Failed } else { Word::Nothing };
        let mut desk = Desk { notes, book: FIRST, open: 0, page: Page::default(), search: Field::default(), name: Field::long(NAME * 4), on: On::Page, reading: false, asks: false, word, gone: false, again: false, changed: false, writing: 0 };
        // The last one that was written, wherever it is.
        let last = desk.notes.all.iter().max_by_key(|n| (n.changed, n.id)).map(|n| (n.id, n.book));
        match last {
            Some((id, book)) => {
                desk.book = book;
                desk.turn_to(id);
            }
            None => desk.first(),
        }
        desk
    }

    /// The first of the notebook, or a new one if it has none.
    fn first(&mut self) {
        match self.notes.list(self.book, "").first().map(|n| n.id) {
            Some(id) => self.turn_to(id),
            None => self.add(),
        }
    }

    fn turn_to(&mut self, id: u32) {
        if self.open == id {
            return;
        }
        (self.open, self.asks) = (id, false);
        self.notes.sweep(Some(id));
        self.page = Page::new(self.notes.of(id).map_or("", |n| &n.text));
        if self.word != Word::Failed {
            self.word = Word::Nothing;
        }
    }

    fn add(&mut self) {
        // (One that says nothing yet will do.)
        let blank = self.notes.list(self.book, "").iter().find(|n| n.blank()).map(|n| n.id);
        if let Some(id) = blank.or_else(|| self.notes.add(self.book, now())) {
            self.turn_to(id);
        }
    }

    /// What the note says is another. True if it is, or if only its caret is elsewhere (`moved`).
    pub fn wrote(&mut self, moved: bool) -> bool {
        if moved && self.notes.write(self.open, self.page.text(), now()) {
            self.touch();
        }
        moved
    }

    fn touch(&mut self) {
        self.changed = true;
        self.word = Word::Saving;
    }

    /// When that note is to remind of itself.
    pub fn reminds(&self) -> Option<i64> {
        self.notes.of(self.open)?.remind
    }

    /// When a time that is offered would be. None: it isn't, today.
    pub fn at(when: When) -> Option<i64> {
        let t = unsafe { GetLocalTime() };
        when.at(now(), i64::from(t.wHour) * 3600 + i64::from(t.wMinute) * 60 + i64::from(t.wSecond))
    }

    pub fn does(&mut self, what: Does) {
        match what {
            Does::Book(id) => {
                self.search.clear();
                self.book = id;
                self.on = On::Page;
                self.first();
            }
            Does::NewBook => {
                self.name.clear();
                self.on = On::Name;
            }
            Does::DropBook(id) => {
                if self.notes.drop_book(id) {
                    self.touch();
                    self.book = FIRST;
                    self.first();
                }
            }
            Does::Search => self.on = On::Search,
            Does::Name | Does::Text => {}
            Does::Add => {
                self.search.clear();
                (self.on, self.reading) = (On::Page, true);
                self.add();
            }
            Does::Open(id) => {
                (self.on, self.reading) = (On::Page, true);
                if let Some(book) = self.notes.of(id).map(|n| n.book) {
                    // (Found from another notebook: there it is.)
                    self.book = book;
                    self.turn_to(id);
                }
            }
            Does::Check => {
                self.on = On::Page;
                let changed = self.page.check();
                self.wrote(changed);
            }
            Does::Remind => self.asks = !self.asks,
            Does::At(_) | Does::Never => {
                // (A note that says nothing has nothing to remind of.)
                self.asks = false;
                let at = if let Does::At(when) = what { Desk::at(when) } else { None };
                if at != self.reminds() {
                    self.notes.remind(self.open, at);
                    self.touch();
                }
            }
            Does::Copy => pad::copy(page::plain(self.page.text())),
            Does::Delete => {
                let said = self.notes.of(self.open).is_some_and(|n| !n.blank());
                if self.notes.delete(self.open) {
                    // (One that said nothing has nothing to come back for.)
                    (self.gone, self.again) = (said, said);
                    self.reading = false;
                    self.open = 0;
                    if said { self.touch() } else { self.notes.forget() }
                    self.first();
                }
            }
            Does::Undelete => {
                self.gone = false;
                if let Some(id) = self.notes.undelete() {
                    self.touch();
                    self.does(Does::Open(id));
                }
            }
        }
    }

    /// The name that is written is that of a new notebook, which is the one that shows; or it was nothing.
    pub fn named(&mut self) {
        self.on = On::Page;
        if let Some(id) = self.notes.new_book(self.name.text()) {
            self.touch();
            self.search.clear();
            self.book = id;
            self.first();
        }
    }

    /// Esc: what it leaves before the subview. False if there is nothing. (`narrow`: the note is in the place of the list.)
    pub fn back(&mut self, narrow: bool) -> bool {
        match self {
            Desk { on: On::Name, .. } => self.on = On::Page,
            Desk { asks: true, .. } => self.asks = false,
            Desk { reading: true, .. } if narrow => (self.reading, self.on) = (false, On::Search),
            _ if self.search.clear() => {}
            _ => return false,
        }
        true
    }

    /// The next of the list, or the one before.
    pub fn step(&mut self, by: isize) {
        let list: Vec<u32> = self.notes.list(self.book, self.search.text()).iter().map(|n| n.id).collect();
        let at = list.iter().position(|id| *id == self.open).map_or(0, |at| at.saturating_add_signed(by));
        if let Some(id) = list.get(at) {
            self.turn_to(*id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (What the workers say is for a loop, and there is one: these go one at a time.)
    static ALONE: Mutex<()> = Mutex::new(());

    fn alone() -> std::sync::MutexGuard<'static, ()> {
        ALONE.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("lumbak2-app-notes-{name}-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn write(text: &str) {
        with(|desk| {
            let changed = text.encode_utf16().fold(false, |any, unit| desk.page.typed(unit) | any);
            desk.wrote(changed);
        });
    }

    /// As the loop does once a worker is done.
    fn settle() {
        for _ in 0..200 {
            went();
            if state(|s| s.desk.as_ref().is_none_or(|d| d.writing == 0)) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("it isn't written");
    }

    #[test]
    fn what_is_written_is_kept_and_they_are_out_of_memory_once_closed() {
        let _alone = alone();
        let dir = dir("kept");
        begin(Some(dir.clone()));
        write("Shopping\rmilk");
        assert!(with(|desk| desk.word) == Word::Saving);
        assert!(ticks(state(|s| s.saves)));
        settle();
        assert!(with(|desk| desk.word) == Word::Saved && Notes::load(&dir).all[0].text == "Shopping\nmilk");
        write("!");
        leave();
        settle();
        assert!(state(|s| s.desk.is_none()) && Notes::load(&dir).all[0].text == "Shopping\nmilk!");
        // One that says nothing leaves nothing.
        with(|desk| desk.does(Does::Add));
        assert_eq!(with(|desk| (desk.notes.all.len(), desk.page.text().len())), (2, 0));
        leave();
        assert!(state(|s| s.desk.is_none()));
        _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn what_could_not_be_written_stays_until_it_can() {
        let _alone = alone();
        let dir = dir("full");
        // (Where the folder would be there is a file: nothing can be written there.)
        std::fs::write(&dir, "in the way").unwrap();
        begin(Some(dir.clone()));
        write("Don't lose me");
        leave();
        settle();
        assert!(state(|s| s.desk.as_ref().is_some_and(|d| d.word == Word::Failed && d.changed)));
        std::fs::remove_file(&dir).unwrap();
        assert!(minute().is_none());
        settle();
        assert!(state(|s| s.desk.is_none()) && Notes::load(&dir).all[0].text == "Don't lose me");
        // And at the end, at once.
        write("\u{1}Last words");
        end();
        assert_eq!(Notes::load(&dir).all[0].text, "Last words");
        _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_reminder_comes_once_also_after_starting_again() {
        let _alone = alone();
        let dir = dir("reminds");
        begin(Some(dir.clone()));
        write("Call\rthe plumber");
        with(|desk| desk.does(Does::At(When::Hour)));
        assert!(with(|desk| desk.reminds()).is_some_and(|at| at > now() + 3500));
        assert!(minute().is_none());
        with(|desk| { let id = desk.open; desk.notes.remind(id, Some(now() - 5)); desk.touch(); });
        leave();
        settle();
        begin(Some(dir.clone()));
        assert!(state(|s| s.desk.is_none() && s.next.is_some()));
        assert_eq!(minute(), Some(("Call".into(), "the plumber".into())));
        settle();
        assert!(minute().is_none() && state(|s| s.desk.is_none()) && Notes::load(&dir).next_due().is_none());
        _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn one_deleted_comes_back_where_it_was() {
        begin(None);
        write("One");
        with(|desk| desk.does(Does::Add));
        write("Two");
        with(|desk| desk.does(Does::Delete));
        assert!(with(|desk| desk.gone && desk.page.text() == "One"));
        with(|desk| desk.does(Does::Undelete));
        assert!(with(|desk| !desk.gone && desk.page.text() == "Two" && desk.notes.all.len() == 2));
        with(|desk| desk.does(Does::Delete));
        assert!(ticks(state(|s| s.forgets)) && with(|desk| !desk.gone && desk.notes.undelete().is_none()));
        // The last one too: there is a new one in its place, and nothing to undo for that one.
        with(|desk| desk.does(Does::Delete));
        assert!(with(|desk| desk.gone && desk.page.text().is_empty() && desk.notes.all.len() == 1));
        with(|desk| desk.does(Does::Delete));
        assert!(with(|desk| !desk.gone && desk.notes.all.len() == 1));
    }

    #[test]
    fn a_notebook_shows_its_own_and_one_with_nothing_can_go() {
        begin(None);
        write("One");
        with(|desk| { desk.does(Does::NewBook); desk.name.paste("Work"); desk.named(); });
        let work = with(|desk| desk.book);
        assert!(work != FIRST && with(|desk| desk.page.text().is_empty() && desk.on == On::Page));
        with(|desk| desk.does(Does::DropBook(work)));
        assert!(with(|desk| desk.book == FIRST && desk.page.text() == "One" && desk.notes.books.is_empty()));
        with(|desk| { desk.does(Does::NewBook); desk.named(); });
        assert!(with(|desk| desk.notes.books.is_empty()));
        // Esc leaves one thing at a time.
        with(|desk| { desk.does(Does::Open(desk.open)); desk.does(Does::Remind); });
        assert!(with(|desk| desk.back(true) && desk.back(true) && !desk.reading && !desk.back(true)));
    }
}
