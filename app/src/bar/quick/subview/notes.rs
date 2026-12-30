//! The notes: the notebooks, the list with its search, and the note that is open, side by side; where there is no room for the three (a
//! bar at a side, a narrow screen) the notebooks go over the list, and the note takes the place of both. What there is and what a click does is
//! `crate::desk`', and what a text does as it is written `lumbak_core::page`'s: here it is only painted, and asked where the pointer is.
//!
//! Each row of the note is a piece of its own, and so is each note of the list: what is typed paints its row again, and those after it
//! go to their places on a spring. Of a long note, or a long list, there are only the pieces near what shows.
use super::*;
use crate::bar::home::Spots;
use crate::bar::start::{letter, written};
use crate::desk::{self, Desk, Does, On, Word};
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

/// Something painted once for what it says.
#[derive(Clone, Copy, PartialEq, Debug)]
enum What {
    Book(u32),
    New,
    Add,
    Glass,
    Note(u32),
    None,
    Gone,
    Undo,
    Check,
    Remind,
    When(usize),
    Never,
    Copy,
    Delete,
    Word,
}

struct Thing {
    what: What,
    says: String,
    size: (f32, f32),
    piece: Piece,
    /// Of a note in the list: its title and when it was, its line, and how much of it is done, with its ring.
    bits: [Option<Bit>; 3],
    ring: Option<(Level, Ring)>,
    new: bool,
}

/// Something said on a row that goes to its place, comes and goes by itself.
struct Bit {
    says: String,
    at: Shape,
    surface: Surface,
    seen: bool,
}

impl Bit {
    /// It says that, there, on `on`; or nothing any more, and fades. `now`: nobody has seen it yet.
    fn tell(bit: &mut Option<Bit>, painter: &Painter, on: &Surface, says: Option<(String, Shape)>, now: bool, draw: impl FnOnce(&Context) -> Result<()>) -> Result<()> {
        let Some((says, at)) = says else {
            let Some(bit) = bit else { return Ok(()) };
            return if std::mem::take(&mut bit.seen) { bit.surface.fade(0.0) } else { Ok(()) };
        };
        let (w, h) = (at.w.max(1.0) as u32, at.h.max(1.0) as u32);
        let bit = match bit {
            Some(bit) => bit,
            none => {
                let surface = Surface::new(painter, w, h)?;
                surface.visual().SetOpacity(0.0)?;
                on.visual().Children()?.InsertAtTop(surface.visual())?;
                surface.paint(draw)?;
                return none.insert(Bit { says, at, surface, seen: false }).goes(at, now);
            }
        };
        if bit.says != says || (bit.at.w, bit.at.h) != (at.w, at.h) {
            bit.surface.resize(w, h)?;
            bit.surface.paint(draw)?;
            bit.says = says;
        }
        bit.goes(at, now)
    }

    fn goes(&mut self, at: Shape, now: bool) -> Result<()> {
        let was = std::mem::replace(&mut self.at, at);
        if now || !self.seen {
            self.surface.put(at.x, at.y)?;
        } else if (was.x, was.y) != (at.x, at.y) {
            self.surface.slide(at.x, at.y)?;
        }
        if std::mem::replace(&mut self.seen, true) {
            Ok(())
        } else if now {
            self.surface.visual().SetOpacity(1.0)
        } else {
            self.surface.fade(1.0)
        }
    }
}

/// A row of the note that is seen, or nearly.
struct Line {
    n: usize,
    says: String,
    /// From where to where it is selected, px.
    lit: Option<(f32, f32)>,
    high: f32,
    piece: Piece,
}

/// A box to write in: its ground, what is written, and its caret.
pub(super) struct Written {
    ground: Plate,
    line: Surface,
    caret: Plate,
    says: Option<(String, usize, usize, bool)>,
}

impl Written {
    /// It is seen once it is told where it goes (`Bar::lay_field`), so high.
    pub(super) fn new(painter: &Painter, on: &Stand, high: f32, scale: f32, raised: Color) -> Result<Written> {
        let (px, all) = (|v: f32| (v * scale).round(), on.visual().Children()?);
        let ground = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, raised)?.hidden()?;
        let line = Surface::new(painter, 1, high as u32)?;
        let caret = Plate::new(painter, Shape { x: 0.0, y: ((high - px(18.0)) / 2.0).round(), w: px(2.0).max(1.0), h: px(18.0), r: px(1.0) }, WHITE)?;
        caret.visual().SetOpacity(0.0)?;
        all.InsertAtTop(ground.visual())?;
        all.InsertAtTop(line.visual())?;
        line.visual().Children()?.InsertAtTop(caret.visual())?;
        Ok(Written { ground, line, caret, says: None })
    }

    /// Where its box is.
    pub(super) fn at(&self) -> Shape {
        self.ground.to()
    }
}

/// Something with rows that rolls.
pub(super) struct Rolls {
    pub view: View,
    pub roll: Roll,
    pub stand: Stand,
    pub at: Shape,
    pub long: f32,
}

impl Rolls {
    pub fn new(painter: &Painter, on: &Stand, at: Shape) -> Result<Rolls> {
        let view = View::new(painter, at.w, at.h)?;
        view.place(at.x, at.y)?;
        let (roll, stand) = (view.roll()?, Stand::new(painter, at.w)?);
        stand.visual().SetOpacity(1.0)?;
        roll.hold(stand.visual())?;
        on.visual().Children()?.InsertAtTop(view.visual())?;
        Ok(Rolls { view, roll, stand, at, long: 0.0 })
    }

    /// Whether something there is seen, or would soon be.
    pub fn near(&self, y: f32, high: f32) -> bool {
        y + high > self.roll.to() - self.at.h && y < self.roll.to() + 2.0 * self.at.h
    }

    /// Of something there, what shows: in what this is in.
    pub fn shows(&self, at: Shape, room: f32) -> Option<Shape> {
        let (y, h) = seen((at.y, at.h), self.roll.to(), room, false)?;
        Some(Shape { x: self.at.x + at.x, y: self.at.y + y, h, ..at })
    }
}

/// Where all of it goes, px.
#[derive(Clone, Copy)]
struct Places {
    inner: Shape,
    wide: bool,
    shelf: f32,
    list: Shape,
    paper: Shape,
}

