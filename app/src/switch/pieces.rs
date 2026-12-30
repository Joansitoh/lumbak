//! What the switcher and the task view are both made of: the field, a window's face, and an app's emblem.
use super::*;

/// What is typed, with the caret after it.
pub(super) struct Field {
    pub(super) said: String,
    /// How wide and how high it is; and what it says with nothing typed: such a one is there before anything is, on something of its own.
    pub(super) size: (f32, f32),
    pub(super) hint: &'static str,
    caret: Plate,
    pub(super) line: Surface,
}

impl Field {
    /// With its corner at `x`, `top` of what will hold it, and nothing written yet.
    pub(super) fn new((x, top): (f32, f32), (w, h): (f32, f32), hint: &'static str, caret: Tint, kit: &Kit) -> Result<Field> {
        let line = Surface::new(kit.painter, w as u32, h as u32)?;
        let caret = Plate::new(kit.painter, Shape { x: 0.0, y: ((h - kit.px(16.0)) / 2.0).round(), w: kit.px(2.0), h: kit.px(16.0), r: kit.px(1.0) }, caret)?;
        line.visual().Children()?.InsertAtTop(caret.visual())?;
        line.place(x, top)?;
        let field = Field { said: String::new(), size: (w, h), hint, caret, line };
        if !hint.is_empty() {
            field.caret.visual().SetOpacity(0.0)?;
            field.paint("", 0.0, kit)?;
        }
        Ok(field)
    }

    pub(super) fn paint(&self, typed: &str, r: f32, kit: &Kit) -> Result<()> {
        let ((w, h), left, letters) = (self.size, kit.px(LETTERS), if typed.is_empty() { kit.bar.dim.clone() } else { kit.bar.dim.tinted(WHITE) });
        let (what, glyph) = (if typed.is_empty() { self.hint } else { typed }, kit.bar.glyph.tinted(Color { A: 150, ..WHITE }));
        let ((_, high), (gw, gh)) = (letters.measure(what)?, glyph.measure("\u{E721}")?);
        self.line.paint(|dc| {
            if self.hint.is_empty() {
                // (Dark on light glass: what is typed is white.)
                fill(dc, Shape { x: 0.0, y: 0.0, w, h, r }, if kit.bar.titled() { Color { A: 200, ..INK } } else { RAISED })?;
            }
            glyph.draw(dc, "\u{E721}", ((left - gw) / 2.0).round(), ((h - gh) / 2.0).round(), f32::MAX)?;
            letters.draw(dc, what, left, ((h - high) / 2.0).round(), w - left - kit.px(14.0))
        })
    }

    /// It says `typed`; its corners are `r` px round.
    pub(super) fn write(&mut self, typed: &str, r: f32, kit: &Kit) -> Result<()> {
        if self.said == typed {
            return Ok(());
        }
        self.paint(typed, r, kit)?;
        let (left, wide) = (kit.px(LETTERS), kit.bar.dim.measure(typed)?.0);
        self.caret.put(Shape { x: left + wide.min(self.size.0 - left - kit.px(14.0)) + kit.px(1.0), ..self.caret.to() })?;
        if typed.is_empty() {
            self.caret.fade(0.0)?;
        } else {
            self.caret.blink()?;
        }
        self.said = typed.to_string();
        Ok(())
    }
}

/// Something said in the middle of `wide` px, its top at `top`.
pub(super) fn told(what: &str, wide: f32, top: f32, kit: &Kit) -> Result<Surface> {
    let label = &kit.bar.dim;
    let (w, h) = label.measure(what)?;
    let line = Surface::new(kit.painter, w as u32, h as u32)?;
    line.paint(|dc| label.draw(dc, what, 0.0, 0.0, f32::MAX))?;
    line.place((wide - w) / 2.0, top - h / 2.0)?;
    Ok(line)
}

/// A window's live picture or, where Windows has none, its icon; or a name.
pub(super) enum Face {
    Live(Box<Thumb>),
    Painted(Surface),
}

impl Face {
    /// Into `page`, over what is there.
    pub(super) fn into(self, page: &Surface) -> Result<Self> {
        let inside = page.visual().Children()?;
        match &self {
            Face::Live(t) => inside.InsertAtTop(t.visual())?,
            Face::Painted(s) => inside.InsertAtTop(s.visual())?,
        }
        Ok(self)
    }

    pub(super) fn appear(&self) -> Result<()> {
        match self {
            Face::Live(t) => t.fade(Some(0.0), 1.0),
            Face::Painted(s) => s.enter(0.0, 0.0),
        }
    }

    pub(super) fn leave(&self) -> Result<()> {
        match self {
            Face::Live(t) => t.fade(None, 0.0),
            Face::Painted(s) => s.leave(),
        }
    }

    /// To that box, on springs.
    pub(super) fn go(&self, at: Shape) -> Result<()> {
        match self {
            // (Its window may have closed this very moment: it leaves in the next.)
            Face::Live(t) => _ = t.go(at),
            Face::Painted(s) => s.slide(at.x + (at.w - s.size().0 as f32) / 2.0, at.y + (at.h - s.size().1 as f32) / 2.0)?,
        }
        Ok(())
    }
}

pub(super) fn shape(c: Cell, r: f32) -> Shape {
    Shape { x: c.x, y: c.y, w: c.w, h: c.h, r }
}

/// Dark words in a light of their own, as on glass with anything behind it.
pub(super) fn lit(dc: &Context, label: &Text, what: &str, (x, y): (f32, f32), room: f32, px: f32) -> Result<()> {
    let light = label.tinted(Color { A: 44, ..WHITE });
    for (dx, dy) in (-2..=2).flat_map(|x| (-2..=2).map(move |y| (x as f32, y as f32))) {
        light.draw(dc, what, x + dx * px, y + dy * px, room)?;
    }
    label.draw(dc, what, x, y, room)
}

/// What it comes from and goes back to: a little smaller, on the same foot. What it holds stands there and is
/// uncovered, not moved.
pub(super) fn small(at: Shape) -> Shape {
    let (w, h) = ((at.w * 0.94).round(), (at.h * 0.94).round());
    Shape { x: at.x + ((at.w - w) / 2.0).round(), y: at.y + at.h - h, w, h, r: at.r }
}

/// An app's icon in a square of `side` px, never bigger than it is; without one, its initial on a plate.
pub fn emblem(dc: &Context, icon: Option<&Icon>, app: &str, (x, y): (f32, f32), side: f32, letter: &Text) -> Result<()> {
    if let Some(p) = icon {
        let k = (side / p.w.max(p.h) as f32).min(1.0);
        let (w, h) = ((p.w as f32 * k).round(), (p.h as f32 * k).round());
        return picture(dc, &p.bgra, (p.w, p.h), (x + ((side - w) / 2.0).round(), y + ((side - h) / 2.0).round()), (w, h));
    }
    fill(dc, Shape { x, y, w: side, h: side, r: (side * 0.28).round() }, Color { A: 60, ..WHITE })?;
    let name = app.rsplit(['\\', '/', '!']).next().unwrap_or(app);
    let initial = name.chars().find(|c| c.is_alphanumeric()).unwrap_or('?').to_uppercase().to_string();
    let (w, h) = letter.measure(&initial)?;
    letter.draw(dc, &initial, x + (side - w) / 2.0, y + (side - h) / 2.0, f32::MAX)
}
