//! All that has changed, as a list that rolls.
use super::*;

/// How wide a line of what is told is, at most.
pub(super) const LINE: f32 = 720.0;

/// One line of all the changes.
pub(super) struct Line {
    pub(super) text: String,
    pub(super) kind: Kind,
    pub(super) y: f32,
    pub(super) h: f32,
    /// Painted only while it is near what is seen.
    pub(super) there: Option<Surface>,
}

/// The second page.
pub(super) struct List {
    /// What comes and goes with it all.
    pub(super) back: Surface,
    pub(super) view: View,
    pub(super) roll: Roll,
    pub(super) lines: Vec<Line>,
    /// How far down it is.
    pub(super) thumb: Plate,
    pub(super) size: (f32, f32),
    pub(super) high: f32,
    pub(super) scale: f32,
}

impl List {
    pub(super) fn new(painter: &Painter, scale: f32, (w, h): (f32, f32), ink: &Ink) -> Result<List> {
        let px = |v: f32| (v * scale).round();
        let size = (w - 2.0 * px(EDGE), h - px(STAGE.0) - px(FOOT));
        let back = Surface::new(painter, 1, 1)?;
        back.place(px(EDGE), px(STAGE.0))?;
        let view = View::new(painter, size.0, size.1)?;
        back.visual().Children()?.InsertAtTop(view.visual())?;
        let (roll, mut all, mut y) = (view.roll()?, Vec::new(), 0.0);
        for (kind, text) in lines() {
            y += if kind == Kind::Head && y > 0.0 { px(18.0) } else { 0.0 };
            let h = match kind {
                Kind::Head => px(40.0),
                Kind::Word => ink.line.high(&text, size.0 - px(24.0), LINES)?,
                Kind::Change => ink.line.high(&text, size.0 - px(INDENT + 24.0), LINES)? + px(12.0),
            };
            all.push(Line { text, kind, y, h, there: None });
            y += h;
        }
        let thumb = Plate::new(painter, Shape::default(), Color { A: 70, ..WHITE })?;
        back.visual().Children()?.InsertAtTop(thumb.visual())?;
        let mut list = List { back, view, roll, lines: all, thumb, size, high: y + px(8.0), scale };
        list.show(painter, ink)?;
        list.thumb.put(list.thumb_at())?;
        list.view.fades(&list.roll, list.high, list.size.1, px(28.0))?;
        Ok(list)
    }

    pub(super) fn thumb_at(&self) -> Shape {
        let (seen, w) = (self.size.1 / self.high.max(self.size.1), (4.0 * self.scale).round());
        let long = (self.size.1 * seen).max(30.0 * self.scale);
        let part = self.roll.to() / (self.high - self.size.1).max(1.0);
        Shape { x: self.size.0 - w, y: ((self.size.1 - long) * part).round(), w, h: long.round(), r: w / 2.0 }
    }

    /// What is near what is seen is painted, and what is far is let go.
    pub(super) fn show(&mut self, painter: &Painter, ink: &Ink) -> Result<()> {
        let (top, high, px) = (self.roll.to(), self.size.1, |v: f32| (v * self.scale).round());
        for line in &mut self.lines {
            let far = (line.y - top - high).max(top - line.y - line.h);
            if far > 3.0 * high {
                line.there = None;
            } else if far < high && line.there.is_none() {
                let there = Surface::new(painter, self.size.0 as u32, line.h as u32)?;
                there.paint(|dc| {
                    match line.kind {
                        Kind::Head => return ink.bold.draw(dc, &line.text, 0.0, px(8.0), f32::MAX),
                        Kind::Word => return ink.line.write(dc, &line.text, (0.0, 0.0), self.size.0 - px(24.0), LINES),
                        Kind::Change => {}
                    }
                    let dot = px(5.0);
                    fill(dc, Shape { x: px(4.0), y: px(8.0), w: dot, h: dot, r: dot / 2.0 }, accent::now())?;
                    ink.line.write(dc, &line.text, (px(INDENT), 0.0), self.size.0 - px(INDENT + 24.0), LINES)
                })?;
                there.place(0.0, line.y)?;
                self.roll.hold(there.visual())?;
                line.there = Some(there);
            }
        }
        Ok(())
    }

    pub(super) fn go(&mut self, painter: &Painter, ink: &Ink, to: f32) -> Result<()> {
        self.roll.go(to.clamp(0.0, (self.high - self.size.1).max(0.0)).round())?;
        self.show(painter, ink)?;
        self.thumb.go(self.thumb_at())
    }
}

pub(super) const INDENT: f32 = 20.0;

/// More lines than any change takes.
pub(super) const LINES: usize = 12;