pub(super) struct Board {
    pub stand: Stand,
    scale: f32,
    places: Places,
    /// The notebooks and the list; and the note. Where one takes the place of the other, each goes to its side.
    holds: [Piece; 2],
    sides: [Stand; 2],
    /// Which of the two shows, there.
    reads: bool,
    things: Vec<Thing>,
    search: Written,
    name: Written,
    /// Under the notebook, and the note of the list, that are open.
    book_lit: Plate,
    note_lit: Plate,
    add_lit: Plate,
    _paper: Plate,
    list: Rolls,
    text: Rolls,
    rows: Rows,
    /// Where each of the rows starts.
    tops: Vec<f32>,
    /// How many of them are the title's.
    titled: usize,
    lines: Vec<Line>,
    caret: Plate,
    /// Which note its rows are of, and where its caret was.
    of: u32,
    was: usize,
    /// What the title and the rest are written with, and a title in the list.
    title: Text,
    body: Text,
    bold: Text,
    told: bool,
    /// The button is down on what is written; and when and where it went down.
    drags: bool,
    down: Option<(Instant, f32, f32)>,
    _shown: Shown,
}

thread_local! {
    /// How many there are.
    static BOARDS: Cell<usize> = const { Cell::new(0) };
}

/// With the last of them the notes have nobody who shows them.
struct Shown;

impl Shown {
    fn new() -> Shown {
        BOARDS.set(BOARDS.get() + 1);
        Shown
    }
}

impl Drop for Shown {
    fn drop(&mut self) {
        BOARDS.set(BOARDS.get() - 1);
        if BOARDS.get() == 0 {
            desk::leave();
        }
    }
}

impl Board {
    fn new(painter: &Painter, (wide, long): (f32, f32), scale: f32, (soft, lit, raised): (f32, Tint, Color)) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let (stand, sides) = (Stand::new(painter, wide)?, [Stand::new(painter, wide)?, Stand::new(painter, wide)?]);
        let holds = [stand.piece(1, 1)?, stand.piece(1, 1)?];
        for (hold, side) in holds.iter().zip(&sides) {
            hold.put(0.0, 0.0)?;
            side.visual().SetOpacity(1.0)?;
            hold.surface.visual().Children()?.InsertAtTop(side.visual())?;
        }
        let inner = Shape { x: px(EDGE), y: 0.0, w: wide - 2.0 * px(EDGE), h: long, r: px(16.0) * soft };
        let three = wide >= px(WIDE_OPEN);
        let from = inner.x + px(BOOKSHELF + BETWEEN);
        let list = if three { Shape { x: from, w: px(LISTS), ..inner } } else { inner };
        let paper = if three { Shape { x: from + px(LISTS + BETWEEN), w: inner.x + inner.w - from - px(LISTS + BETWEEN), ..inner } } else { inner };
        let places = Places { inner, wide: three, shelf: 0.0, list, paper };
        let nowhere = Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 };
        let plate = |side: &Stand, at: Shape, tint: Color, seen: f32| -> Result<Plate> {
            let plate = Plate::new(painter, at, tint)?;
            plate.visual().SetOpacity(seen)?;
            side.visual().Children()?.InsertAtTop(plate.visual())?;
            Ok(plate)
        };
        let ground = plate(&sides[1], paper, Color { A: 12, ..WHITE }, 1.0)?;
        let book_lit = plate(&sides[0], nowhere, raised, 0.0)?;
        let write = |high: f32| Written::new(painter, &sides[0], high, scale, raised);
        let (search, name) = (write(px(FIND))?, write(px(TAB))?);
        let add_lit = Plate::new(painter, nowhere, lit)?;
        sides[0].visual().Children()?.InsertAtTop(add_lit.visual())?;
        // (The list starts under the search, which is where `shelf` says: `lay` puts it there.)
        let list = Rolls::new(painter, &sides[0], Shape { h: long - px(FIND + 10.0), ..list })?;
        let text = Rolls::new(painter, &sides[1], Shape { x: paper.x + px(IN), y: px(14.0), w: paper.w - 2.0 * px(IN), h: long - px(14.0) - px(FOOT), r: 0.0 })?;
        let note_lit = plate(&list.stand, nowhere, raised, 0.0)?;
        let caret = plate(&text.stand, Shape { w: px(2.0).max(1.0), h: px(17.0), r: px(1.0), ..nowhere }, WHITE, 0.0)?;
        let [title, body, bold] = [(21.0, 600), (14.0, 400), (14.0, 600)].map(|(size, weight)| Text::new(painter, px(size), weight, WHITE));
        Ok(Board {
            stand, scale, places, holds, sides, reads: false, things: Vec::new(), search, name, book_lit, note_lit, add_lit, _paper: ground, list, text,
            rows: Rows::default(), tops: Vec::new(), titled: 0, lines: Vec::new(), caret, of: 0, was: 0, title: title?, body: body?, bold: bold?, told: false, drags: false, down: None, _shown: Shown::new(),
        })
    }

    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// How wide what is written is, in the title or not.
    fn measures(&self) -> impl FnMut(bool, &str) -> f32 + use<> {
        let (title, body) = (self.title.tinted(WHITE), self.body.tinted(WHITE));
        move |first, text| if text.is_empty() { 0.0 } else { if first { &title } else { &body }.measure(text).map_or(0.0, |size| size.0) }
    }

    /// Where a row's words start.
    fn indent(&self, row: &Row) -> f32 {
        if row.check.is_some() { self.px(AFTER_BOX) } else { 0.0 }
    }


    /// The place of the text under a point of the panel's content, and whether that is on the box of a thing to do.
    fn under(&self, page: &page::Page, x: f32, y: f32) -> (usize, bool) {
        let (x, y) = (x - self.text.at.x, y - self.text.at.y + self.text.roll.to());
        let n = self.tops.partition_point(|top| *top <= y).saturating_sub(1);
        let Some(row) = self.rows.all.get(n) else { return (0, false) };
        let (from, over) = (self.indent(row), self.tops.last().is_some_and(|top| y > top + self.px(LINE)));
        let boxed = row.first && row.check.is_some() && x < from - self.px(4.0) && !over;
        // (Under all of it is its end.)
        (if over { page.text().len() } else { page.along(row, x - from, &mut self.measures()) }, boxed)
    }

    /// What says that, painted now if it is new or says something else; the one there was fades if it was another thing.
    fn thing(&mut self, side: usize, what: What, size: (f32, f32), says: String, old: &mut Vec<Thing>, draw: impl FnOnce(&Context) -> Result<()>) -> Result<usize> {
        let mut thing = match old.iter().position(|t| t.what == what) {
            Some(n) => Thing { new: false, ..old.swap_remove(n) },
            None => {
                let stand = if matches!(what, What::Note(_) | What::None) { &self.list.stand } else { &self.sides[side] };
                Thing { what, says: String::new(), size: (0.0, 0.0), piece: stand.piece(size.0.max(1.0) as u32, size.1 as u32)?, bits: [None, None, None], ring: None, new: true }
            }
        };
        if thing.new || thing.says != says || thing.size != size {
            thing.piece.surface.resize(size.0.max(1.0) as u32, size.1 as u32)?;
            thing.piece.surface.paint(draw)?;
            (thing.says, thing.size) = (says, size);
        }
        self.things.push(thing);
        Ok(self.things.len() - 1)
    }

    /// It goes there; and comes in, if what it is in shows already.
    fn goes(&self, n: usize, x: f32, y: f32, from: (f32, f32)) -> Result<()> {
        let thing = &self.things[n];
        if !thing.new {
            return thing.piece.go(x, -y, Swing::alone());
        }
        thing.piece.put(x, -y)?;
        if self.told { thing.piece.surface.enter(from.0, from.1) } else { Ok(()) }
    }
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

