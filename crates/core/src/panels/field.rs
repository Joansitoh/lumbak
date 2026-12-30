//! A line of text being typed, with its caret and what is selected of it. Who only types never moves the caret: it is at the
//! end, where a search is typed.
// ponytail: no composing in place: an input method's text arrives once it is finished.
use std::cell::Cell;
use std::ops::Range;

/// More than anybody searches, in bytes; what comes after isn't taken.
const LONG: usize = 100;

/// (With no `Debug`: it may be a key that is being typed.)
pub struct Field {
    text: String,
    /// The most it takes.
    most: usize,
    /// Where the next letter goes, in bytes; and where what is selected begins or ends, on the other side. The next letter
    /// takes the place of what is between the two.
    caret: usize,
    anchor: usize,
    /// The first half of a character beyond 16 bits, until the second arrives.
    half: Option<u16>,
    /// What is typed is a password: nothing of it is given out, and what goes is cleared from memory.
    secret: bool,
    /// It is of something that is kept as it is written, also a space before anything ([`Field::of`]); and it may have more than one line.
    exact: bool,
    breaks: bool,
    /// How far it is rolled to the left, for who draws it: one longer than its box stays where it is while its caret is seen.
    pub rolled: Cell<f32>,
}

/// A key that moves the caret.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way { Left, Right, Home, End }

impl Default for Field {
    fn default() -> Self {
        Field::long(LONG)
    }
}

impl Field {
    /// One that takes `most` bytes.
    pub fn long(most: usize) -> Self {
        Field { text: String::new(), most, caret: 0, anchor: 0, half: None, secret: false, exact: false, breaks: false, rolled: Cell::new(0.0) }
    }

    /// One for a password. (With all its room from the start: growing would leave a copy behind.)
    pub fn secret(most: usize) -> Self {
        let mut field = Field::long(most);
        (field.text, field.secret) = (String::with_capacity(most), true);
        field
    }

    /// One of what is kept somewhere, as it is there to the last space, and wiped as a password. `breaks`: it may have more than one line.
    pub fn of(text: &str, most: usize, breaks: bool) -> Self {
        let mut field = Field::secret(most.max(text.len()));
        field.text.push_str(text);
        (field.caret, field.anchor, field.exact, field.breaks) = (text.len(), text.len(), true, breaks);
        field
    }

    pub fn is_secret(&self) -> bool {
        self.secret
    }

    /// It is of something that is kept ([`Field::of`]): it may be seen, though it is as secret as a password.
    pub fn is_kept(&self) -> bool {
        self.exact
    }

    /// As it is to be seen: a dot for each letter, with the same caret and the same selected.
    pub fn masked(&self) -> Field {
        const DOT: &str = "•";
        let upto = |at: usize| self.text[..at].chars().count() * DOT.len();
        let text = DOT.repeat(self.text.chars().count());
        Field { most: text.len(), text, caret: upto(self.caret), anchor: upto(self.anchor), half: None, secret: false, exact: false, breaks: false, rolled: self.rolled.clone() }
    }

    /// What was copied, after what there is or in place of what is selected; what can't be typed is left out. True if
    /// something changed.
    pub fn paste(&mut self, text: &str) -> bool {
        let (mut changed, breaks) = (false, self.breaks);
        for c in text.chars().take(self.most).filter(|c| !c.is_control() || breaks && matches!(c, '\n' | '\t')) {
            changed |= self.put(c);
        }
        changed
    }

