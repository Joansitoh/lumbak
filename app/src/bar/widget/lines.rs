//! What a widget says in its panel: a line for each thing, that goes to its place when there are others.
use super::*;

/// A line of the panel.
pub(in crate::bar) struct Row {
    /// What it is about: one with the same is the same line.
    pub(super) key: String,
    pub piece: Piece,
    /// How high it is and the most there is over it, px.
    pub(super) tall: f32,
    pub(super) air: f32,
    /// It hasn't been in its place yet.
    pub new: bool,
    pub(super) old: bool,
    pub has: Has,
    /// How hot what it tells is, if it says so: what holds the number, the number, and whether it is too hot.
    pub heat: Option<(Surface, Digits, bool)>,
}

/// What a line has besides what was painted when it was made.
pub(in crate::bar) enum Has {
    Command(Box<lumbi::Entry>),
    Mascot(Box<lumbi::Mascot>),
    Turns(Box<lumbi::rows::Turns>),
    Step(Box<lumbi::steps::Step>),
    Talk(Box<lumbi::chat::Talk>),
    Said(Box<lumbi::chat::Said>),
    Folds(Box<lumbi::chat::Folds>),
    Tools(Box<lumbi::chat::Tools>),
    Nothing,
    /// A value of 100: its number, and beside it a bar as full as that with words under it, as they were painted.
    Full(Digits, Surface, Option<Filled>),
    /// The load's: its number, the highest there was, and beside them the last minutes.
    Line(Digits, Digits, Surface),
    /// The foot of a panel with pages: the light over its buttons, and which has it.
    Foot(Plate, Option<bool>),
}

/// What a bar was last painted with: the words under it, how full it is of 100, and where its mark is, if it has one, and
/// whether that says that it will end too soon.
type Filled = (String, u32, Option<(u32, bool)>, Color);

/// The button in the head of the panel that is open: its sign, with the light over it.
pub(in crate::bar) struct Button {
    pub(super) of: Widget,
    pub(super) piece: Piece,
    pub(super) sign: Surface,
    pub(super) light: Plate,
    pub(super) lit: bool,
    pub(super) spins: bool,
}

/// Which button that is, and its sign: Task Manager, asking again, or Windows' settings of the devices.
pub(in crate::bar) fn button_of(widget: Widget) -> (Hit, &'static str) {
    match widget {
        Widget::Load => (Hit::Tasks, "\u{E9D9}"),
        Widget::Ai => (Hit::Again, "\u{E72C}"),
        Widget::Devices => (Hit::Bluetooth, "\u{E713}"),
        Widget::Talk | Widget::Lumbi | Widget::Notes => (Hit::Widget(widget), ""), // (its panel has none, or it has no panel: `head_button`)
    }
}

impl Row {
    pub fn new(key: &str, piece: Piece, (tall, air): (f32, f32), has: Has) -> Row {
        Row { key: key.to_string(), piece, tall, air, new: true, old: false, has, heat: None }
    }

    /// There is that much over it at most, px.
    pub fn over(&mut self, air: f32) {
        self.air = air;
    }

    /// It takes so many px, however high what was painted is.
    pub fn takes(&mut self, tall: f32) {
        self.tall = tall;
    }

    /// Its number is of now, or isn't.
    pub fn age(&mut self, old: bool) -> Result<()> {
        let turns = std::mem::replace(&mut self.old, old) != old && !self.new;
        if turns { self.piece.surface.fade(seen(old)) } else { Ok(()) }
    }
}

pub(super) fn seen(old: bool) -> f32 {
    if old { OLD } else { 1.0 }
}

/// The panel's lines while they are told again: those there were, and those there are, from the top.
pub(in crate::bar) struct Board {
    pub(super) was: Vec<Row>,
    pub(super) is: Vec<Row>,
}

impl Board {
    /// The line that was about that.
    pub fn take(&mut self, key: &str) -> Option<Row> {
        self.was.iter().position(|row| row.key == key).map(|n| self.was.swap_remove(n))
    }

    pub fn push(&mut self, row: Row) {
        self.is.push(row);
    }
}

/// The lines of a widget's panel that are in a block of the Start menu: what stands there, and how high they are in all.
pub(in crate::bar) struct Lines {
    pub stand: Stand,
    pub(in crate::bar) rows: Vec<Row>,
    pub high: f32,
}

impl Lines {
    pub fn new(painter: &Painter, wide: f32) -> Result<Self> {
        Ok(Lines { stand: Stand::new(painter, wide)?, rows: Vec::new(), high: 0.0 })
    }
}

impl Bar {
    /// What `tell` does to the lines of that widget's panel it does to these, in a block that is `wide`: they are the panel's
    /// meanwhile. (The two are never seen at once.) They count from the block's top: `end_lines`.
    pub(in crate::bar) fn in_block(&mut self, widget: Widget, lines: &mut Lines, wide: f32, tell: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        let swap = |bar: &mut Self, lines: &mut Lines| {
            let shown = &mut bar.widgets[widget as usize];
            std::mem::swap(&mut shown.stand, &mut lines.stand);
            std::mem::swap(&mut shown.rows, &mut lines.rows);
            std::mem::swap(&mut shown.size.1, &mut lines.high);
        };
        swap(self, lines);
        self.framed = Some(wide);
        let told = tell(self);
        self.framed = None;
        swap(self, lines);
        told
    }

    /// The panel is told again: `end_lines` takes it back.
    pub(in crate::bar) fn begin_lines(&mut self, widget: Widget) -> Board {
        Board { was: std::mem::take(&mut self.widgets[widget as usize].rows), is: Vec::new() }
    }