/// A sign and a word in a round box, or only the sign.
struct Chip {
    what: What,
    does: Does,
    sign: &'static str,
    word: String,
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

    /// The notebooks: down the side, or one after another over the list.
    fn lay_books(&self, board: &mut Board, desk: &Desk, old: &mut Vec<Thing>, spots: &mut Spots) -> Result<()> {
        let (px, soft) = (|v: f32| self.px(v), self.soft());
        let (inner, wide, shows) = (board.places.inner, board.places.wide, board.places.wide || !desk.reading);
        let own = std::iter::once((FIRST, crate::say("Notes", "Notas"))).chain(desk.notes.books.iter().map(|b| (b.id, &*b.name)));
        // (Many in a low panel are nearer each other.)
        let (all, more) = (desk.notes.books.len() + 1, desk.notes.books.len() + 1 < BOOKS);
        let step = px(BOOK + SLIT).min((inner.h / (all + usize::from(more)) as f32).floor());
        let (mut x, mut y, mut chosen) = (inner.x, 0.0, None);
        let mut place = |w: f32| {
            if wide {
                let at = Shape { x: inner.x, y, w: px(BOOKSHELF), h: step - px(SLIT), r: px(12.0) * soft };
                y += step;
                return at;
            }
            if x > inner.x && x + w > inner.x + inner.w {
                (x, y) = (inner.x, y + px(TAB + SLIT));
            }
            let at = Shape { x, y, w: w.min(inner.w), h: px(TAB), r: px(TAB / 2.0) * soft };
            x += at.w + px(SLIT);
            at
        };
        for (n, (id, name)) in own.enumerate() {
            let (count, open) = (desk.notes.count(id), desk.book == id && desk.search.text().is_empty());
            let empties = open && count == 0 && id != FIRST;
            let count = count.to_string();
            let sign = self.glyph.tinted(COLOURS[n % COLOURS.len()]);
            let ((gw, gh), (cw, ch)) = (sign.measure(SHELF)?, self.dim.measure(if empties { "00" } else { &count })?);
            let (nw, nh) = self.face.measure(name)?;
            let at = place(px(12.0) + gw + px(8.0) + nw.min(px(150.0)).ceil() + px(8.0) + cw + px(12.0));
            let i = board.thing(0, What::Book(id), (at.w, at.h), format!("{name}\n{count}\n{empties}\n{n}"), old, |dc| {
                let mid = |h: f32| ((at.h - h) / 2.0).round();
                sign.draw(dc, SHELF, px(12.0), mid(gh), f32::MAX)?;
                let from = px(12.0) + gw + px(if wide { 10.0 } else { 8.0 });
                self.face.draw(dc, name, from, mid(nh), at.w - from - px(8.0) - cw - px(12.0))?;
                if empties {
                    let (w, h) = self.quick.style.mark.measure(CROSSED)?;
                    return self.quick.style.mark.draw(dc, CROSSED, at.w - px(14.0) - w, mid(h), f32::MAX);
                }
                self.dim.draw(dc, &count, at.w - px(12.0) - cw, mid(ch), f32::MAX)
            })?;
            board.goes(i, at.x, at.y, (0.0, px(6.0)))?;
            if open {
                chosen = Some(at);
            }
            if shows {
                spots.push((at, Spot::Desk(Does::Book(id))));
                if empties {
                    let w = px(34.0).min(at.h);
                    spots.push((Shape { x: at.x + at.w - w, w, r: w / 2.0 * soft, ..at }, Spot::Desk(Does::DropBook(id))));
                }
            }
        }
        if let Some(at) = chosen {
            if board.told && board.book_lit.seen() > 0.0 { board.book_lit.go(at)? } else { board.book_lit.put(at)? }
        }
        board.book_lit.fade(if chosen.is_some() { 1.0 } else { 0.0 })?;
        // A new one: its name is written in the same place.
        let naming = desk.on == On::Name;
        let word = crate::say("New notebook", "Nuevo cuaderno");
        let mut write = Shape { x: 0.0, y: 0.0, w: 0.0, h: px(TAB), r: 0.0 };
        if naming {
            write = place(px(190.0));
            if shows {
                spots.push((write, Spot::Desk(Does::Name)));
            }
        } else if more {
            let ((gw, gh), (w, h)) = (self.glyph.measure("\u{E710}")?, self.dim.measure(word)?);
            let bare = !wide;
            let at = place(if bare { px(40.0) } else { px(12.0) + gw + px(10.0) + w });
            let i = board.thing(0, What::New, (at.w, at.h), format!("{word}{bare}"), old, |dc| {
                let mid = |h: f32| ((at.h - h) / 2.0).round();
                let sign = self.glyph.tinted(PALE);
                sign.draw(dc, "\u{E710}", if bare { ((at.w - gw) / 2.0).round() } else { px(12.0) }, mid(gh), f32::MAX)?;
                if bare { Ok(()) } else { self.dim.draw(dc, word, px(12.0) + gw + px(10.0), mid(h), at.w - px(22.0) - gw) }
            })?;
            board.goes(i, at.x, at.y, (0.0, px(6.0)))?;
            if shows {
                spots.push((at, Spot::Desk(Does::NewBook)));
            }
        }
        let shelf = if wide { 0.0 } else { y + px(TAB) + px(10.0) };
        board.places.shelf = shelf;
        self.lay_field(&mut board.name, &desk.name, (write, px(14.0), px(12.0)), (naming, naming), crate::say("Its name", "Su nombre"))
    }

    /// A box to write in, there, its words so far from its sides; `seen`, and with the keyboard.
    pub(super) fn lay_field(&self, w: &mut Written, field: &Field, (at, aside, end): (Shape, f32, f32), (seen, on): (bool, bool), hint: &str) -> Result<()> {
        let was = w.ground.seen() > 0.0;
        if seen {
            if was { w.ground.go(at)? } else { w.ground.put(at)? }
            let line = (at.w - aside - end).max(1.0) as u32;
            if w.line.size() != (line, at.h as u32) {
                w.line.resize(line, at.h as u32)?;
                w.says = None;
            }
            let (x, y) = (at.x + aside, at.y);
            if was { w.line.slide(x, y)? } else { w.line.place(x, y)? }
            let some = field.selection();
            let says = Some((format!("{}\n{hint}", field.text()), field.caret(), if some.start == field.caret() { some.end } else { some.start }, on));
            if w.says != says {
                written(&w.line, &w.caret, &self.face, field, hint, self.screen.scale)?;
                w.caret.show(if on { 1.0 } else { 0.0 }, 1)?;
                if on {
                    w.caret.blink()?;
                }
                w.says = says;
            }
        } else {
            w.says = None;
        }
        w.ground.fade(if !seen { 0.0 } else if on { 1.0 } else { 0.75 })?;
        w.line.fade(if seen { 1.0 } else { 0.0 })
    }

