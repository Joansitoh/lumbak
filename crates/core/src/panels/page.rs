//! A text of several lines being written: its caret, what is selected of it, what can be undone, the rows it takes in a box so
//! wide, and the lines of it that are things to do. The first line is its title.
//!
//! It is plain text through and through. A thing to do is a line that starts with a sign of its own ([`OPEN`] or [`DONE`]): the caret
//! is never before that sign, and nothing is left with one anywhere else.
// ponytail: no composing in place, as in `field`: an input method's text arrives once it is finished.
use std::ops::Range;

pub use crate::field::Way;

/// A line that is still to be done starts with this, and one that is done with this one. (Both are as long.)
pub const OPEN: char = '☐';
pub const DONE: char = '☑';
const MARK: usize = OPEN.len_utf8();
/// The most a text has, in bytes, and how much of what was done to it can be undone.
pub const LONG: usize = 60_000;
const STEPS: usize = 200;

fn mark(c: char) -> bool {
    c == OPEN || c == DONE
}

/// Something that was done: `gone` was at `at`, and `came` is there now. (With no `Debug`: it is what the user writes.)
struct Step {
    at: usize,
    gone: String,
    came: String,
    /// Where the caret was, and the other end of what was selected.
    was: (usize, usize),
    /// More of the same goes with it.
    open: bool,
}

/// (With no `Debug` either.)
#[derive(Default)]
pub struct Page {
    text: String,
    caret: usize,
    anchor: usize,
    half: Option<u16>,
    past: Vec<Step>,
    undone: Vec<Step>,
    /// How far along its row the caret wants to be, going up and down.
    wish: Option<f32>,
}

/// A row of it as it is seen: what of the text it has, with the space it was cut at, and without its line's sign or its end.
#[derive(Clone, PartialEq, Eq)]
pub struct Row {
    pub from: usize,
    pub to: usize,
    /// It is the first of its line; and that is one to do, which is done or not.
    pub first: bool,
    pub check: Option<bool>,
}

/// What a text is once every sign is where it can be: at the start of a line that isn't the title.
pub fn clean(text: &str) -> String {
    let mut all = String::with_capacity(text.len());
    for (n, line) in text.split('\n').enumerate() {
        if n > 0 {
            all.push('\n');
            all.extend(line.chars().next().filter(|c| mark(*c)));
        }
        all.extend(line.chars().filter(|c| !mark(*c) && (*c == '\t' || !c.is_control())).map(|c| if c == '\t' { ' ' } else { c }));
    }
    let end = all.floor_char_boundary(LONG);
    all.truncate(end);
    all
}

/// What was copied somewhere, with its things to do as ours.
fn read(text: &str) -> String {
    let lines = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<String> = lines.split('\n').map(|line| { let (sign, rest) = signed(line); sign.into_iter().chain(rest.chars()).collect() }).collect();
    clean(&format!("\n{}", lines.join("\n")))[1..].into()
}

/// A line's sign, as it may come from elsewhere, and the rest of it.
fn signed(line: &str) -> (Option<char>, &str) {
    let bare = line.trim_start();
    let bare = bare.strip_prefix("- ").filter(|rest| rest.starts_with('[')).unwrap_or(bare);
    let ways = [("[ ]", OPEN), ("[]", OPEN), ("[x]", DONE), ("[X]", DONE), ("☐", OPEN), ("☑", DONE), ("☒", DONE)];
    match ways.iter().find_map(|(way, sign)| Some((*sign, bare.strip_prefix(way)?))) {
        Some((sign, rest)) => (Some(sign), rest.strip_prefix(' ').unwrap_or(rest)),
        None => (None, line),
    }
}

/// The same for who reads it elsewhere: a sign has a space after it.
pub fn plain(text: &str) -> String {
    text.chars().fold(String::with_capacity(text.len()), |mut all, c| {
        all.push(c);
        if mark(c) {
            all.push(' ');
        }
        all
    })
}

/// How many of its lines are things to do, and how many of those are done.
pub fn done(text: &str) -> (usize, usize) {
    let signs = text.split('\n').filter_map(|line| line.chars().next().filter(|c| mark(*c)));
    signs.fold((0, 0), |(done, all), sign| (done + usize::from(sign == DONE), all + 1))
}

