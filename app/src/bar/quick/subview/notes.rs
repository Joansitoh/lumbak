//! The notes: the notebooks, the list with its search, and the note that is open, side by side; where there is no room for the three (a
//! bar at a side, a narrow screen) the notebooks go over the list, and the note takes the place of both. What there is and what a click does is
//! `crate::desk`', and what a text does as it is written `lumbak_core::page`'s: here it is only painted, and asked where the pointer is.
//!
//! Each row of the note is a piece of its own, and so is each note of the list: what is typed paints its row again, and those after it
//! go to their places on a spring. Of a long note, or a long list, there are only the pieces near what shows.
mod board;
mod lay;
mod hand;

use board::{Bit, Line, Thing, What};
pub(in crate::bar::quick::subview) use board::{Board, Rolls, Written};
pub(in crate::bar::quick::subview) use hand::held;
use super::*;
use crate::bar::main_pill::home::Spots;
use crate::bar::start::{letter, written};
use crate::feeds::desk::{self, Desk, Does, On, Word};
use crate::pad;
use lumbak_compose::{Level, Ring, Tint};
use lumbak_core::field::{Field, Way};
use lumbak_core::notes::{BOOKS, FIRST, When};
use lumbak_core::page::{self, Row, Rows};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetDoubleClickTime, GetKeyState};
use windows::Win32::UI::WindowsAndMessaging::{IDC_ARROW, IDC_IBEAM, LoadCursorW, SetCursor};
use windows::core::w;

/// How wide the panel is with the three, and how high they are, if there is room.
pub(in crate::bar::quick) const WIDE_OPEN: f32 = 900.0;
const HIGH: f32 = 456.0;
/// The first two columns, and between two.
const BOOKSHELF: f32 = 176.0;
const LISTS: f32 = 266.0;
const BETWEEN: f32 = 16.0;
/// A notebook's row, and one among others over the list; the search's box; a note's row in the list; and what is said that one was deleted.
const BOOK: f32 = 36.0;
const TAB: f32 = 32.0;
const FIND: f32 = 36.0;
const NOTE: f32 = 58.0;
const GONE: f32 = 40.0;
/// Between two rows that light up.
const SLIT: f32 = 2.0;
/// The open note: from its paper's side to what it says, a row of it and one of its title, where a thing to do starts after its box, and its foot.
const IN: f32 = 18.0;
const LINE: f32 = 23.0;
const TITLE: f32 = 34.0;
const AFTER_BOX: f32 = 28.0;
const FOOT: f32 = 48.0;
const CHIP: f32 = 32.0;
/// What the times to be reminded at take over it.
const TIMES: f32 = 38.0;
/// The ring of what is done.
const RING: f32 = 14.0;
/// What the notebooks' signs are in, one after another.
const COLOURS: [Color; 6] = [
    Color { A: 255, R: 255, G: 196, B: 84 },
    Color { A: 255, R: 96, G: 175, B: 255 },
    Color { A: 255, R: 122, G: 214, B: 140 },
    Color { A: 255, R: 255, G: 138, B: 118 },
    Color { A: 255, R: 196, G: 152, B: 255 },
    Color { A: 255, R: 90, G: 214, B: 214 },
];
const SHELF: &str = "\u{E82D}";
const CROSSED: &str = "\u{E711}";
/// A box with nothing in it, and one that is ticked.
const BOXED: &str = "\u{E739}";
const TICKED: &str = "\u{E73A}";

/// The pointer is on what is written.
static BEAM: AtomicBool = AtomicBool::new(false);

/// Whether the pointer says so, for Windows asks at each step what it is like.
pub fn beam() -> bool {
    BEAM.load(Relaxed)
}

thread_local! {
    /// How many there are.
    static BOARDS: Cell<usize> = const { Cell::new(0) };
}

/// When that was, shortly: now, the time if it is today, yesterday, or the day.
pub(in crate::bar::quick) fn moment(at: i64) -> String {
    let (now, then) = (desk::now(), crate::lang::local(at));
    let day = |at: i64| { let t = crate::lang::local(at); (t.wYear, t.wMonth, t.wDay) };
    if (0..60).contains(&(now - at)) {
        crate::say("Now", "Ahora").into()
    } else if day(at) == day(now) {
        crate::lang::time(Some(&then), false)
    } else if day(at) == day(now - 24 * 3600) {
        crate::say("Yesterday", "Ayer").into()
    } else if day(at) == day(now + 24 * 3600) {
        crate::say("Tomorrow", "Mañana").into()
    } else {
        crate::lang::date(&then, w!("d MMM"))
    }
}