    /// The search, the button of a new one, and those of the notebook or that have what is searched.
    fn lay_list(&self, painter: &Painter, board: &mut Board, desk: &Desk, old: &mut Vec<Thing>, spots: &mut Spots) -> Result<()> {
        let (px, soft) = (|v: f32| self.px(v), self.soft());
        let (column, top, shows) = (board.places.list, board.places.shelf, board.places.wide || !desk.reading);
        let high = px(FIND);
        let find = Shape { x: column.x, y: top, w: column.w - high - px(8.0), h: high, r: high / 2.0 * soft };
        let add = Shape { x: column.x + column.w - high, w: high, ..find };
        self.lay_field(&mut board.search, &desk.search, (find, px(38.0), px(12.0)), (true, desk.on == On::Search && shows), crate::say("Search every note", "Buscar en las notas"))?;
        let glass = self.glyph.tinted(PALE);
        let i = board.thing(0, What::Glass, (px(34.0), high), String::new(), old, |dc| sign(dc, &glass, self.screen.scale, 0.0, ((high - px(32.0)) / 2.0).round(), "\u{E721}").map(drop))?;
        board.goes(i, find.x + px(4.0), find.y, (0.0, 0.0))?;
        let accent = self.accent(false);
        let ink = self.glyph.tinted(accent::ink(accent, accent::WORDS));
        if board.told { board.add_lit.go(add)? } else { board.add_lit.put(add)? }
        let i = board.thing(0, What::Add, (high, high), format!("{accent:?}"), old, |dc| {
            let (w, h) = ink.measure("\u{E710}")?;
            ink.draw(dc, "\u{E710}", ((high - w) / 2.0).round(), ((high - h) / 2.0).round(), f32::MAX)
        })?;
        board.goes(i, add.x, add.y, (0.0, 0.0))?;
        if shows {
            spots.extend([(find, Spot::Desk(Does::Search)), (add, Spot::Desk(Does::Add))]);
        }

        let (searched, step, inside, bold) = (desk.search.text(), px(NOTE + SLIT), column.w, board.bold.tinted(WHITE));
        let list = desk.notes.list(desk.book, searched);
        let gone = if desk.gone { px(GONE) } else { 0.0 };
        let from = top + high + px(10.0);
        if board.list.at.y != from {
            board.list.view.place(column.x, from)?;
            (board.list.at.x, board.list.at.y) = (column.x, from);
        }
        let room = (column.h - from - gone).max(0.0);
        board.list.long = step * list.len() as f32 - px(SLIT);
        // (Its view is as high as it can be: what doesn't show is cut.)
        board.list.view.cut(board.list.at.h - room, if board.told { 160 } else { 0 })?;
        let open = list.iter().position(|n| n.id == desk.open);
        let ((_, bh), (_, dh), right) = (bold.measure("0")?, self.dim.measure("0")?, inside - px(14.0));
        // The one that is open is seen, when it is another or has gone elsewhere.
        let mut to = rolled(board.list.roll.to(), 0.0, board.list.long, room);
        if let Some(y) = open.map(|n| n as f32 * step).filter(|y| board.note_lit.to().y != *y || !board.told) {
            to = rolled(to.min(y).max(y + px(NOTE) - room), 0.0, board.list.long, room);
        }
        if board.told { board.list.roll.go(to)? } else { board.list.roll.put(to)? }
        board.list.view.fades(&board.list.roll, board.list.long, room, px(super::SOFT))?;
        if let Some(n) = open {
            let at = Shape { x: 0.0, y: n as f32 * step, w: inside, h: px(NOTE), r: px(14.0) * soft };
            if board.told && board.note_lit.seen() > 0.0 { board.note_lit.go(at)? } else { board.note_lit.put(at)? }
        }
        board.note_lit.fade(if open.is_some() { 1.0 } else { 0.0 })?;
        for (n, note) in list.iter().enumerate() {
            let at = Shape { x: 0.0, y: n as f32 * step, w: inside, h: px(NOTE), r: px(14.0) * soft };
            if !board.list.near(at.y, at.h) {
                continue;
            }
            let (done, all) = page::done(&note.text);
            let title = if note.title().is_empty() { crate::say("New note", "Nota nueva") } else { note.title() };
            let when = moment(note.changed);
            // (Each thing it says is on its own, over nothing: with a line under it or none, the title goes up or to the middle.)
            let new = board.thing(0, What::Note(note.id), (1.0, 1.0), String::new(), old, |_| Ok(()))?;
            let Thing { piece, bits: [head, line, count], ring, new: now, .. } = &mut board.things[new];
            let (on, now, side) = (&piece.surface, *now, px(14.0));
            let under = if note.line().is_empty() && all == 0 { 0.0 } else { dh + px(4.0) };
            let y = ((at.h - bh - under) / 2.0).round();
            let below = y + bh.round() + px(4.0);
            Bit::tell(head, painter, on, Some((format!("{title}\n{when}"), Shape { x: 0.0, y, w: at.w, h: bh.ceil(), r: 0.0 })), now, |dc| {
                let (ww, wh) = self.dim.measure(&when)?;
                self.dim.draw(dc, &when, right - ww, ((bh - wh) / 2.0).round(), f32::MAX)?;
                bold.draw(dc, title, side, 0.0, right - ww - px(8.0) - side)
            })?;
            // How much of what there is to do is done.
            let (part, before) = (format!("{done}/{all}"), px(RING + 5.0));
            let long = if all > 0 { (before + self.dim.measure(&part)?.0).ceil() } else { 0.0 };
            let place = Shape { x: right - long, y: below, w: long, h: dh.ceil(), r: 0.0 };
            Bit::tell(count, painter, on, (all > 0).then_some((part.clone(), place)), now, |dc| self.dim.draw(dc, &part, before, 0.0, f32::MAX))?;
            if let Some(count) = count.as_ref().filter(|_| all > 0) {
                let (level, _) = match ring {
                    Some(ring) => ring,
                    none => {
                        let level = Level::new(painter)?;
                        let ring = Ring::new(painter, &level, px(RING), 2.5 * self.screen.scale, self.lit(true), Color { A: 40, ..WHITE }.into())?;
                        ring.place(0.0, ((dh - px(RING)) / 2.0).round())?;
                        count.surface.visual().Children()?.InsertAtTop(ring.visual())?;
                        none.insert((level, ring))
                    }
                };
                level.go(done as f32 / all as f32)?;
            }
            let room = right - side - if all > 0 { long + px(8.0) } else { 0.0 };
            let line_at = Shape { x: side, y: below, w: room, h: dh.ceil(), r: 0.0 };
            Bit::tell(line, painter, on, (!note.line().is_empty()).then(|| (note.line().to_string(), line_at)), now, |dc| self.dim.draw(dc, note.line(), 0.0, 0.0, room))?;
            board.goes(new, at.x, at.y, (0.0, px(8.0)))?;
            if shows && let Some(at) = board.list.shows(at, room) {
                spots.push((at, Spot::Desk(Does::Open(note.id))));
            }
        }
        if list.is_empty() {
            let word = crate::say("Nothing found", "No hay resultados");
            let i = board.thing(0, What::None, (inside, px(LISTED)), word.into(), old, |dc| self.dim.draw(dc, word, px(14.0), px(8.0), inside - px(28.0)))?;
            board.goes(i, 0.0, 0.0, (0.0, 0.0))?;
        }
        if desk.gone {
            let (word, undo) = (crate::say("Note deleted", "Nota eliminada"), crate::say("Undo", "Deshacer"));
            let ((ww, wh), (uw, _)) = (self.dim.measure(word)?, self.face.measure(undo)?);
            let y = column.h - px(CHIP);
            let i = board.thing(0, What::Gone, (ww.ceil(), px(CHIP)), word.into(), old, |dc| self.dim.draw(dc, word, 0.0, ((px(CHIP) - wh) / 2.0).round(), f32::MAX))?;
            board.goes(i, column.x + px(14.0), y, (0.0, px(10.0)))?;
            let at = Shape { x: column.x + column.w - uw - px(26.0), y, w: uw + px(26.0), h: px(CHIP), r: px(CHIP / 2.0) * soft };
            let i = board.thing(0, What::Undo, (at.w, at.h), undo.into(), old, |dc| chip(dc, &self.face, self.screen.scale, soft, 0.0, 0.0, undo).map(drop))?;
            board.goes(i, at.x, at.y, (0.0, px(10.0)))?;
            if shows {
                spots.push((at, Spot::Desk(Does::Undelete)));
            }
        }
        Ok(())
    }

