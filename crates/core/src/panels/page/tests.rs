use super::*;

const BACK: &str = "\u{8}";

/// Every letter is 10 px, and 20 in the title.
fn wide(title: bool, text: &str) -> f32 {
    text.chars().count() as f32 * if title { 20.0 } else { 10.0 }
}

fn typed(page: &mut Page, text: &str) {
    text.encode_utf16().for_each(|unit| _ = page.typed(unit));
}

fn rows(text: &str, room: f32) -> Rows {
    let mut rows = Rows::default();
    rows.again(text, room, room - 20.0, &mut wide);
    rows
}

fn says(rows: &Rows, text: &str) -> Vec<String> {
    rows.all.iter().map(|row| text[row.from..row.to].to_string()).collect()
}

#[test]
fn it_is_written_as_any_text() {
    let mut page = Page::default();
    typed(&mut page, "Title\rone two😀");
    assert_eq!(page.text(), "Title\none two😀");
    typed(&mut page, &BACK.repeat(2));
    typed(&mut page, "\u{7f}\u{7f}");
    assert_eq!(page.text(), "Title\n");
    typed(&mut page, "\u{7f}s\u{1}x");
    assert_eq!(page.text(), "x");
    assert!(!Page::default().typed(8) && !Page::default().delete(false) && !Page::default().undo() && !Page::default().redo());
    // More than there is room for isn't taken, and spoils nothing.
    let mut page = Page::new(&"a".repeat(LONG));
    assert!(!page.typed(0x62) && page.text().len() == LONG && !page.undo());
}

#[test]
fn what_was_done_is_undone_by_words_and_done_again() {
    let mut page = Page::default();
    typed(&mut page, "one two");
    typed(&mut page, BACK);
    typed(&mut page, "\u{1a}");
    assert_eq!(page.text(), "one two");
    typed(&mut page, "\u{1a}");
    assert_eq!(page.text(), "one ");
    typed(&mut page, "\u{1a}\u{1a}");
    assert_eq!(page.text(), "");
    typed(&mut page, "\u{19}\u{19}\u{19}\u{19}");
    assert_eq!(page.text(), "one tw");
    page.all();
    assert_eq!(page.cut().as_deref(), Some("one tw"));
    assert!(page.undo() && page.selection() == (0..6) && page.text() == "one tw");
    // Something new, and there is nothing to do again.
    typed(&mut page, "x");
    assert!(!page.redo());
}

#[test]
fn a_thing_to_do_is_followed_by_another_until_one_says_nothing() {
    let mut page = Page::default();
    typed(&mut page, "List");
    assert!(page.check());
    typed(&mut page, "milk\rbread\r");
    assert_eq!(page.text(), "List\n☐milk\n☐bread\n☐");
    typed(&mut page, "\rrest");
    assert_eq!(page.text(), "List\n☐milk\n☐bread\nrest");
    assert_eq!(done(page.text()), (0, 2));
    let was = page.caret();
    assert!(page.turn(7) && page.caret() == was && !page.turn(0) && !page.turn(was));
    assert_eq!((page.text(), done(page.text())), ("List\n☑milk\n☐bread\nrest", (1, 2)));
    assert!(page.undo());
    assert_eq!(done(page.text()), (0, 2));
}

#[test]
fn the_caret_is_never_before_a_sign_nor_is_a_sign_out_of_its_place() {
    let mut page = Page::new("T\n☐milk\n☐bread");
    let all = rows(page.text(), 500.0).all;
    // From the start of a thing to do, to the end of the line before.
    page.point(2, false);
    assert_eq!(page.caret(), 5);
    page.go(Way::Left, false, false, &all);
    assert_eq!(page.caret(), 1);
    page.go(Way::Right, false, false, &all);
    assert_eq!(page.caret(), 5);
    // Joined with the one before, its sign goes.
    page.go(Way::End, false, false, &all);
    assert!(page.delete(false));
    assert_eq!(page.text(), "T\n☐milkbread");
    page.undo();
    page.point(5, false);
    typed(&mut page, BACK);
    assert_eq!(page.text(), "T\nmilk\n☐bread");
    typed(&mut page, BACK);
    assert_eq!(page.text(), "Tmilk\n☐bread");
    // Without its title, the first line is the title.
    page.point(0, false);
    page.point(6, true);
    assert!(page.delete(false));
    assert_eq!(page.text(), "bread");
}

#[test]
fn what_is_pasted_brings_its_things_to_do_where_they_can_be() {
    let mut page = Page::default();
    assert!(page.paste("- [ ] a\r\n- [x] b\r\n\tc ☐ d\u{7}"));
    assert_eq!(page.text(), "a\n☑b\n c  d");
    typed(&mut page, "\r");
    assert!(page.paste("[ ] e"));
    assert_eq!(page.text(), "a\n☑b\n c  d\n☐e");
    // In one that says nothing yet, it is that one; and in the middle of a line it is text.
    typed(&mut page, "\r");
    assert!(page.paste("☑ f\n☐ g") && page.text().ends_with("☐e\n☑f\n☐g"));
    assert!(page.paste("☐ h") && page.text().ends_with("\n☐gh"));
    page.all();
    assert_eq!(page.picked().lines().nth(1), Some("☑ b"));
    let mut other = Page::default();
    assert!(other.paste(&page.picked()) && other.text() == page.text());
    assert_eq!(clean("☐ T\n☐ a\n- [ ] b\r\n ☐c"), " T\n☐ a\n- [ ] b\n c");
    assert!(!page.paste(""));
}

