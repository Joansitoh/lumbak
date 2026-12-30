use super::super::tests::{chosen, open, tell};
use super::*;
use crate::bar::seen::{Seen, looked_at};
use lumbak_core::settings::{Look, Settings};

/// Some made-up notes, in several notebooks; the last one written is the one that opens.
fn made_up() {
    desk::begin(None);
    desk::with(|desk| {
        let notes = &mut desk.notes;
        let (work, _, recipes) = (notes.new_book("Client work").unwrap(), notes.new_book("Ideas").unwrap(), notes.new_book("Recipes").unwrap());
        let now = desk::now();
        let all = [
            (FIRST, 400_000, "Books to read\nThe one about the sea, and the other"),
            (FIRST, 90_000, "Trip to the coast\n☑Book the train\n☐Find a room\n☐Pack\nIt leaves at 9:40 from the second platform."),
            (work, 7000, "Meeting\nThey want it by the end of the month"),
            (recipes, 6000, "Lentils"),
            (FIRST, 3700, "A title so long that it can't be all in the list, nor in one line of the note itself"),
            (FIRST, 20, "Shopping for the weekend\n☑Milk\n☑Bread, the one with seeds that is always sold out by noon and nobody knows why\n☐Tomatoes\n☐Coffee\n\nAnd ask about the cheese: the soft one, not the one from last time, which was too salty for the children."),
        ];
        for (book, ago, text) in all {
            let id = notes.add(book, now - ago).unwrap();
            notes.write(id, text, now - ago);
        }
    });
    // (The one that was open said nothing; they open again as they would.)
    desk::with(|desk| { let last = desk.notes.all.last().unwrap().id; desk.does(Does::Open(last)); desk.reading = false; });
}

fn typed(t: &mut Seen, text: &str) -> Result<()> {
    text.encode_utf16().try_for_each(|unit| t.bar.notes_typed(&t.painter, unit))
}

fn says() -> String {
    desk::with(|desk| desk.page.text().to_string())
}

/// Where the middle of that is on the screen's window.
fn at(t: &Seen, does: Does) -> (f32, f32) {
    let panel = t.bar.panel_at(Panel::Quick);
    let (at, _) = t.bar.quick.spots.iter().rev().find(|(_, spot)| *spot == Spot::Desk(does)).unwrap_or_else(|| panic!("no {does:?}"));
    (panel.x + at.x + at.w / 2.0, panel.y + at.y + at.h / 2.0)
}

fn click(t: &mut Seen, does: Does) -> Result<()> {
    let at = at(t, does);
    assert_eq!(t.bar.note_under(at), Some(does));
    t.bar.notes_press(&t.painter, at.0, at.1)?;
    t.bar.notes_drop();
    t.bar.notes_does(&t.painter, does, at)
}

fn opened(look: Look, position: Edge, scale: f32, size: (i32, i32)) -> Result<Seen> {
    crate::lang::choose(lumbak_core::settings::Language::En);
    let mut t = open(chosen(look, position), scale, size)?;
    t.painter.recolour(crate::accent::follow(lumbak_core::accent::Accent::Own, true))?;
    made_up();
    t.bar.quick_view(Tile::Notes);
    tell(&mut t, 0)?;
    t.bar.quick_is_sound("the notes");
    assert!(t.bar.noting());
    Ok(t)
}

#[test]
fn three_columns_where_there_is_room_and_one_where_there_is_not() -> Result<()> {
    for look in [Look::Islands, Look::Base] {
        for (position, scale) in [(Edge::Bottom, 1.0), (Edge::Top, 1.25), (Edge::Left, 1.5), (Edge::Right, 1.0)] {
            let mut t = opened(look, position, scale, (1600, 900))?;
            let wide = matches!(position, Edge::Bottom | Edge::Top);
            assert_eq!(t.bar.quick.size.0, t.bar.px(if wide { WIDE_OPEN } else { WIDE }));
            let name = format!("notes-{look:?}-{position:?}-{}", scale * 100.0);
            looked_at(&t, &name)?;
            if !wide {
                let open = desk::with(|desk| desk.open);
                click(&mut t, Does::Open(open))?;
                t.bar.quick_is_sound("one alone");
                looked_at(&t, &format!("{name}-note"))?;
                assert!(t.bar.notes_back(&t.painter)? && !t.bar.notes_back(&t.painter)?);
            }

            // Back, the panel is as it was.
            t.bar.quick_back();
            tell(&mut t, 0)?;
            assert_eq!(t.bar.quick.size.0, t.bar.px(WIDE));
            t.bar.quick_is_sound("back");
        }
    }
    Ok(())
}