    /// The foot of the note: what can be done with it, and whether it is saved.
    fn lay_paper(&self, board: &mut Board, desk: &Desk, old: &mut Vec<Thing>, spots: &mut Spots) -> Result<()> {
        let (px, soft) = (|v: f32| self.px(v), self.soft());
        let (paper, shows) = (board.places.paper, board.places.wide || desk.reading);
        let (high, y) = (px(CHIP), paper.h - px(FOOT) + ((px(FOOT) - px(CHIP)) / 2.0).round());
        let chip = |what, does, sign, word: &str| Chip { what, does, sign, word: word.into() };
        let reminds = desk.reminds();
        let mut left = [
            chip(What::Check, Does::Check, "\u{E9D5}", crate::say("Checklist", "Lista")),
            chip(What::Remind, Does::Remind, "\u{EA8F}", &reminds.map_or_else(|| crate::say("Remind me", "Recordar").into(), moment)),
        ];
        let right = [chip(What::Copy, Does::Copy, "\u{E8C8}", ""), chip(What::Delete, Does::Delete, "\u{E74D}", "")];
        let word = match desk.word {
            Word::Nothing => "",
            Word::Saving => crate::say("Saving…", "Guardando…"),
            Word::Saved => crate::say("Saved", "Guardado"),
            Word::Failed => crate::say("Not saved", "Sin guardar"),
            Word::Copied => crate::say("Copied", "Copiado"),
        };
        let wide = |c: &Chip| -> Result<f32> {
            let sign = if c.sign.is_empty() { 0.0 } else { self.glyph.measure(c.sign)?.0 };
            Ok(match (c.sign.is_empty(), c.word.is_empty()) {
                (_, true) => px(34.0),
                (true, _) => self.face.measure(&c.word)?.0 + px(24.0),
                _ => px(12.0) + sign + px(7.0) + self.face.measure(&c.word)?.0.ceil() + px(14.0),
            })
        };
        // Where all of it doesn't fit, only the signs say it (but for when it reminds).
        let word_wide = [crate::say("Saving…", "Guardando…"), crate::say("Not saved", "Sin guardar")].iter().map(|w| self.dim.measure(w).map_or(0.0, |m| m.0)).fold(0.0, f32::max);
        let needs = left.iter().map(&wide).sum::<Result<f32>>()? + px(6.0) * left.len() as f32 + px(34.0) * right.len() as f32 + word_wide + px(10.0);
        if needs > paper.w - px(20.0) {
            left.iter_mut().filter(|c| c.what == What::Check || reminds.is_none()).for_each(|c| c.word.clear());
        }
        let mut x = paper.x + px(10.0);
        let mut puts = |c: &Chip, (x, y): (f32, f32), from: (f32, f32), board: &mut Board| -> Result<f32> {
            let at = Shape { x, y, w: wide(c)?, h: high, r: high / 2.0 * soft };
            let boxed = !c.word.is_empty();
            let i = board.thing(1, c.what, (at.w, at.h), format!("{}{}", c.sign, c.word), old, |dc| {
                if boxed {
                    fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
                }
                let mid = |h: f32| ((at.h - h) / 2.0).round();
                let (gw, gh) = if c.sign.is_empty() { (0.0, 0.0) } else { self.glyph.measure(c.sign)? };
                let side = if boxed { px(12.0) } else { ((at.w - gw) / 2.0).round() };
                if !c.sign.is_empty() {
                    self.glyph.draw(dc, c.sign, side, mid(gh), f32::MAX)?;
                }
                if !boxed { return Ok(()) }
                let (_, wh) = self.face.measure(&c.word)?;
                self.face.draw(dc, &c.word, side + if gw > 0.0 { gw + px(7.0) } else { 0.0 }, mid(wh), f32::MAX)
            })?;
            board.goes(i, at.x, at.y, from)?;
            if shows {
                spots.push((at, Spot::Desk(c.does)));
            }
            Ok(at.w)
        };
        for c in &left {
            x += puts(c, (x, y), (0.0, 0.0), board)? + px(6.0);
        }
        // The times come out of what asks for them, over it: that stays where it is, for the next click to put them away.
        if desk.asks {
            let times = When::ALL.into_iter().enumerate().filter(|(_, when)| Desk::at(*when).is_some()).map(|(n, when)| chip(What::When(n), Does::At(when), "", offered(when)));
            // (With one set, the last is to have none.)
            let never = reminds.map(|_| chip(What::Never, Does::Never, "\u{E7ED}", ""));
            let mut x = paper.x + px(10.0);
            for c in times.chain(never) {
                x += puts(&c, (x, y - px(TIMES)), (0.0, px(10.0)), board)? + px(6.0);
            }
        }
        let mut end = paper.x + paper.w - px(8.0);
        for c in right.iter().rev() {
            end -= px(34.0);
            puts(c, (end, y), (0.0, 0.0), board)?;
        }
        if !word.is_empty() {
            let (w, h) = self.dim.measure(word)?;
            let pen = if desk.word == Word::Failed { self.dim.tinted(Color { A: 255, R: 255, G: 153, B: 164 }) } else { self.dim.tinted(PALE) };
            // (Another word takes the place of the one there is.)
            if board.told && let Some(n) = old.iter().position(|t| t.what == What::Word && t.says != word) {
                let was = old.swap_remove(n);
                let faint = Thing { what: What::None, ..was };
                old.push(faint);
            }
            let i = board.thing(1, What::Word, (w.ceil(), high), word.into(), old, |dc| pen.draw(dc, word, 0.0, ((high - h) / 2.0).round(), f32::MAX))?;
            board.goes(i, end - px(8.0) - w.ceil(), y, (0.0, 0.0))?;
        }
        Ok(())
    }