#[test]
fn several_lines_are_made_things_to_do_at_once_and_back() {
    let mut page = Page::new("T\none\n☑two\nthree");
    page.point(4, false);
    page.point(page.text().len(), true);
    assert!(page.check());
    assert_eq!(page.text(), "T\n☐one\n☑two\n☐three");
    assert_eq!(page.caret(), page.text().len());
    page.point(7, false);
    assert!(page.check());
    assert_eq!((page.text(), &page.text()[page.caret()..page.caret() + 1]), ("T\none\n☑two\n☐three", "e"));
    assert!(page.check() && page.undo() && page.undo());
    assert_eq!(page.text(), "T\n☐one\n☑two\n☐three");
}

#[test]
fn a_row_is_cut_at_a_space_or_in_a_word_too_long() {
    let text = "Ti\none two three\n\n☐aaaa bbbb\nabcdefghijklmno";
    let all = rows(text, 80.0);
    assert_eq!(says(&all, text), ["Ti", "one two ", "three", "", "aaaa ", "bbbb", "abcdefgh", "ijklmno"]);
    assert_eq!(all.all.iter().map(|row| (row.first, row.check)).collect::<Vec<_>>()[3..6], [(true, None), (true, Some(false)), (false, Some(false))]);
    assert_eq!(says(&rows("", 80.0), ""), [""]);
    // Hardly any room: a letter in each at least.
    assert_eq!(says(&rows("a\nbcd", 1.0), "a\nbcd"), ["a", "b", "c", "d"]);
}

/// Whatever is changed, the rows are those of the text as if it were new, and only its line is measured.
#[test]
fn after_a_change_the_rows_are_the_same_as_all_anew() {
    let mut page = Page::new("Title here\nsome words in a line\n☐one\n\n☐two and more words\nlast");
    let mut kept = rows(page.text(), 90.0);
    let mut seed = 7usize;
    for n in 0..600 {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let at = (seed >> 16) % (page.text().len() + 1);
        page.point(at, n % 5 == 0);
        match (seed >> 8) % 9 {
            0 => _ = page.typed(13),
            1 => _ = page.typed(8),
            2 => _ = page.delete(true),
            3 => _ = page.check(),
            4 => _ = page.undo(),
            5 => _ = page.paste("[ ] x\ny z"),
            6 => _ = page.turn(at),
            7 => _ = page.redo(),
            _ => typed(&mut page, "ab "),
        }
        kept.again(page.text(), 90.0, 70.0, &mut wide);
        assert!(kept.all == rows(page.text(), 90.0).all, "step {n} (rows)");
        assert!(clean(page.text()) == page.text() && page.place(page.caret) == page.caret && page.place(page.anchor) == page.anchor, "step {n} {:?} {} {}", page.text(), page.caret, page.anchor);
    }
    let mut page = Page::new(&"a line of some words\n".repeat(200));
    let mut kept = rows(page.text(), 90.0);
    page.point(900, false);
    page.typed(0x61);
    let mut asked = 0;
    kept.again(page.text(), 90.0, 70.0, &mut |title, text| { asked += 1; wide(title, text) });
    assert!(asked < 40, "{asked}");
}

#[test]
fn up_and_down_it_keeps_how_far_along_it_was() {
    let mut page = Page::new("T\na long line\nab\nanother one");
    let all = rows(page.text(), 500.0).all;
    page.point(2 + 9, false);
    assert!(page.rise(1, false, &all, &mut wide) && page.caret() == 16);
    assert!(page.rise(1, true, &all, &mut wide) && page.caret() == 17 + 9 && page.selection() == (16..26));
    assert!(page.rise(1, false, &all, &mut wide) && page.caret() == page.text().len());
    page.rise(-9, false, &all, &mut wide);
    assert_eq!(page.caret(), 0);
    // The nearest place to a click.
    assert_eq!([0.0, 14.0, 16.0, 999.0].map(|x| page.along(&all[1], x, &mut wide)), [2, 3, 4, 13]);
}

#[test]
fn home_and_end_are_those_of_the_row() {
    let text = "T\none two three";
    let (mut page, all) = (Page::new(text), rows(text, 80.0).all);
    page.point(4, false);
    page.go(Way::End, false, false, &all);
    assert_eq!(page.caret(), 9);
    page.go(Way::End, false, false, &all);
    assert_eq!(page.caret(), 9);
    page.go(Way::Home, false, false, &all);
    assert_eq!(page.caret(), 2);
    page.go(Way::End, true, true, &all);
    assert_eq!(page.picked(), "one two three");
    assert!(page.word(6) && page.picked() == "two");
    // (A line that starts with spaces.)
    let mut page = Page::new("T\n  hola que");
    assert!(page.word(5) && page.picked() == "hola");
}