/// With the clock in the pill they grow from; and in a low screen, where that is all the room there is.
#[test]
fn with_the_clock_in_their_pill_and_little_room() -> Result<()> {
    made_up();
    let mut t = open(Settings { clock_in_status: true, calendar_on_clock: true, ..chosen(Look::Islands, Edge::Bottom) }, 1.0, (1920, 480))?;
    t.bar.quick_view(Tile::Notes);
    tell(&mut t, 0)?;
    t.bar.quick_is_sound("with the clock");
    looked_at(&t, "notes-joined")
}

#[test]
fn a_note_is_written_and_all_that_can_be_done_with_it() -> Result<()> {
    let mut t = opened(Look::Islands, Edge::Bottom, 1.0, (1600, 900))?;
    let was = desk::with(|desk| desk.open);
    click(&mut t, Does::Add)?;
    looked_at(&t, "notes-new")?;
    typed(&mut t, "Hello\rsome words")?;
    click(&mut t, Does::Check)?;
    typed(&mut t, "\rmore")?;
    assert_eq!(says(), "Hello\n☐some words\n☐more");
    // The box of the first is ticked by its place.
    let own = desk::with(|desk| desk.open);
    let (x, y) = { let board = t.bar.notes_board_of().unwrap(); (board.text.at.x + 6.0, board.text.at.y + board.tops[1] + 10.0) };
    let zero = t.bar.notes_at((0.0, 0.0));
    let point = (x - zero.0, y - zero.1);
    assert!(!t.bar.notes_press(&t.painter, point.0, point.1)?);
    t.bar.notes_does(&t.painter, Does::Text, point)?;
    assert_eq!(says(), "Hello\n☑some words\n☐more");
    looked_at(&t, "notes-written")?;
    // Selected with the mouse, from there to the end of the row.
    assert!(t.bar.notes_press(&t.painter, point.0 + 60.0, point.1)?);
    assert!(t.bar.notes_drag(&t.painter, point.0 + 400.0, point.1 + 23.0)? && t.bar.notes_drop());
    assert!(desk::with(|desk| desk.page.picked().ends_with("words\n☐ more")));
    looked_at(&t, "notes-selected")?;
    t.bar.notes_pressed(&t.painter, 0x24, true, false)?;
    t.bar.notes_pressed(&t.painter, 0x28, false, true)?;
    assert_eq!(desk::with(|desk| desk.page.picked()), "Hello\n☑ ");
    // Its reminder, and none.
    click(&mut t, Does::Remind)?;
    looked_at(&t, "notes-remind")?;
    click(&mut t, Does::At(When::Hour))?;
    assert!(desk::with(|desk| desk.reminds()).is_some());
    looked_at(&t, "notes-reminds")?;
    click(&mut t, Does::Remind)?;
    click(&mut t, Does::Never)?;
    assert!(desk::with(|desk| desk.reminds()).is_none());
    // Deleted, and back.
    click(&mut t, Does::Delete)?;
    t.bar.quick_is_sound("one deleted");
    assert_eq!(desk::with(|desk| desk.open), was);
    looked_at(&t, "notes-deleted")?;
    click(&mut t, Does::Undelete)?;
    assert_eq!(desk::with(|desk| desk.open), own);
    // The search looks in all of them.
    click(&mut t, Does::Search)?;
    typed(&mut t, "month")?;
    assert!(t.bar.quick.spots.iter().filter(|(_, s)| matches!(s, Spot::Desk(Does::Open(_)))).count() == 1);
    looked_at(&t, "notes-search")?;
    typed(&mut t, "\r")?;
    assert!(says().starts_with("Meeting") && desk::with(|desk| desk.on) == On::Page);
    // A new notebook.
    assert!(t.bar.notes_back(&t.painter)?);
    click(&mut t, Does::NewBook)?;
    typed(&mut t, "Garden")?;
    looked_at(&t, "notes-naming")?;
    typed(&mut t, "\r")?;
    let book = desk::with(|desk| desk.book);
    looked_at(&t, "notes-notebook")?;
    click(&mut t, Does::DropBook(book))?;
    assert!(desk::with(|desk| desk.book) == FIRST);
    t.bar.quick_is_sound("at the end");
    Ok(())
}