    /// What the note says, and its caret.
    fn lay_text(&mut self, board: &mut Board, desk: &Desk, spots: &mut Spots) -> Result<()> {
        let scale = board.scale;
        let px = move |v: f32| (v * scale).round();
        let times = if desk.asks { px(TIMES) } else { 0.0 };
        let (room, shows) = (Shape { h: board.text.at.h - times, ..board.text.at }, board.places.wide || desk.reading);
        board.text.view.cut(times, if board.told { 160 } else { 0 })?;
        let mut wide = board.measures();
        let text = desk.page.text();
        // (The caret at the end of a full row has its room.)
        board.rows.again(text, room.w - px(4.0), room.w - px(4.0) - px(AFTER_BOX), &mut wide);
        let mut y = 0.0;
        let was = board.tops.len();
        board.tops.clear();
        let titled = board.rows.all.iter().skip(1).position(|row| row.first).map_or(board.rows.all.len(), |n| n + 1);
        board.titled = titled;
        for n in 0..board.rows.all.len() {
            board.tops.push(y);
            y += px(if n < titled { TITLE } else { LINE });
        }
        board.text.long = y;
        // (Its number changes too when what was written joins a file: it is another if it says so, which is no harm.)
        let another = std::mem::replace(&mut board.of, desk.open) != desk.open;
        // The caret, and as far as it shows.
        let (caret, on) = (desk.page.caret(), desk.on == On::Page && shows);
        let n = page::row_of(&board.rows.all, caret);
        let row = board.rows.all[n].clone();
        let (tall, x) = (if n < titled { px(TITLE) } else { px(LINE) }, board.indent(&row) + wide(n < titled, &text[row.from..caret]));
        let high = if n < titled { px(24.0) } else { px(17.0) };
        let at = Shape { x, y: board.tops[n] + ((tall - high) / 2.0).round(), w: px(2.0).max(1.0), h: high, r: px(1.0) };
        let mut to = board.text.roll.to();
        if another || (caret != board.was && on) {
            to = to.min(board.tops[n]).max(board.tops[n] + tall - room.h);
        }
        let to = if another { rolled(0.0, 0.0, y, room.h) } else { rolled(to, 0.0, y, room.h) };
        let first = !board.told || another;
        if first { board.text.roll.put(to)? } else { board.text.roll.go(to)? }
        if board.caret.to() != at {
            if first { board.caret.put(at)? } else { board.caret.go(at)? }
        }
        if on && (first || caret != board.was || board.caret.seen() == 0.0) {
            board.caret.show(1.0, 1)?;
            board.caret.blink()?;
        } else if !on {
            board.caret.show(0.0, 1)?;
        }
        board.was = caret;

        // Its rows: each the one that said the same, in its place or as far from the end; or else the one that was there.
        let (some, mut old) = (desk.page.selection(), std::mem::take(&mut board.lines));
        if another {
            for line in old.drain(..) {
                line.piece.surface.leave()?;
                self.bin(line);
            }
        }
        let (accent, count) = (self.accent(false), board.rows.all.len());
        let mut rows: Vec<(usize, String, f32)> = Vec::new();
        for (n, row) in board.rows.all.iter().enumerate() {
            let high = px(if n < titled { TITLE } else { LINE });
            if board.text.near(board.tops[n], high) {
                let sign = if row.first { row.check } else { None };
                rows.push((n, format!("{}{:?}{:?}{}", n < titled, row.check, sign, &text[row.from..row.to]), high));
            }
        }
        let shift = count as isize - was as isize;
        let mut found: Vec<Option<Line>> = rows.iter().map(|_| None).collect();
        for pass in 0..3 {
            for (slot, (n, says, high)) in found.iter_mut().zip(&rows) {
                let there = |line: &Line| match pass {
                    0 => line.n == *n && line.says == *says,
                    1 => line.n as isize + shift == *n as isize && line.says == *says,
                    _ => line.n == *n && line.high == *high,
                };
                if slot.is_none() && let Some(i) = old.iter().position(there) {
                    *slot = Some(old.swap_remove(i));
                }
            }
        }
        for (slot, (n, says, high)) in found.into_iter().zip(rows) {
            let row = board.rows.all[n].clone();
            let (title, from) = (n < titled, board.indent(&row));
            let words = &text[row.from..row.to];
            let lit = (some.start < row.to.max(row.from + 1) && some.end > row.from && !some.is_empty()).then(|| {
                let mut far = |at: usize| from + wide(title, &text[row.from..at.clamp(row.from, row.to)]);
                // (A line's end that is selected too is seen as such.)
                let ends = some.end > row.to && (text[row.to..].starts_with('\n') || row.to == row.from);
                (far(some.start), far(some.end) + if ends { px(6.0) } else { 0.0 })
            });
            let new = slot.is_none();
            let mut line = match slot {
                Some(line) => line,
                None => Line { n, says: String::new(), lit: None, high, piece: board.text.stand.piece(room.w as u32, high as u32)? },
            };
            if new || line.says != says || line.lit != lit {
                let done = row.check == Some(true);
                let pen = if title { board.title.tinted(WHITE) } else { board.body.tinted(if done { PALE } else { WHITE }) };
                line.piece.surface.paint(|dc| {
                    let h = pen.measure(if words.is_empty() { " " } else { words })?.1;
                    let y = ((high - h) / 2.0).round();
                    if let Some((a, b)) = lit {
                        fill(dc, Shape { x: a, y: px(1.0), w: b - a, h: high - px(2.0), r: px(4.0) }, Color { A: 110, ..accent })?;
                    }
                    if row.first && let Some(done) = row.check {
                        let sign = self.glyph.tinted(if done { accent } else { PALE });
                        let sign_of = if done { TICKED } else { BOXED };
                        sign.draw(dc, sign_of, px(1.0), ((high - sign.measure(sign_of)?.1) / 2.0).round(), f32::MAX)?;
                    }
                    if text.is_empty() {
                        let hint = crate::say("Title", "Título");
                        return pen.tinted(Color { A: 90, ..WHITE }).draw(dc, hint, 0.0, y, room.w);
                    }
                    if words.is_empty() { return Ok(()) }
                    pen.draw(dc, words, from, y, f32::MAX)?;
                    if done {
                        let w = pen.measure(words.trim_end())?.0;
                        fill(dc, Shape { x: from, y: (high / 2.0).round(), w, h: px(1.0).max(1.0), r: 0.0 }, PALE)?;
                    }
                    Ok(())
                })?;
            }
            (line.n, line.says, line.lit) = (n, says, lit);
            if new {
                line.piece.put(0.0, -board.tops[n])?;
                // (What is being written is there at once.)
                if board.told && !(on && desk.page.caret() >= row.from && desk.page.caret() <= row.to) {
                    line.piece.surface.enter(0.0, if another { px(8.0) } else { 0.0 })?;
                }
            } else {
                line.piece.go(0.0, -board.tops[n], Swing::alone())?;
            }
            board.lines.push(line);
        }
        for line in old {
            line.piece.surface.leave()?;
            self.bin(line);
        }
        if shows {
            // (All of the paper over its foot.)
            let paper = board.places.paper;
            spots.push((Shape { h: paper.h - px(FOOT) - times, r: 0.0, ..paper }, Spot::Desk(Does::Text)));
        }
        Ok(())
    }
}