impl Page {
    pub fn new(text: &str) -> Page {
        let text = clean(text);
        Page { caret: text.len(), anchor: text.len(), text, ..Page::default() }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn caret(&self) -> usize {
        self.caret
    }

    pub fn selection(&self) -> Range<usize> {
        self.caret.min(self.anchor)..self.caret.max(self.anchor)
    }

    /// What there is to copy.
    pub fn picked(&self) -> String {
        plain(&self.text[self.selection()])
    }

    /// Where the line that has that byte starts, its sign included, and where it ends.
    fn line(&self, at: usize) -> Range<usize> {
        let from = self.text[..at].rfind('\n').map_or(0, |n| n + 1);
        from..self.text[at..].find('\n').map_or(self.text.len(), |n| at + n)
    }

    /// Whether a sign starts there.
    fn marked(&self, at: usize) -> bool {
        self.text[at..].starts_with(mark)
    }

    /// The nearest place the caret can be: in no letter, and after a sign.
    fn place(&self, at: usize) -> usize {
        let at = self.text.floor_char_boundary(at);
        if self.marked(at) { at + MARK } else { at }
    }

    fn put_caret(&mut self, at: usize, keeps: bool) -> bool {
        let before = (self.caret, self.anchor);
        self.caret = self.place(at);
        if !keeps {
            self.anchor = self.caret;
        }
        if let Some(last) = self.past.last_mut() {
            last.open = false;
        }
        before != (self.caret, self.anchor)
    }

    /// The caret goes to that byte; with `keeps`, what is on the way is selected. True if something changed.
    pub fn point(&mut self, at: usize, keeps: bool) -> bool {
        self.wish = None;
        self.put_caret(at, keeps)
    }

    /// The word that has that byte is selected, or the spaces.
    pub fn word(&mut self, at: usize) -> bool {
        let at = self.place(at);
        let line = self.line(at);
        let start = self.place(line.start);
        // (The line as one of a single row has it.)
        let mut one = crate::field::Field::long(LONG);
        one.paste(&self.text[start..line.end]);
        // (A field takes no spaces at its start.)
        let skipped = line.end - start - one.text().len();
        one.word((at - start).saturating_sub(skipped));
        let some = one.selection();
        let before = (self.caret, self.anchor);
        self.put_caret(start + skipped + some.start, false);
        self.put_caret(start + skipped + some.end, true);
        self.wish = None;
        before != (self.caret, self.anchor)
    }

    pub fn all(&mut self) -> bool {
        let before = (self.caret, self.anchor);
        self.point(0, false);
        self.point(self.text.len(), true);
        before != (self.caret, self.anchor)
    }

    /// The caret goes that way, a letter or a word; to an end, of its row, or of it all with `far`.
    pub fn go(&mut self, way: Way, far: bool, keeps: bool, rows: &[Row]) -> bool {
        let some = self.selection();
        let to = match way {
            Way::Home if far => 0,
            Way::End if far => self.text.len(),
            Way::Home => rows.get(row_of(rows, self.caret)).map_or(0, |row| row.from),
            Way::End => rows.get(row_of(rows, self.caret)).map_or(self.text.len(), |row| self.end(row)),
            // (With something selected it goes to that end of it.)
            Way::Left if !keeps && !far && !some.is_empty() => some.start,
            Way::Right if !keeps && !far && !some.is_empty() => some.end,
            Way::Left if far => self.before(),
            Way::Right if far => self.after(),
            Way::Left => self.back(self.caret),
            Way::Right => self.text.ceil_char_boundary((self.caret + 1).min(self.text.len())),
        };
        self.point(to, keeps)
    }

    /// The last place of a row that is still in it: before the space it was cut at.
    fn end(&self, row: &Row) -> usize {
        let goes_on = row.to < self.text.len() && !self.text[row.to..].starts_with('\n');
        if goes_on { self.text.floor_char_boundary(row.to - 1).max(row.from) } else { row.to }
    }

    /// The place before that one: over a sign, the end of the line before.
    fn back(&self, at: usize) -> usize {
        let one = self.text.floor_char_boundary(at.saturating_sub(1));
        if self.marked(one) { one.saturating_sub(1) } else { one }
    }

    /// Where the word before the caret starts; at the start of a line, the end of the one before.
    fn before(&self) -> usize {
        let start = self.place(self.line(self.caret).start);
        if self.caret <= start {
            return self.back(self.caret);
        }
        let text = self.text[start..self.caret].trim_end();
        start + text.rfind(char::is_whitespace).map_or(0, |i| i + text[i..].chars().next().map_or(0, char::len_utf8))
    }

    /// Where the word after the one the caret is in starts; at the end of a line, the start of the next.
    fn after(&self) -> usize {
        let end = self.line(self.caret).end;
        if self.caret == end {
            return (end + 1).min(self.text.len());
        }
        let word = self.text[self.caret..end].trim_start_matches(|c: char| !c.is_whitespace());
        end - word.trim_start().len()
    }

    /// The caret goes so many rows down, or up: as far along as it was. `wide` says how wide a text is, in the title or not.
    pub fn rise(&mut self, by: isize, keeps: bool, rows: &[Row], wide: &mut dyn FnMut(bool, &str) -> f32) -> bool {
        let at = row_of(rows, self.caret);
        let Some(row) = rows.get(at) else { return false };
        let wish = self.wish.unwrap_or_else(|| wide(row.from == 0, &self.text[row.from..self.caret]));
        let to = at as isize + by;
        let to = match rows.get(to.max(0) as usize) {
            _ if to < 0 => 0,
            None => self.text.len(),
            Some(row) => self.along(row, wish, wide),
        };
        let changed = self.put_caret(to, keeps);
        self.wish = Some(wish);
        changed
    }

    /// The byte of a row that is nearest to `x` px from where it starts.
    pub fn along(&self, row: &Row, x: f32, wide: &mut dyn FnMut(bool, &str) -> f32) -> usize {
        let end = self.end(row);
        let places: Vec<usize> = self.text[row.from..end].char_indices().map(|(at, _)| row.from + at).chain([end]).collect();
        let mut far = |at: usize| wide(row.from == 0, &self.text[row.from..at]);
        let after = places.partition_point(|at| far(*at) < x);
        match (places.get(after.saturating_sub(1)).copied(), places.get(after).copied()) {
            (Some(a), Some(b)) => if x - far(a) < far(b) - x { a } else { b },
            (a, b) => b.or(a).unwrap_or(end),
        }
    }

    /// What `WM_CHAR` brings: a letter, Enter, or what Windows makes of Backspace, Ctrl+Backspace and Ctrl+A, Z and Y. True if
    /// something changed.
    pub fn typed(&mut self, unit: u16) -> bool {
        let half = self.half.take();
        match unit {
            0x01 => self.all(),
            0x1a => self.undo(),
            0x19 => self.redo(),
            0x08 | 0x7f => self.erase(unit == 0x7f),
            0x0d | 0x0a => self.enter(),
            0xd800..=0xdbff => {
                self.half = Some(unit);
                false
            }
            _ => {
                let whole = half.and_then(|h| char::decode_utf16([h, unit]).next()?.ok());
                let c = whole.or(char::from_u32(unit.into())).filter(|c| !c.is_control() && !mark(*c));
                c.is_some_and(|c| self.put(c.encode_utf8(&mut [0; 4])))
            }
        }
    }

    /// Enter: a line after a thing to do is another; and one that says nothing yet is no more one.
    fn enter(&mut self) -> bool {
        let line = self.line(self.caret);
        if !self.marked(line.start) {
            return self.put("\n");
        }
        if self.selection().is_empty() && line.end == line.start + MARK {
            return self.change(line.start..line.end, "");
        }
        self.put(&format!("\n{OPEN}"))
    }

    fn erase(&mut self, words: bool) -> bool {
        let some = self.selection();
        if !some.is_empty() {
            return self.change(some, "");
        }
        // At the start of a thing to do, it is no more one.
        let start = self.line(self.caret).start;
        if self.marked(start) && self.caret == start + MARK {
            return self.change(start..self.caret, "");
        }
        let from = if words { self.before() } else { self.back(self.caret) };
        self.change(from..self.caret, "")
    }

    /// The Delete key: what is selected, or the letter after the caret, or all up to the next word.
    pub fn delete(&mut self, words: bool) -> bool {
        let some = self.selection();
        let to = if words { self.after() } else { self.text.ceil_char_boundary((self.caret + 1).min(self.text.len())) };
        self.change(if some.is_empty() { self.caret..to } else { some }, "")
    }

    /// What is selected goes, and is given to who asked. None: nothing was.
    pub fn cut(&mut self) -> Option<String> {
        let (some, picked) = (self.selection(), self.picked());
        self.change(some, "").then_some(picked)
    }

    /// What was copied, in place of what is selected.
    pub fn paste(&mut self, text: &str) -> bool {
        // (Its first line may be a thing to do: `change` sees to where it lands.)
        self.put(&read(text))
    }

    fn put(&mut self, text: &str) -> bool {
        !text.is_empty() && self.change(self.selection(), text)
    }

    /// The line with the caret, or each one selected, is a thing to do; or no more, if all were. In the title, the next line is.
    pub fn check(&mut self) -> bool {
        let some = self.selection();
        let title = self.line(0).end;
        if some.end <= title {
            self.point(title, false);
            return self.put(&format!("\n{OPEN}"));
        }
        let from = self.line(some.start.max(title + 1)).start;
        let to = self.line(some.end).end;
        let lines: Vec<&str> = self.text[from..to].split('\n').collect();
        let all = lines.iter().all(|line| line.starts_with(mark));
        let new = lines.iter().map(|line| if all { line[MARK..].into() } else if line.starts_with(mark) { line.to_string() } else { format!("{OPEN}{line}") }).collect::<Vec<_>>();
        // The caret stays at its letter, as far from the end as it was.
        let left = self.line(self.caret).end - self.caret;
        let nth = self.text[from..self.caret.max(from)].matches('\n').count();
        let caret = from + new[..=nth].iter().map(|line| line.len() + 1).sum::<usize>() - 1 - left.min(new[nth].len());
        if !self.change(from..to, &new.join("\n")) {
            return false;
        }
        self.point(caret, false);
        true
    }

    /// The thing to do at that byte is done, or not yet after all. The caret stays.
    pub fn turn(&mut self, at: usize) -> bool {
        let start = self.line(self.text.floor_char_boundary(at)).start;
        let to = match self.text[start..].chars().next() {
            Some(OPEN) => DONE,
            Some(DONE) => OPEN,
            _ => return false,
        };
        let was = (self.caret, self.anchor);
        let changed = self.change(start..start + MARK, to.encode_utf8(&mut [0; 4]));
        (self.caret, self.anchor) = was;
        changed
    }

    /// Something takes the place of that, and can be undone. False: nothing changed, or there is no room.
    fn change(&mut self, at: Range<usize>, new: &str) -> bool {
        let (mut from, mut to) = (at.start, at.end);
        let mut new = new.to_string();
        // A sign is only at the start of a line after the title: what comes to be before one takes it away; one that
        // would land in another place isn't put.
        let starts = |text: &str, at: usize| at > 0 && text[..at].ends_with('\n');
        if new.starts_with(mark) && !starts(&self.text, from) {
            // (Pasted in a thing to do that says nothing yet, it takes the place of its sign.)
            if self.text[..from].ends_with(mark) { from -= MARK } else { _ = new.drain(..MARK) }
        }
        let after = if new.is_empty() { starts(&self.text, from) } else { new.ends_with('\n') };
        if self.marked(to) && !after {
            to += MARK;
        }
        if self.text[from..to] == new || self.text.len() - (to - from) + new.len() > LONG {
            return false;
        }
        self.wish = None;
        self.undone.clear();
        let step = Step { at: from, gone: self.text[from..to].into(), came: new, was: (self.caret, self.anchor), open: true };
        self.text.replace_range(from..to, &step.came);
        let end = self.place(from + step.came.len());
        (self.caret, self.anchor) = (end, end);
        self.remember(step);
        true
    }

    /// Letters typed one after another are undone together, a word at a time; and so are those erased.
    fn remember(&mut self, step: Step) {
        if let Some(last) = self.past.last_mut().filter(|last| last.open) {
            let one = step.came.chars().count() == 1 && step.came != "\n";
            let begins = step.came.chars().all(|c| !c.is_whitespace()) && last.came.ends_with(char::is_whitespace);
            if one && step.gone.is_empty() && !last.came.is_empty() && !last.came.ends_with('\n') && step.at == last.at + last.came.len() && !begins {
                last.came += &step.came;
                return;
            }
            if step.came.is_empty() && last.came.is_empty() && step.at + step.gone.len() == last.at {
                last.gone.insert_str(0, &step.gone);
                last.at = step.at;
                return;
            }
        }
        if self.past.len() == STEPS {
            self.past.remove(0);
        }
        self.past.push(step);
    }

    pub fn undo(&mut self) -> bool {
        let Some(step) = self.past.pop() else { return false };
        self.text.replace_range(step.at..step.at + step.came.len(), &step.gone);
        (self.caret, self.anchor) = step.was;
        self.wish = None;
        self.undone.push(Step { open: false, ..step });
        if let Some(last) = self.past.last_mut() {
            last.open = false;
        }
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(step) = self.undone.pop() else { return false };
        self.text.replace_range(step.at..step.at + step.gone.len(), &step.came);
        let end = self.place(step.at + step.came.len());
        (self.caret, self.anchor) = (end, end);
        self.wish = None;
        self.past.push(step);
        true
    }
}

/// The row that has the caret there: where two meet, the second.
pub fn row_of(rows: &[Row], at: usize) -> usize {
    rows.partition_point(|row| row.from <= at).saturating_sub(1)
}

/// The rows a text takes, kept with it: after a change only the lines it touched are measured again.
#[derive(Default)]
pub struct Rows {
    text: String,
    room: (f32, f32),
    pub all: Vec<Row>,
}

impl Rows {
    /// Those of that text now, in `room` px, or `less` for a thing to do. `wide` says how wide a text is, in the title or not.
    pub fn again(&mut self, text: &str, room: f32, less: f32, wide: &mut dyn FnMut(bool, &str) -> f32) {
        let (old, new) = (self.text.as_bytes(), text.as_bytes());
        let fresh = self.room != (room, less) || self.all.is_empty();
        if !fresh && old == new {
            return;
        }
        // The same lines at the start and at the end: those up to the last break before the first difference, and those after
        // the first break past the last one.
        let same = if fresh { 0 } else { old.iter().zip(new).take_while(|(a, b)| a == b).count() };
        let from = new[..same].iter().rposition(|b| *b == b'\n').map_or(0, |n| n + 1);
        let most = if fresh { 0 } else { old.len().min(new.len()) - same };
        let tail = old.iter().rev().zip(new.iter().rev()).take(most).take_while(|(a, b)| a == b).count();
        let to = new[new.len() - tail..].iter().position(|b| *b == b'\n').map(|n| new.len() - tail + n);
        let shift = new.len() as isize - old.len() as isize;
        let kept = |row: &Row| to.is_some_and(|to| row.from as isize + shift > to as isize);
        let after: Vec<Row> = self.all.iter().filter(|row| kept(row)).map(|row| Row { from: row.from.wrapping_add_signed(shift), to: row.to.wrapping_add_signed(shift), ..*row }).collect();
        self.all.retain(|row| from > 0 && row.to < from);
        let mut at = from;
        for line in text[from..to.unwrap_or(text.len())].split('\n') {
            let check = line.chars().next().filter(|c| mark(*c)).map(|c| c == DONE);
            wrap((line, at, check), if check.is_some() { less } else { room }, wide, &mut self.all);
            at += line.len() + 1;
        }
        self.all.extend(after);
        self.room = (room, less);
        self.text.clear();
        self.text.push_str(text);
    }
}

/// The rows of any text: with neither title nor signs, and nothing of it kept.
pub fn cut(text: &str, room: f32, wide: &mut dyn FnMut(&str) -> f32) -> Vec<Row> {
    let (mut rows, mut at) = (Vec::new(), 0);
    for line in text.split('\n') {
        wrap((line, at, None), room, &mut |_, text| wide(text), &mut rows);
        at += line.len() + 1;
    }
    rows
}

/// The rows of a line that starts at `at`: cut after a space, or in a word that is wider than the room.
fn wrap((line, at, check): (&str, usize, Option<bool>), room: f32, wide: &mut dyn FnMut(bool, &str) -> f32, rows: &mut Vec<Row>) {
    let title = at == 0;
    let (mut from, mut first) = (if check.is_some() { MARK } else { 0 }, true);
    loop {
        let rest = &line[from..];
        // The most letters that fit, one at least: looked for by halves, among more and more of them. (In a long line only so many are
        // looked at each time: none is thinner than 1 px.)
        let places: Vec<usize> = rest.char_indices().map(|(i, c)| i + c.len_utf8()).take(room.max(0.0) as usize + 2).collect();
        let mut fit = |end: &usize| wide(title, rest[..*end].trim_end()) <= room;
        let mut some = places.len().min(32);
        while some < places.len() && fit(&places[some - 1]) {
            some = (some * 2).min(places.len());
        }
        let fits = places[..some].partition_point(|end| fit(end)).max(1);
        let mut end = places.get(fits - 1).copied().unwrap_or(0);
        if end < rest.len() {
            // (The spaces after it go with it.)
            if !rest[end..].starts_with(' ') && let Some(space) = rest[..end].rfind(' ') {
                end = space + 1;
            }
            end += rest[end..].len() - rest[end..].trim_start_matches(' ').len();
        }
        rows.push(Row { from: at + from, to: at + from + end, first, check });
        from += end;
        first = false;
        if from >= line.len() {
            return;
        }
    }
}

#[cfg(test)]
mod tests;