    /// Another line, if it may have more than one. True if something changed.
    pub fn enter(&mut self) -> bool {
        self.breaks && self.put('\n')
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// All of it is selected.
    pub fn selected(&self) -> bool {
        !self.text.is_empty() && self.selection() == (0..self.text.len())
    }

    /// What is selected, in bytes: nothing, where the caret is.
    pub fn selection(&self) -> Range<usize> {
        self.caret.min(self.anchor)..self.caret.max(self.anchor)
    }

    /// What there is to copy.
    pub fn picked(&self) -> &str {
        if self.secret { "" } else { &self.text[self.selection()] }
    }

    /// The same, of one that keeps something ([`Field::of`]): for who may have what it says.
    pub fn chosen(&self) -> &str {
        &self.text[self.selection()]
    }

    pub fn caret(&self) -> usize {
        self.caret
    }

    /// Empty it. False if it was.
    pub fn clear(&mut self) -> bool {
        (self.caret, self.anchor) = (0, 0);
        self.rolled.set(0.0);
        if self.secret {
            let some = !self.text.is_empty();
            self.wipe();
            return some;
        }
        !std::mem::take(&mut self.text).is_empty()
    }

    /// All its room is cleared, also where there were letters that are gone, and is kept.
    fn wipe(&mut self) {
        let mut all = std::mem::take(&mut self.text).into_bytes();
        all.resize(all.capacity(), 0);
        crate::mail::wipe(&mut all);
        all.clear();
        self.text = String::from_utf8(all).unwrap_or_default();
    }

    /// What is selected goes, and nobody wants it.
    fn erase(&mut self) -> bool {
        let gone = self.cut();
        let some = gone.is_some();
        if let Some(gone) = gone.filter(|_| self.secret) {
            crate::mail::wipe(&mut gone.into_bytes());
        }
        some
    }

    /// What is selected goes, and is given to who asked. None: nothing was.
    pub fn cut(&mut self) -> Option<String> {
        let some = self.selection();
        if some.is_empty() { return None }
        (self.caret, self.anchor) = (some.start, some.start);
        // (With all its room: it may be a password.)
        let mut gone = String::with_capacity(some.len());
        gone.extend(self.text.drain(some));
        Some(gone)
    }

    /// The caret goes to that byte (or the start of the letter it is in): with `keeps`, what is on the way is selected. True if
    /// something changed.
    pub fn point(&mut self, at: usize, keeps: bool) -> bool {
        let before = (self.caret, self.anchor);
        self.caret = self.text.floor_char_boundary(at);
        if !keeps { self.anchor = self.caret; }
        before != (self.caret, self.anchor)
    }

    /// The word that has that byte is selected, or the spaces.
    pub fn word(&mut self, at: usize) -> bool {
        let at = self.text.floor_char_boundary(at);
        let Some(kind) = self.text[at..].chars().next().or_else(|| self.text.chars().next_back()).map(sort) else { return false };
        let same = |c: &char| sort(*c) == kind;
        let from = at - self.text[..at].chars().rev().take_while(same).map(char::len_utf8).sum::<usize>();
        let to = at + self.text[at..].chars().take_while(same).map(char::len_utf8).sum::<usize>();
        let before = (self.caret, self.anchor);
        (self.anchor, self.caret) = (from, to);
        before != (self.caret, self.anchor)
    }

    /// The caret goes that way, a letter or a word; with `keeps`, selecting. True if something changed.
    pub fn go(&mut self, way: Way, words: bool, keeps: bool) -> bool {
        let some = self.selection();
        let to = match way {
            Way::Home => 0,
            Way::End => self.text.len(),
            // (With something selected it goes to that end of it.)
            Way::Left if !keeps && !words && !some.is_empty() => some.start,
            Way::Right if !keeps && !words && !some.is_empty() => some.end,
            Way::Left if words => self.before(),
            Way::Right if words => self.after(),
            Way::Left => self.text.floor_char_boundary(self.caret.saturating_sub(1)),
            Way::Right => self.text.ceil_char_boundary((self.caret + 1).min(self.text.len())),
        };
        self.point(to, keeps)
    }

    /// The Delete key: what is selected, or the letter after the caret, or all up to the next word.
    pub fn delete(&mut self, words: bool) -> bool {
        if self.selection().is_empty() { self.go(Way::Right, words, true); }
        self.erase()
    }

    /// Where the word before the caret starts.
    fn before(&self) -> usize {
        let text = self.text[..self.caret].trim_end();
        text.rfind(char::is_whitespace).map_or(0, |i| i + text[i..].chars().next().map_or(0, char::len_utf8))
    }

    /// Where the word after the one the caret is in starts.
    fn after(&self) -> usize {
        let rest = &self.text[self.caret..];
        let word = rest.trim_start_matches(|c: char| !c.is_whitespace());
        self.text.len() - word.trim_start().len()
    }

    /// What `WM_CHAR` brings: a letter, or what Windows makes of Backspace, Ctrl+Backspace and Ctrl+A.
    /// True if something changed.
    pub fn typed(&mut self, unit: u16) -> bool {
        let half = self.half.take();
        match unit {
            0x01 => { let was = self.selected(); (self.anchor, self.caret) = (0, self.text.len()); !was && self.selected() }
            0x08 | 0x7f => {
                if self.selection().is_empty() { self.go(Way::Left, unit == 0x7f, true); }
                self.erase()
            }
            0xd800..=0xdbff => {
                self.half = Some(unit);
                false
            }
            _ => {
                let whole = half.and_then(|h| char::decode_utf16([h, unit]).next()?.ok());
                whole.or(char::from_u32(unit.into())).is_some_and(|c| !c.is_control() && self.put(c))
            }
        }
    }

    fn put(&mut self, c: char) -> bool {
        let went = self.erase();
        // A space before anything would only push the text along.
        let room = self.text.len() + c.len_utf8() <= self.most && (self.exact || c != ' ' || !self.text.is_empty());
        if room {
            self.text.insert(self.caret, c);
            self.caret += c.len_utf8();
            self.anchor = self.caret;
        }
        room || went
    }
}

impl Drop for Field {
    fn drop(&mut self) {
        if self.secret {
            self.wipe();
        }
    }
}

/// What a double click takes together: letters and figures, spaces, or signs.
fn sort(c: char) -> u8 {
    if c.is_alphanumeric() || c == '_' { 0 } else if c.is_whitespace() { 1 } else { 2 }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BACK: &str = "\u{8}";
    const BACK_WORD: &str = "\u{7f}";
    const ALL: &str = "\u{1}";

    /// What is left after typing all this.
    fn after(typed: &[&str]) -> String {
        let mut f = Field::default();
        typed.concat().encode_utf16().for_each(|u| _ = f.typed(u));
        f.text().to_string()
    }

    /// It is seen as dots, wherever its caret is, and nothing of it is given out nor left in its room.
    #[test]
    fn a_password_is_only_dots_and_leaves_nothing() {
        let mut f = Field::secret(40);
        f.paste("contraseña");
        f.go(Way::Left, false, false);
        f.go(Way::Left, false, true);
        let seen = f.masked();
        assert_eq!((seen.text(), seen.caret(), seen.selection()), ("••••••••••", 24, 24..27));
        assert_eq!(f.picked(), "");
        let mut other = Field::secret(100);
        assert!(other.paste(&"ñ1".repeat(33)) && other.typed(1) && other.cut().is_some_and(|gone| gone.capacity() == 99));
        assert!(f.typed(8) && f.text() == "contrasea" && f.text.capacity() == 40);
        let (at, room) = (f.text.as_ptr(), f.text.capacity());
        assert!(f.clear() && !f.clear() && f.text.as_ptr() == at && f.text.capacity() == room);
        let mut all = std::mem::take(&mut f.text).into_bytes();
        // SAFETY: clearing wrote all of its room.
        assert!(all.spare_capacity_mut().iter().all(|b| unsafe { b.assume_init() } == 0));
    }

    #[test]
    fn what_is_kept_stays_as_it_is() {
        let mut f = Field::of(" a\tb ", 20, false);
        assert!(f.text() == " a\tb " && !f.enter() && f.paste("c\nd") && f.text() == " a\tb cd" && f.picked().is_empty());
        assert!(f.clear() && f.typed(0x20) && f.text() == " ");
        let mut f = Field::of("", 20, true);
        assert!(f.paste("one\r\n\ttwo") && f.enter() && f.text() == "one\n\ttwo\n");
        assert!(f.typed(1) && f.chosen() == "one\n\ttwo\n" && f.typed(0x78) && f.text() == "x");
        // (One longer than it would take is there whole.)
        assert_eq!(Field::of("longer", 2, false).text(), "longer");
    }

    #[test]
    fn letters_go_at_the_end() {
        assert_eq!(after(&["cal", "ñ é"]), "calñ é");
    }

    #[test]
    fn a_letter_in_two_halves_arrives_whole() {
        assert_eq!(after(&["a😀b"]), "a😀b");
        let mut f = Field::default();
        // A half alone is nothing, and doesn't spoil the letter after it.
        assert!(!f.typed(0xd83d) && f.typed(0x61) && !f.typed(0xde00));
        assert_eq!(f.text(), "a");
    }

    #[test]
    fn backspace_takes_the_last_letter() {
        assert_eq!(after(&["cañ", BACK]), "ca");
        assert_eq!(after(&["a😀", BACK]), "a");
        assert!(!Field::default().typed(8));
    }

    #[test]
    fn ctrl_backspace_takes_the_last_word_and_its_spaces() {
        assert_eq!(after(&["visual studio  ", BACK_WORD]), "visual ");
        assert_eq!(after(&["visual ", BACK_WORD]), "");
        assert!(!Field::default().typed(0x7f));
    }

    #[test]
    fn with_all_selected_a_letter_takes_its_place() {
        assert_eq!(after(&["visual", ALL, "c", "a"]), "ca");
    }

    #[test]
    fn with_all_selected_backspace_empties_it() {
        assert_eq!(after(&["visual studio", ALL, BACK]), "");
        assert_eq!(after(&["visual studio", ALL, BACK_WORD]), "");
    }

    #[test]
    fn nothing_to_select_changes_nothing() {
        let mut f = Field::default();
        assert!(!f.typed(1) && !f.selected());
    }

    #[test]
    fn clear_says_whether_there_was_anything() {
        let mut f = Field::default();
        assert!(f.typed(0x61) && f.clear() && !f.clear());
    }

    #[test]
    fn enter_escape_and_tab_are_not_text() {
        assert_eq!(after(&["a\r\n\u{1b}\tb"]), "ab");
    }

    #[test]
    fn it_doesnt_begin_with_a_space_nor_grow_forever() {
        assert_eq!(after(&["  a"]), "a");
        assert_eq!(after(&[&"x".repeat(LONG + 20)]).len(), LONG);
        let mut longer = Field::long(300);
        "x".repeat(400).encode_utf16().for_each(|u| _ = longer.typed(u));
        assert_eq!(longer.text().len(), 300);
    }

    #[test]
    fn the_caret_goes_by_letters_and_words_and_selects_on_its_way() {
        let mut f = Field::long(300);
        f.paste("el año que viene");
        assert!(f.go(Way::Left, true, false) && f.caret() == "el año que ".len() && f.go(Way::Left, true, false) && f.go(Way::Left, true, false));
        assert_eq!(f.caret(), 3);
        // (A letter of two bytes is one.)
        assert!(f.go(Way::Right, false, false) && f.go(Way::Right, false, true) && f.picked() == "ñ");
        assert!(f.go(Way::Left, false, false) && f.caret() == 4 && f.picked().is_empty(), "it goes to that end of what was selected");
        assert!(f.typed(0x78) && f.text() == "el axño que viene");
        assert!(f.go(Way::Right, true, false) && f.caret() == "el axño ".len());
        assert!(f.go(Way::Home, false, true) && f.picked() == "el axño " && f.typed(0x7a) && f.text() == "zque viene" && f.caret() == 1);
        assert!(!f.go(Way::Home, false, true) || f.picked() == "z");
        assert!(f.go(Way::End, false, false) && !f.go(Way::Right, false, false) && !f.delete(false));
    }

    #[test]
    fn what_is_selected_is_cut_deleted_or_pasted_over() {
        let mut f = Field::long(300);
        f.paste("abre el bloc, ya");
        assert!(f.word(9) && f.picked() == "bloc" && f.cut().as_deref() == Some("bloc") && f.text() == "abre el , ya" && f.cut().is_none());
        assert!(f.paste("paint") && f.text() == "abre el paint, ya" && f.caret() == 13);
        assert!(f.delete(false) && f.text() == "abre el paint ya" && f.go(Way::Home, false, false) && f.delete(true) && f.text() == "el paint ya");
        assert!(f.point(3, false) && f.point(8, true) && f.picked() == "paint" && f.typed(8) && f.text() == "el  ya");
        // (Past its end it is the last word; and in nothing there is none.)
        assert!(f.word(99) && f.picked() == "ya" && !Field::default().word(0) && !Field::default().delete(true));
        assert!(f.point(1, false) && f.typed(1) && f.selected() && !f.typed(1));
    }

    #[test]
    fn what_is_pasted_goes_where_letters_do() {
        let mut f = Field::long(5);
        assert!(f.paste("a\r\nb") && f.text() == "ab");
        // No more than it takes, and in place of what is selected.
        assert!(f.paste("cdefgh") && f.text() == "abcde" && !f.paste("x"));
        assert!(f.typed(1) && f.paste("z") && f.text() == "z" && !f.paste(""));
    }
}