/// A long note rolls with its caret, and has pieces only for what is near what shows; and so does a long list.
#[test]
fn a_long_one_rolls_and_costs_what_shows() -> Result<()> {
    let mut t = opened(Look::Base, Edge::Bottom, 1.0, (1600, 700))?;
    click(&mut t, Does::Add)?;
    let text = format!("Long\n{}", (0..400).map(|n| format!("line {n} of some words\n")).collect::<String>());
    t.bar.notes_said(&t.painter, &pad::Said::Pasted(text))?;
    looked_at(&t, "notes-long")?;
    let board = t.bar.notes_board_of().unwrap();
    assert!(board.rows.all.len() > 400 && board.lines.len() < 80, "{}", board.lines.len());
    let end = board.text.roll.to();
    assert!(end > 8000.0);
    t.bar.notes_pressed(&t.painter, 0x24, true, false)?;
    assert_eq!(t.bar.notes_board_of().unwrap().text.roll.to(), 0.0);
    let over = at(&t, Does::Text);
    assert!(t.bar.notes_rolls(&t.painter, over, -3.0)? && t.bar.notes_board_of().unwrap().text.roll.to() > 100.0);
    desk::with(|desk| (0..300).for_each(|n| { let id = desk.notes.add(FIRST, 1000 + n).unwrap(); desk.notes.write(id, &format!("Note {n}\nline"), 1000 + n); }));
    t.bar.notes_again(&t.painter)?;
    assert!(t.bar.notes_board_of().unwrap().things.len() < 60);
    let over = at(&t, Does::Open(desk::with(|desk| desk.open)));
    for _ in 0..9 {
        t.bar.notes_rolls(&t.painter, over, -3.0)?;
    }
    t.bar.quick_is_sound("a long list");
    looked_at(&t, "notes-long-list")?;
    Ok(())
}

/// With nothing left to do in it, how much was done goes from its row in the list, and its title to the middle: the row is the same.
#[test]
fn a_row_with_nothing_to_do_any_more_changes_in_place() -> Result<()> {
    let mut t = opened(Look::Islands, Edge::Bottom, 1.0, (1600, 900))?;
    click(&mut t, Does::Add)?;
    typed(&mut t, "Hello\r")?;
    click(&mut t, Does::Check)?;
    let row = |t: &mut Seen| {
        let own = desk::with(|desk| desk.open);
        let thing = t.bar.notes_board_of().unwrap().things.iter().find(|t| t.what == What::Note(own)).unwrap();
        let seen = |n: usize| thing.bits[n].as_ref().is_some_and(|bit| bit.seen);
        (thing.new, thing.bits[0].as_ref().unwrap().at.y, seen(1), seen(2))
    };
    let with = row(&mut t);
    assert!(!with.0 && with.3 && !with.2, "{with:?}");
    looked_at(&t, "notes-row-with")?;
    click(&mut t, Does::Check)?;
    assert_eq!(says(), "Hello\n");
    let none = row(&mut t);
    assert!(!none.0 && none.1 > with.1 && !none.2 && !none.3, "{none:?}");
    looked_at(&t, "notes-row-none")?;
    click(&mut t, Does::Check)?;
    assert_eq!(row(&mut t), with);
    Ok(())
}

/// A key in a row paints that row, and no other.
#[test]
fn a_letter_changes_only_its_row() -> Result<()> {
    let mut t = opened(Look::Islands, Edge::Bottom, 1.0, (1600, 900))?;
    let before: Vec<String> = t.bar.notes_board_of().unwrap().lines.iter().map(|l| l.says.clone()).collect();
    t.bar.notes_pressed(&t.painter, 0x24, true, false)?;
    t.bar.notes_pressed(&t.painter, 0x28, false, false)?;
    typed(&mut t, "x")?;
    let after: Vec<String> = t.bar.notes_board_of().unwrap().lines.iter().map(|l| l.says.clone()).collect();
    assert_eq!(before.iter().zip(&after).filter(|(a, b)| a != b).count(), 1);
    // Closed, they are out of memory.
    t.bar.open(None)?;
    assert!(!t.bar.noting());
    Ok(())
}

/// The words of the foot have their room, in each language.
#[test]
fn no_word_is_cut() -> Result<()> {
    use lumbak_core::settings::Language;
    for (n, language) in [Language::Es, Language::PtBr].into_iter().enumerate() {
        let mut t = opened(Look::Islands, Edge::Bottom, 1.0, (1600, 900))?;
        crate::lang::choose(language);
        typed(&mut t, "x")?;
        t.bar.quick_is_sound("in another language");
        let board = t.bar.notes_board_of().unwrap();
        assert!(board.things.iter().any(|t| t.what == What::Check && t.says.len() > 4), "{language:?}: its words don't fit");
        looked_at(&t, &format!("notes-language-{n}"))?;
    }
    crate::lang::choose(Language::En);
    Ok(())
}