/// Whether that key is down. (Not in the tests, where nobody presses any.)
pub(super) fn held(key: i32) -> bool {
    !cfg!(test) && unsafe { GetKeyState(key) } < 0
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

    /// That point, counted from where what is under the subview's head starts.
    pub(super) fn notes_at(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let panel = self.panel_at(Panel::Quick);
        (x - panel.x, y - panel.y - self.px(EDGE) - self.px(HEAD) - self.px(AIR))
    }

    fn note_under(&self, (x, y): (f32, f32)) -> Option<Does> {
        match self.hit(x, y) {
            Some(Hit::Quick(Spot::Desk(does), _)) if self.noting() => Some(does),
            _ => None,
        }
    }

    /// The pointer is there: over what is written it is a beam.
    pub fn notes_beam(&self, at: Option<(f32, f32)>) {
        let on = at.is_some_and(|at| self.on_box(at) || matches!(self.note_under(at), Some(Does::Text | Does::Search | Does::Name)));
        if BEAM.swap(on, Relaxed) != on {
            // (Now too: it may not go another step.)
            unsafe { SetCursor(LoadCursorW(None, if on { IDC_IBEAM } else { IDC_ARROW }).ok()) };
        }
    }

    /// The button went down there. True if that is on what the note says: until it comes up, what is on the pointer's way is selected.
    pub fn notes_press(&mut self, painter: &Painter, x: f32, y: f32) -> Result<bool> {
        if self.on_box((x, y)) {
            return self.box_pressed(painter, x).map(|_| false);
        }
        let Some(on) = self.note_under((x, y)) else { return Ok(false) };
        let ((ax, ay), scale, face) = (self.notes_at((x, y)), self.screen.scale, self.face.tinted(WHITE));
        let Some(board) = self.notes_board_of() else { return Ok(false) };
        let near = |(since, a, b): (Instant, f32, f32)| since.elapsed().as_millis() < unsafe { GetDoubleClickTime() }.into() && (x - a).abs() < 5.0 && (y - b).abs() < 5.0;
        let twice = board.down.take().is_some_and(near);
        if !twice {
            board.down = Some((Instant::now(), x, y));
        }
        // (Of a word, the letter that is under the pointer: not the nearest gap.)
        let ax = if twice { ax - 4.0 * scale } else { ax };
        let drags = match on {
            Does::Text => desk::with(|desk| {
                let (at, boxed) = board.under(&desk.page, ax, ay);
                if boxed {
                    return false;
                }
                desk.on = On::Page;
                if twice { desk.page.word(at) } else { desk.page.point(at, held(SHIFT)) };
                true
            }),
            Does::Search | Does::Name => {
                let line = if on == Does::Search { board.search.ground.to().x + board.px(38.0) } else { board.name.ground.to().x + board.px(14.0) };
                desk::with(|desk| {
                    let field = if on == Does::Search { desk.on = On::Search; &mut desk.search } else { &mut desk.name };
                    let at = letter(&face, field, ax - line).unwrap_or(0);
                    if twice { field.word(at) } else { field.point(at, held(SHIFT)) };
                });
                self.notes_again(painter)?;
                return Ok(false);
            }
            _ => return Ok(false),
        };
        board.drags = drags && !twice;
        self.notes_again(painter)?;
        Ok(drags)
    }

    /// The pointer went there with the button down. False if it isn't on what a note says that it went down.
    pub fn notes_drag(&mut self, painter: &Painter, x: f32, y: f32) -> Result<bool> {
        let (ax, ay) = self.notes_at((x, y));
        let Some(board) = self.notes_board_of().filter(|board| board.drags) else { return Ok(false) };
        if desk::with(|desk| { let (at, _) = board.under(&desk.page, ax, ay); desk.page.point(at, true) }) {
            self.notes_again(painter)?;
        }
        Ok(true)
    }

    /// The button came up. True if something was being selected: it is no click.
    pub fn notes_drop(&mut self) -> bool {
        self.notes_board_of().is_some_and(|board| std::mem::take(&mut board.drags))
    }

    /// A click on something of them, there.
    pub fn notes_does(&mut self, painter: &Painter, does: Does, at: (f32, f32)) -> Result<()> {
        let (x, y) = self.notes_at(at);
        let Some(board) = self.notes_board_of() else { return Ok(()) };
        desk::with(|desk| match (does, board.under(&desk.page, x, y)) {
            (Does::Text, (at, true)) => {
                let turned = desk.page.turn(at);
                desk.wrote(turned);
            }
            _ => desk.does(does),
        });
        self.notes_again(painter)
    }

    /// What is on the way back, with the arrow, Esc or the mouse's button. False: only the subview is left.
    pub fn notes_back(&mut self, painter: &Painter) -> Result<bool> {
        if self.day_back() {
            return Ok(true);
        }
        if !self.noting() || self.planning() {
            return Ok(false);
        }
        let narrow = self.notes_board_of().is_some_and(|board| !board.places.wide);
        let back = desk::with(|desk| desk.back(narrow));
        if back {
            self.notes_again(painter)?;
        }
        Ok(back)
    }

    /// A key that brings no letter.
    pub fn notes_key(&mut self, painter: &Painter, key: usize) -> Result<()> {
        let (words, keeps) = (held(CONTROL), held(SHIFT));
        if self.planned() { self.plan_pressed(painter, key, words, keeps) } else { self.notes_pressed(painter, key, words, keeps) }
    }

    fn notes_pressed(&mut self, painter: &Painter, key: usize, words: bool, keeps: bool) -> Result<()> {
        let Some(board) = self.notes_board_of() else { return Ok(()) };
        let way = match key {
            0x23 => Some(Way::End),
            0x24 => Some(Way::Home),
            0x25 => Some(Way::Left),
            0x27 => Some(Way::Right),
            _ => None,
        };
        let some = (board.text.at.h / board.px(LINE)) as isize - 1;
        let by = match key {
            0x21 => -some,
            0x22 => some,
            0x26 => -1,
            0x28 => 1,
            _ => 0,
        };
        let changed = desk::with(|desk| {
            let (writes, here) = (desk.on, board.places.wide || desk.reading);
            let field = match writes {
                On::Search => Some(&mut desk.search),
                On::Name => Some(&mut desk.name),
                On::Page => None,
            };
            match (field, way) {
                (Some(field), Some(way)) => field.go(way, words, keeps),
                (Some(field), None) if key == 0x2E => field.delete(words),
                // From the search, up and down are the list's.
                (Some(_), None) if by != 0 && writes == On::Search => { desk.step(by.signum()); true }
                (None, Some(way)) if here => desk.page.go(way, words, keeps, &board.rows.all),
                (None, None) if by != 0 && here => desk.page.rise(by, keeps, &board.rows.all, &mut board.measures()),
                (None, None) if key == 0x2E && here => { let gone = desk.page.delete(words); desk.wrote(gone) }
                _ => false,
            }
        });
        if changed { self.notes_again(painter) } else { Ok(()) }
    }

    /// What `WM_CHAR` brings.
    pub fn notes_typed(&mut self, painter: &Painter, unit: u16) -> Result<()> {
        if self.planned() {
            return self.plan_typed(painter, unit);
        }
        let narrow = self.notes_board_of().is_some_and(|board| !board.places.wide);
        let changed = desk::with(|desk| {
            // (Where only the list is seen, what is typed is searched.)
            if narrow && !desk.reading && desk.on == On::Page {
                desk.on = On::Search;
            }
            let field = match desk.on {
                On::Search => Some(&mut desk.search),
                On::Name => Some(&mut desk.name),
                On::Page => None,
            };
            match (unit, field) {
                // Ctrl+V.
                (0x16, _) => { pad::paste(page::LONG, "Pasted\nfrom nobody's clipboard"); false }
                // Ctrl+C and Ctrl+X.
                (0x03 | 0x18, field) => {
                    let picked = field.as_ref().map_or_else(|| desk.page.picked(), |field| field.picked().to_string());
                    if picked.is_empty() { return false }
                    pad::copy(picked);
                    match field {
                        _ if unit == 0x03 => false,
                        Some(field) => field.cut().is_some(),
                        None => { let cut = desk.page.cut().is_some(); desk.wrote(cut) }
                    }
                }
                // Ctrl+N and Ctrl+F.
                (0x0E, _) => { desk.does(Does::Add); true }
                (0x06, _) => { (desk.on, desk.reading) = (On::Search, false); true }
                // Enter, in a box: the first that was found, or a notebook of that name. Tab goes from one to another.
                (0x0D, Some(_)) if desk.on == On::Name => { desk.named(); true }
                (0x0D, Some(_)) => {
                    let list: Vec<u32> = desk.notes.list(desk.book, desk.search.text()).iter().map(|n| n.id).collect();
                    let first = list.iter().find(|id| **id == desk.open).or(list.first()).copied();
                    first.into_iter().for_each(|id| desk.does(Does::Open(id)));
                    true
                }
                (0x09, _) if desk.on == On::Name => { desk.on = On::Page; true }
                (0x09, _) => { desk.on = if desk.on == On::Page { On::Search } else { On::Page }; !narrow }
                (_, Some(field)) => field.typed(unit),
                (_, None) => {
                    let text = desk.page.text().len();
                    let moved = desk.page.typed(unit);
                    // (Ctrl+A only selects.)
                    if unit == 0x01 && text == desk.page.text().len() { moved } else { desk.wrote(moved) }
                }
            }
        });
        if changed { self.notes_again(painter) } else { Ok(()) }
    }

    /// What the clipboard had, or that it has now what was copied.
    pub fn notes_said(&mut self, painter: &Painter, said: &pad::Said) -> Result<()> {
        if self.planned() {
            return self.plan_said(painter, said);
        }
        desk::with(|desk| match said {
            pad::Said::Pasted(text) => {
                match desk.on {
                    On::Search => _ = desk.search.paste(text),
                    On::Name => _ = desk.name.paste(text),
                    On::Page => { let pasted = desk.page.paste(text); desk.wrote(pasted); }
                }
            }
            pad::Said::Copied => desk.word = Word::Copied,
        });
        self.notes_again(painter)
    }

    /// The wheel turned there: the list or the note rolls. False if it isn't theirs.
    pub fn notes_rolls(&mut self, painter: &Painter, (x, y): (f32, f32), notches: f32) -> Result<bool> {
        if self.daily() {
            return self.day_rolls(painter, (x, y), notches);
        }
        let panel = self.panel_at(Panel::Quick);
        if !self.noting() || x < panel.x || x >= panel.x + panel.w || y < panel.y || y >= panel.y + panel.h {
            return Ok(false);
        }
        let ((ax, _), by) = (self.notes_at((x, y)), -notches * self.px(NOTCH));
        if self.planning() {
            return self.plan_rolls(painter, (x, y), notches);
        }
        let Some(board) = self.notes_board_of() else { return Ok(false) };
        let reads = if board.places.wide { ax >= board.places.paper.x } else { board.reads };
        let (gone, asks) = desk::with(|desk| (desk.gone, desk.asks));
        let cut = board.px(if !reads && gone { GONE } else if reads && asks { TIMES } else { 0.0 });
        let long = board.places.inner.h;
        let rolls = if reads { &board.text } else { &board.list };
        let room = if reads { rolls.at.h } else { long - rolls.at.y } - cut;
        rolls.roll.go(rolled(rolls.roll.to(), by, rolls.long, room))?;
        self.notes_again(painter)?;
        // (Another thing is under the pointer, which hasn't moved.)
        self.quick.point(None)?;
        self.point(Some((x, y)))?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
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
}
