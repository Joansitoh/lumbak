//! A line of text being typed. The caret is always at its end, where a search is typed.
// ponytail: no moving the caret, no selecting a part and no composing in place (an input method's text
// arrives once it is finished). A caret position here, and its place in the drawing, when a field needs
// to be edited in the middle.

/// More than anybody searches, in bytes; what comes after isn't taken.
const LONG: usize = 100;

/// (With no `Debug`: it may be a key that is being typed.)
pub struct Field {
    text: String,
    /// The most it takes.
    most: usize,
    /// All of it is selected: the next letter takes its place.
    selected: bool,
    /// The first half of a character beyond 16 bits, until the second arrives.
    half: Option<u16>,
}

impl Default for Field {
    fn default() -> Self {
        Field::long(LONG)
    }
}

impl Field {
    /// One that takes `most` bytes.
    pub fn long(most: usize) -> Self {
        Field { text: String::new(), most, selected: false, half: None }
    }

    /// What was copied, after what there is or in place of what is selected; what can't be typed is left out. True if
    /// something changed.
    pub fn paste(&mut self, text: &str) -> bool {
        let mut changed = false;
        for c in text.chars().take(self.most).filter(|c| !c.is_control()) {
            changed |= self.put(c);
        }
        changed
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn selected(&self) -> bool {
        self.selected
    }

    /// Empty it. False if it was.
    pub fn clear(&mut self) -> bool {
        self.selected = false;
        !std::mem::take(&mut self.text).is_empty()
    }

    /// What `WM_CHAR` brings: a letter, or what Windows makes of Backspace, Ctrl+Backspace and Ctrl+A.
    /// True if something changed.
    pub fn typed(&mut self, unit: u16) -> bool {
        let half = self.half.take();
        match unit {
            0x01 => !self.text.is_empty() && !std::mem::replace(&mut self.selected, true),
            0x08 | 0x7f if self.selected => self.clear(),
            0x08 => self.text.pop().is_some(),
            0x7f => self.drop_word(),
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
        if self.selected {
            self.clear();
        }
        // A space before anything would only push the text along.
        let room = self.text.len() + c.len_utf8() <= self.most && !(c == ' ' && self.text.is_empty());
        if room {
            self.text.push(c);
        }
        room
    }

    /// The last word and the spaces after it.
    fn drop_word(&mut self) -> bool {
        let kept = self.text.trim_end().rfind(char::is_whitespace).map_or(0, |i| i + self.text[i..].chars().next().map_or(0, char::len_utf8));
        let changed = kept < self.text.len();
        self.text.truncate(kept);
        changed
    }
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
        f.text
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
    fn what_is_pasted_goes_where_letters_do() {
        let mut f = Field::long(5);
        assert!(f.paste("a\r\nb") && f.text() == "ab");
        // No more than it takes, and in place of what is selected.
        assert!(f.paste("cdefgh") && f.text() == "abcde" && !f.paste("x"));
        assert!(f.typed(1) && f.paste("z") && f.text() == "z" && !f.paste(""));
    }
}
