//! The accent, as the compositor has it. A shape made of it doesn't get the colour but the one brush there is of it, so
//! that when it changes a few brushes are told and all that is on screen follows, in one short change, with nobody going
//! through what there is.
use crate::Painter;
use std::cell::{Cell, RefCell};
use windows::UI::Color;
use windows::UI::Composition::CompositionColorBrush;
use windows::core::{Interface, Result};

/// Which of the accent's shades.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accent {
    /// The one of the islands and all that is ours.
    Own,
    /// A flat bar's: of what is filled, and of lines on the dark.
    Filled,
    Light,
}

/// What a shape is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tint {
    Is(Color),
    /// A shade of the accent, whatever it is then, and how much of it there is.
    Live(Accent, u8),
}

impl From<Color> for Tint {
    fn from(colour: Color) -> Self {
        Tint::Is(colour)
    }
}

#[derive(Default)]
pub(crate) struct Live {
    /// In the order of [`Accent`].
    pub(crate) now: Cell<[Color; 3]>,
    /// The few there are: made when first asked for, and kept.
    brushes: RefCell<Vec<(Accent, u8, CompositionColorBrush)>>,
}

impl Painter {
    /// The accent's shades are these now: whatever was made of one goes to it.
    pub fn recolour(&self, to: [Color; 3]) -> Result<()> {
        let was = self.live.now.replace(to);
        for (accent, part, brush) in &*self.live.brushes.borrow() {
            let n = *accent as usize;
            if was[n] != to[n] {
                crate::glass::recolour(&self.comp, &brush.cast()?, Color { A: *part, ..to[n] })?;
            }
        }
        Ok(())
    }

    pub(crate) fn brush(&self, tint: Tint) -> Result<CompositionColorBrush> {
        let (accent, part) = match tint {
            Tint::Is(colour) => return self.comp.CreateColorBrushWithColor(colour),
            Tint::Live(accent, part) => (accent, part),
        };
        let mut brushes = self.live.brushes.borrow_mut();
        if let Some((_, _, brush)) = brushes.iter().find(|(a, p, _)| (*a, *p) == (accent, part)) {
            return Ok(brush.clone());
        }
        let brush = self.comp.CreateColorBrushWithColor(Color { A: part, ..self.live.now.get()[accent as usize] })?;
        brushes.push((accent, part, brush.clone()));
        Ok(brush)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, Plate, Shape};

    const fn grey(v: u8) -> Color {
        Color { A: 255, R: v, G: v, B: v }
    }

    /// One brush for each shade and strength; those of a shade that stays are left alone, and one made later is right.
    #[test]
    fn what_is_of_the_accent_shares_its_brush() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        painter.recolour([grey(1), grey(2), grey(3)])?;
        let at = Shape { x: 0.0, y: 0.0, w: 9.0, h: 9.0, r: 2.0 };
        for tint in [Tint::Live(Accent::Own, 255), Tint::Live(Accent::Own, 255), Tint::Live(Accent::Own, 96), grey(7).into()] {
            let plate = Plate::new(&painter, at, tint)?;
            // (Another of a plate is of the accent as much as it is, or has a brush of its own.)
            assert_eq!(plate.another(at)?.shares(&plate), matches!(tint, Tint::Live(..)));
        }
        assert_eq!(painter.live.brushes.borrow().len(), 2);
        assert_eq!(painter.brush(Tint::Live(Accent::Own, 96))?.Color()?, Color { A: 96, ..grey(1) });
        painter.recolour([grey(1), grey(5), grey(3)])?;
        assert_eq!(painter.brush(Tint::Live(Accent::Filled, 255))?.Color()?, grey(5));
        assert_eq!(painter.brush(Tint::Live(Accent::Light, 255))?.Color()?, grey(3));
        Ok(())
    }
}
