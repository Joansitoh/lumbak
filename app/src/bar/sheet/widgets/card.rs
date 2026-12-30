//! A card, as it shows: its head stays while its rows unfold under it, and fold.
use super::*;

/// A part of what is under a head: what it is known by, where it starts and how high it is.
pub(in crate::bar::sheet) struct Part<'a> {
    pub key: String,
    pub y: f32,
    pub h: f32,
    pub plan: Plan<'a>,
}

/// A card laid out: where it is in the page; and from its own corner its head and, unfolded, the rows under it.
pub(in crate::bar::sheet) struct Laid<'a> {
    pub(super) of: Of,
    pub(super) at: Shape,
    pub(super) head: Plan<'a>,
    /// (Theirs from the corner under the head.)
    pub(super) rows: Option<Vec<Part<'a>>>,
}

/// A card as it shows.
pub(in crate::bar::sheet) struct Card {
    pub of: Of,
    /// What is under it and holds it all, and cuts what is out of it.
    pub ground: Plate,
    pub(super) head: Leaf,
    pub(super) arrow: Surface,
    /// Its parts, each with where it is.
    pub(super) rows: Option<Vec<(String, f32, Leaf)>>,
}

impl Card {
    /// As it is laid out, in `under`.
    pub fn new(painter: &Painter, laid: Laid, under: &Surface) -> Result<Card> {
        let Laid { of, at, head, rows } = laid;
        let px = |v: f32| (v * head.scale).round();
        let (side, sign, title) = (px(ARROW), &head.texts[Pen::Glyph as usize], px(TITLE));
        let ground = Plate::new(painter, at, RAISED)?;
        let inside = ground.visual();
        inside.SetClip(&inside.Compositor()?.CreateInsetClip()?)?;
        under.visual().Children()?.InsertAtBottom(inside)?;
        let arrow = Surface::new(painter, side as u32, side as u32)?;
        arrow.paint(|dc| {
            let (w, h) = sign.measure("\u{E70D}")?;
            sign.draw(dc, "\u{E70D}", ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX)
        })?;
        arrow.place(at.w - px(18.0) - side, (title - side) / 2.0)?;
        let head = Leaf::new(painter, head, at.w, title)?;
        inside.Children()?.InsertAtTop(head.back.visual())?;
        if !of.fixed() { inside.Children()?.InsertAtTop(arrow.visual())?; }
        let mut card = Card { of, ground, head, arrow, rows: None };
        if let Some(rows) = rows {
            card.unfold(painter, rows, at)?;
        }
        Ok(card)
    }

    /// The rows are there, under the head, and the arrow turns.
    pub(super) fn unfold(&mut self, painter: &Painter, rows: Vec<Part>, at: Shape) -> Result<&[(String, f32, Leaf)]> {
        let rows = rows.into_iter().map(|part| self.part(painter, part, at.w)).collect::<Result<Vec<_>>>()?;
        self.arrow.turn(180.0)?;
        Ok(self.rows.insert(rows))
    }

    /// A part made, in its place.
    pub(super) fn part(&self, painter: &Painter, Part { key, y, h, plan }: Part, w: f32) -> Result<(String, f32, Leaf)> {
        let (leaf, y) = (Leaf::new(painter, plan, w, h)?, self.head.back.size().1 as f32 + y);
        leaf.back.place(0.0, y)?;
        self.ground.visual().Children()?.InsertAtBottom(leaf.back.visual())?;
        Ok((key, y, leaf))
    }

    /// Where its plates are, in the page.
    pub fn plates(&self) -> impl Iterator<Item = Shape> {
        let at = self.ground.to();
        self.rows.iter().flatten().flat_map(move |(_, y, leaf)| {
            leaf.plates.iter().map(move |(plate, ..)| {
                let p = plate.to();
                Shape { x: p.x + at.x, y: p.y + at.y + y, ..p }
            })
        })
    }

    /// Where a part is in the page, and where it ends.
    pub fn place(&self, key: &str) -> Option<(f32, f32)> {
        let (_, y, leaf) = self.rows.as_ref()?.iter().find(|part| part.0 == key)?;
        let top = self.ground.to().y + y;
        Some((top, top + leaf.back.size().1 as f32))
    }

    /// It is as laid out from now on, and gets there on its springs. What leaves.
    pub fn tell(&mut self, painter: &Painter, laid: Laid) -> Result<Vec<Box<dyn Any>>> {
        let Laid { at, head, rows, .. } = laid;
        let (way, title) = ((WAY * head.scale).round(), self.head.back.size().1 as f32);
        self.ground.go(at)?;
        let mut gone = self.head.tell(painter, head, title, false)?;
        match (&mut self.rows, rows) {
            (Some(there), Some(rows)) => {
                let (mut was, mut is) = (std::mem::take(there), Vec::new());
                for part in rows {
                    let Some(n) = was.iter().position(|old| old.0 == part.key) else {
                        let new = self.part(painter, part, at.w)?;
                        new.2.back.enter(0.0, -way)?;
                        is.push(new);
                        continue;
                    };
                    let ((key, from, mut leaf), to) = (was.swap_remove(n), title + part.y);
                    let left = leaf.tell(painter, part.plan, part.h, false)?;
                    if !left.is_empty() {
                        leaf.back.put(0.0, from)?; // (another came through it: it starts where that one was going)
                    }
                    if to != from {
                        leaf.back.slide(0.0, to)?;
                    }
                    gone.extend(left);
                    is.push((key, to, leaf));
                }
                self.rows = Some(is);
                for (.., old) in was {
                    old.back.exit(0.0, -way)?;
                    gone.push(Box::new(old));
                }
            }
            (None, Some(rows)) => self.unfold(painter, rows, at)?.iter().try_for_each(|part| part.2.back.enter(0.0, -way))?,
            (there, None) => {
                if let Some(old) = there.take() {
                    old.iter().try_for_each(|part| part.2.back.exit(0.0, -way))?;
                    self.arrow.turn(0.0)?;
                    gone.push(Box::new(old));
                }
            }
        }
        Ok(gone)
    }
}
