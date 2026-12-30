//! What the notes are painted on: its pieces, the line being written, and the three columns.
use super::*;

/// Something painted once for what it says.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum What {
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

pub(super) struct Thing {
    pub(super) what: What,
    pub(super) says: String,
    pub(super) size: (f32, f32),
    pub(super) piece: Piece,
    /// Of a note in the list: its title and when it was, its line, and how much of it is done, with its ring.
    pub(super) bits: [Option<Bit>; 3],
    pub(super) ring: Option<(Level, Ring)>,
    pub(super) new: bool,
}

/// Something said on a row that goes to its place, comes and goes by itself.
pub(super) struct Bit {
    pub(super) says: String,
    pub(super) at: Shape,
    pub(super) surface: Surface,
    pub(super) seen: bool,
}

impl Bit {
    /// It says that, there, on `on`; or nothing any more, and fades. `now`: nobody has seen it yet.
    pub(super) fn tell(bit: &mut Option<Bit>, painter: &Painter, on: &Surface, says: Option<(String, Shape)>, now: bool, draw: impl FnOnce(&Context) -> Result<()>) -> Result<()> {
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

    pub(super) fn goes(&mut self, at: Shape, now: bool) -> Result<()> {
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
pub(super) struct Line {
    pub(super) n: usize,
    pub(super) says: String,
    /// From where to where it is selected, px.
    pub(super) lit: Option<(f32, f32)>,
    pub(super) high: f32,
    pub(super) piece: Piece,
}

/// A box to write in: its ground, what is written, and its caret.
pub(in crate::bar::quick::subview) struct Written {
    pub(super) ground: Plate,
    pub(super) line: Surface,
    pub(super) caret: Plate,
    pub(super) says: Option<(String, usize, usize, bool)>,
}

impl Written {
    /// It is seen once it is told where it goes (`Bar::lay_field`), so high.
    pub(in crate::bar::quick::subview) fn new(painter: &Painter, on: &Stand, high: f32, scale: f32, raised: Color) -> Result<Written> {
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
    pub(in crate::bar::quick::subview) fn at(&self) -> Shape {
        self.ground.to()
    }
}

/// Something with rows that rolls.
pub(in crate::bar::quick::subview) struct Rolls {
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
pub(super) struct Places {
    pub(super) inner: Shape,
    pub(super) wide: bool,
    pub(super) shelf: f32,
    pub(super) list: Shape,
    pub(super) paper: Shape,
}

pub(in crate::bar::quick::subview) struct Board {
    pub stand: Stand,
    pub(super) scale: f32,
    pub(super) places: Places,
    /// The notebooks and the list; and the note. Where one takes the place of the other, each goes to its side.
    pub(super) holds: [Piece; 2],
    pub(super) sides: [Stand; 2],
    /// Which of the two shows, there.
    pub(super) reads: bool,
    pub(super) things: Vec<Thing>,
    pub(super) search: Written,
    pub(super) name: Written,
    /// Under the notebook, and the note of the list, that are open.
    pub(super) book_lit: Plate,
    pub(super) note_lit: Plate,
    pub(super) add_lit: Plate,
    _paper: Plate,
    pub(super) list: Rolls,
    pub(super) text: Rolls,
    pub(super) rows: Rows,
    /// Where each of the rows starts.
    pub(super) tops: Vec<f32>,
    pub(super) lines: Vec<Line>,
    pub(super) caret: Plate,
    /// Which note its rows are of, and where its caret was.
    pub(super) of: u32,
    pub(super) was: usize,
    /// What the title and the rest are written with, and a title in the list.
    pub(super) title: Text,
    pub(super) body: Text,
    pub(super) bold: Text,
    pub(super) told: bool,
    /// The button is down on what is written; and when and where it went down.
    pub(super) drags: bool,
    pub(super) down: Option<(Instant, f32, f32)>,
    _shown: Shown,
}

/// With the last of them the notes have nobody who shows them.
struct Shown;

impl Shown {
    pub(super) fn new() -> Shown {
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
    pub(super) fn new(painter: &Painter, (wide, long): (f32, f32), scale: f32, (soft, lit, raised): (f32, Tint, Color)) -> Result<Self> {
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
            rows: Rows::default(), tops: Vec::new(), lines: Vec::new(), caret, of: 0, was: 0, title: title?, body: body?, bold: bold?, told: false, drags: false, down: None, _shown: Shown::new(),
        })
    }

    pub(super) fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// How wide what is written is, in the title or not.
    pub(super) fn measures(&self) -> impl FnMut(bool, &str) -> f32 + use<> {
        let (title, body) = (self.title.tinted(WHITE), self.body.tinted(WHITE));
        move |first, text| if text.is_empty() { 0.0 } else { if first { &title } else { &body }.measure(text).map_or(0.0, |size| size.0) }
    }

    /// Where a row's words start.
    pub(super) fn indent(&self, row: &Row) -> f32 {
        if row.check.is_some() { self.px(AFTER_BOX) } else { 0.0 }
    }


    /// The place of the text under a point of the panel's content, and whether that is on the box of a thing to do.
    pub(super) fn under(&self, page: &page::Page, x: f32, y: f32) -> (usize, bool) {
        let (x, y) = (x - self.text.at.x, y - self.text.at.y + self.text.roll.to());
        let n = self.tops.partition_point(|top| *top <= y).saturating_sub(1);
        let Some(row) = self.rows.all.get(n) else { return (0, false) };
        let (from, over) = (self.indent(row), self.tops.last().is_some_and(|top| y > top + self.px(LINE)));
        let boxed = row.first && row.check.is_some() && x < from - self.px(4.0) && !over;
        // (Under all of it is its end.)
        (if over { page.text().len() } else { page.along(row, x - from, &mut self.measures()) }, boxed)
    }

    /// What says that, painted now if it is new or says something else; the one there was fades if it was another thing.
    pub(super) fn thing(&mut self, side: usize, what: What, size: (f32, f32), says: String, old: &mut Vec<Thing>, draw: impl FnOnce(&Context) -> Result<()>) -> Result<usize> {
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
    pub(super) fn goes(&self, n: usize, x: f32, y: f32, from: (f32, f32)) -> Result<()> {
        let thing = &self.things[n];
        if !thing.new {
            return thing.piece.go(x, -y, Swing::alone());
        }
        thing.piece.put(x, -y)?;
        if self.told { thing.piece.surface.enter(from.0, from.1) } else { Ok(()) }
    }

    /// The caret goes there, and the text to where it is seen: in the row that is `top` down and as high as `tall`, in that `room`.
    pub(super) fn caret_at(&mut self, at: Shape, (caret, on): (usize, bool), (top, tall, room): (f32, f32, f32), another: bool) -> Result<()> {
        let mut to = self.text.roll.to();
        if another || (caret != self.was && on) {
            to = to.min(top).max(top + tall - room);
        }
        let to = if another { rolled(0.0, 0.0, self.text.long, room) } else { rolled(to, 0.0, self.text.long, room) };
        let first = !self.told || another;
        if first { self.text.roll.put(to)? } else { self.text.roll.go(to)? }
        if self.caret.to() != at {
            if first { self.caret.put(at)? } else { self.caret.go(at)? }
        }
        if on && (first || caret != self.was || self.caret.seen() == 0.0) {
            self.caret.show(1.0, 1)?;
            self.caret.blink()?;
        } else if !on {
            self.caret.show(0.0, 1)?;
        }
        self.was = caret;
        Ok(())
    }
}