fn offered(when: When) -> &'static str {
    match when {
        When::Hour => crate::say("In 1 hour", "En 1 hora"),
        When::Evening => crate::say("This evening", "Esta noche"),
        When::Tomorrow => crate::say("Tomorrow", "Mañana"),
    }
}

impl Bar {
    /// Whether there is room for the three columns.
    fn three(&self) -> bool {
        !self.stands() && self.screen.size().0 >= self.px(WIDE_OPEN) + 2.0 * self.px(EDGE)
    }

    /// How wide the panel is now, px at 100 %.
    pub(in crate::bar::quick) fn quick_wide(&self) -> f32 {
        match self.quick.view {
            Some(Tile::Notes) if self.three() => WIDE_OPEN,
            Some(Tile::Agenda) if self.halves() => agenda::OPEN,
            Some(Tile::Vault) => self.quick.vault.cols.wide(),
            _ => WIDE,
        }
    }

    /// Whether the notes have what is typed, or the calendar.
    pub fn noting(&self) -> bool {
        self.viewing() && matches!(self.quick.view, Some(Tile::Notes | Tile::Agenda)) || self.daily()
    }

    /// The notes say how they are, if that is what is open.
    pub(super) fn tell_notes(&mut self, painter: &Painter, body: &mut Body) -> Result<()> {
        let Content::Notes(board) = &mut body.content else { return Ok(()) };
        desk::with(|desk| {
            let mut spots = Spots::new();
            let mut old = std::mem::take(&mut board.things);
            self.lay_books(board, desk, &mut old, &mut spots)?;
            self.lay_list(painter, board, desk, &mut old, &mut spots)?;
            self.lay_paper(board, desk, &mut old, &mut spots)?;
            self.lay_text(board, desk, &mut spots)?;
            for thing in old {
                thing.piece.surface.leave()?;
                self.bin(thing);
            }
            // One in the place of the other, each from its side.
            if !board.places.wide {
                if !board.told {
                    board.holds[usize::from(!desk.reading)].surface.visual().SetOpacity(0.0)?;
                } else if board.reads != desk.reading {
                    let aside = board.px(SLIDES) * if desk.reading { 1.0 } else { -1.0 };
                    let [comes, goes] = [usize::from(desk.reading), usize::from(!desk.reading)].map(|n| &board.holds[n].surface);
                    goes.exit(-aside, 0.0)?;
                    comes.enter_after(50, aside, 0.0)?;
                }
                board.reads = desk.reading;
            }
            (board.told, body.spots, body.long) = (true, spots, board.places.inner.h);
            Ok(())
        })
    }
}

pub(super) const SHIFT: i32 = 0x10;
pub(super) const CONTROL: i32 = 0x11;

impl Bar {
    /// What they are laid on, in the room there is.
    pub(super) fn notes_board(&self, painter: &Painter) -> Result<Box<Board>> {
        let long = self.px(HIGH).min(self.view_room()).max(self.px(200.0));
        let soft = self.soft();
        Board::new(painter, (self.px(self.quick_wide()), long), self.screen.scale, (soft, self.lit(false), self.raised())).map(Box::new)
    }

    /// They are told again, if they show.
    pub fn notes_again(&mut self, painter: &Painter) -> Result<()> {
        if self.daily() {
            self.day_anew();
            return Ok(());
        }
        if !self.noting() {
            return Ok(());
        }
        let Some(mut body) = self.quick.body.take() else { return Ok(()) };
        let told = self.themed(|bar| bar.tell_notes(painter, &mut body).and_then(|_| bar.tell_agenda(painter, &mut body)));
        self.quick.body = Some(body);
        told?;
        self.subview_again()
    }

    fn notes_board_of(&mut self) -> Option<&mut Board> {
        match &mut self.quick.body.as_mut()?.content {
            Content::Notes(board) => Some(board),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