    /// A line that is only words: `draw` writes them, and other words are another line (`key`). It takes `tall` px, and is
    /// `high` ones.
    pub(in crate::bar) fn words(&self, widget: Widget, key: &str, (tall, high, air): (f32, f32, f32), draw: impl FnOnce(&Context) -> Result<()>) -> Result<Row> {
        let piece = self.widgets[widget as usize].stand.piece(self.inner() as u32, high as u32)?;
        piece.surface.paint(draw)?;
        Ok(Row::new(key, piece, (tall, air), Has::Nothing))
    }

    /// A line for a value of 100: what it is, and under that its number; beside them, its bar (`fill_up`).
    pub(in crate::bar) fn full(&self, widget: Widget, painter: &Painter, key: &str, title: &str, air: f32) -> Result<Row> {
        let (left, high, room) = (self.px(CHART), self.px(ROW), self.px(2.0));
        let piece = self.widgets[widget as usize].stand.piece(self.inner() as u32, high as u32)?;
        piece.surface.paint(|dc| self.dim.draw(dc, title, 0.0, 0.0, left - self.px(8.0)))?;
        let now = count(painter, &self.title, false)?.0;
        now.place(0.0, ((high - now.high()) / 2.0).round())?;
        let bar = Surface::new(painter, (self.inner() - left + 2.0 * room) as u32, (high + 2.0 * room) as u32)?;
        bar.place(left - room, -room)?;
        let inside = piece.surface.visual().Children()?;
        inside.InsertAtTop(now.visual())?;
        inside.InsertAtTop(bar.visual())?;
        Ok(Row::new(key, piece, (high, air), Has::Full(now, bar, None)))
    }

    /// Its number is this one, and its bar as full, with a mark at that part of it, if any, which may be a warning; under
    /// that, `words` (which may be two lines). It is painted only if it is another.
    pub(in crate::bar) fn fill_up(&self, row: &mut Row, part: Option<u32>, mark: Option<(u32, bool)>, words: &str) -> Result<()> {
        let Has::Full(now, bar, painted) = &mut row.has else { return Ok(()) };
        now.show(&part.map_or(String::new(), |part| format!("{part}%")))?;
        let tint = self.accent(true);
        let Some(part) = part.filter(|part| painted.as_ref().is_none_or(|p| (&*p.0, p.1, p.2, p.3) != (words, *part, mark, tint))) else { return Ok(()) };
        let (air, high, under) = (self.px(2.0), self.px(FULL), self.px(UNDER));
        let (w, top) = (self.inner() - self.px(CHART), air + ((self.px(ROW) - high - under - self.dim.measure(words)?.1) / 2.0).round());
        let all = Shape { x: air, y: top, w, h: high, r: high / 2.0 };
        let (wide, out, away) = (self.px(MARK.0), self.px(MARK.1).min(air + top), self.px(MARK.2));
        let mark_x = |at: u32| (air + (w * at as f32 / 100.0 - wide / 2.0).clamp(0.0, w - wide)).round();
        // (With no mark there is nothing the bar keeps from: that is after its end.)
        let gap = mark.map_or((f32::MAX, f32::MAX), |(at, _)| (mark_x(at) - away, mark_x(at) + wide + away));
        bar.paint(|dc| {
            fill_but(dc, all, gap, FAINT)?;
            if part > 0 {
                fill_but(dc, Shape { w: (w * part as f32 / 100.0).max(high), ..all }, gap, tint)?;
            }
            if let Some((at, warns)) = mark {
                fill(dc, Shape { x: mark_x(at), y: top - out, w: wide, h: high + 2.0 * out, r: self.round(wide / 2.0) }, if warns { AMBER } else { WHITE })?;
            }
            self.dim.draw(dc, words, air, top + high + under, w)
        })?;
        *painted = Some((words.to_string(), part, mark, tint));
        Ok(())
    }

    /// The panel has these lines now, as far from one another as the screen has room for: the new ones come in, the others
    /// go to their places, and what is no more leaves. How high it is. Before it opens, and while it is open.
    pub(in crate::bar) fn end_lines(&mut self, widget: Widget, board: Board) -> Result<f32> {
        let framed = self.framed.is_some();
        let (Board { was, is: mut rows }, open, edge) = (board, self.grown(widget), if framed { 0.0 } else { self.px(EDGE) });
        let room = if framed { f32::MAX } else { self.tallest() };
        let gaps = rows.iter().filter(|row| row.air > 0.0).count().max(1) as f32;
        let between = ((room - 2.0 * edge - rows.iter().map(|row| row.tall).sum::<f32>()) / gaps).floor().max(self.px(CLOSE));
        let mut y = edge;
        let places: Vec<f32> = rows.iter().map(|row| {
            let at = y + row.air.min(between);
            y = at + row.tall;
            at
        }).collect();
        let high = y + edge;
        let size = (self.px(WIDE), high);
        if std::mem::replace(&mut self.widgets[widget as usize].size, size).1 != high && open && !framed {
            self.lay()?;
        }
        if !framed {
            self.widgets[widget as usize].stand.tall(high, open.then_some(self.glass_of(Panel::Widget(widget)).swing()))?;
        }
        for (row, y) in rows.iter_mut().zip(places) {
            // (What stands in a block hangs from its top, however high it is.)
            self.set_piece(widget, &row.piece, (edge, if framed { -y } else { high - y }), row.new)?;
            if std::mem::take(&mut row.new) {
                if open { come(&row.piece.surface, row.old, 140, self.edgeward(self.px(10.0)))? } else { row.piece.surface.visual().SetOpacity(seen(row.old))? }
            }
        }
        self.widgets[widget as usize].rows = rows;
        for row in was {
            row.piece.surface.leave()?;
            self.bin(row);
        }
        Ok(high)
    }
}
