//! Our look Base: what the islands have, on one bar of the same glass as long as its edge of the screen and flush against
//! it. There is a single sheet of glass, the ground, and the pills are boxes over it that hold what they always do
//! ([`Glass::bare`]). Under the one the pointer is on there is a light: one plate, that goes from part to part.
//!
//! A part has no glass of its own to grow into its panel, so that is another one, as on a flat bar (`Bar::turn_boards`):
//! it comes out of the part, which stays where it was. Where the parts go is `lumbak_core::order`'s.
use crate::bar::*;
use std::cell::Cell;

/// How high it is.
pub(in crate::bar) const HEIGHT: f32 = 40.0;
/// How far the ground goes past the screen's edge and past the two ends of that: its line and the curve of the liquid look
/// are only seen on its inner side.
const PAST: f32 = 24.0;
/// The light, with the button down; and how much of it there is with it up (and, of the light under an app, down).
const WASH: Color = Color { A: 44, ..WHITE };
const RESTING: f32 = 0.68;
/// From the sides of a part to its light, along the bar and across it.
const INSET: (f32, f32) = (2.0, 4.0);

pub(in crate::bar) struct Base {
    pub ground: Glass,
    wash: Plate,
    /// The part under the pointer, and whether the button is down.
    on: Option<Part>,
    down: bool,
    /// The one the button last went down on, with the pointer still there; and the one the main pill's panel comes out of,
    /// which is that if it is the clock.
    pressed: Option<Part>,
    home: Part,
    /// What the light is under, and whether it is pressed.
    pub(in crate::bar) lit: Cell<Option<(Part, bool)>>,
}

impl Base {
    /// Under the edge of the screen: it comes up from there. (`lined`: with a line of light where it ends.)
    pub fn new(engine: &Engine, painter: &Painter, screen: &Screen, lined: bool) -> Result<Base> {
        let px = |v: f32| (v * screen.scale).round();
        let below = screen.turn(Shape { x: -px(PAST), y: screen.deep() + px(8.0), w: screen.long() + 2.0 * px(PAST), h: px(standing::high(None, true, screen.edge.stands()) + PAST), r: 0.0 });
        let ground = Glass::new(engine, screen, below, TINT)?.steady();
        let ground = if lined { ground } else { ground.unlined()? };
        let wash = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, WASH)?.hidden()?;
        ground.hold(wash.visual())?;
        Ok(Base { ground, wash, on: None, down: false, pressed: None, home: Part::Pill, lit: Cell::new(None) })
    }
}

impl Bar {
    /// Its panels are glasses of their own, and not a pill that has grown.
    pub(in crate::bar) fn apart(&self) -> bool {
        self.flat() || self.base.is_some()
    }

    /// The part a panel is of.
    pub(in crate::bar) fn part_of(&self, panel: Panel) -> Part {
        match panel {
            Panel::Quick => Part::Status,
            Panel::Month => if self.joined() { Part::Status } else { Part::Clock },
            Panel::Widget(widget) => widget.part(),
            _ => self.base.as_ref().map_or(Part::Pill, |b| b.home),
        }
    }

    /// That panel is about to open: over the clock, if that is what was clicked, for it may be far from the pill.
    pub(in crate::bar) fn comes_from(&mut self, panel: Panel) -> Result<()> {
        let menu = self.is_menu();
        if let Some(b) = &mut self.base {
            let from = b.pressed.take();
            if panel == Panel::Home {
                b.home = match from {
                    Some(Part::Clock) => Part::Clock,
                    // (The menu bar has our mark for it, and its pill only while that says something.)
                    from if menu && from != Some(Part::Pill) => Part::Apps,
                    _ => Part::Pill,
                };
            }
        }
        if panel == Panel::Home { self.settle_home() } else { Ok(()) }
    }

    /// The ground goes to its place, and the light stays under its part: the one in the hand, the one under the pointer, or
    /// the one whose panel is open.
    pub(in crate::bar) fn lay_base(&self) -> Result<()> {
        let Some(b) = &self.base else { return Ok(()) };
        // (A trial's floats, and has its foot in sight.)
        let (at, past) = (self.screen.lay(self.ground()), self.px(PAST));
        let ground = self.screen.turn(Shape { x: -past, w: at.w + 2.0 * past, h: at.h + if self.lift > 0.0 { 1.0 } else { past }, r: 0.0, ..at });
        b.ground.go(ground)?;

        // (Off the row it has a glass of its own.)
        let hand = self.held_part().filter(|part| !self.is_free(*part));
        let lit = hand.map(|part| (part, true)).or(b.on.map(|part| (part, b.down))).or(self.board().map(|panel| (self.part_of(panel), false)));
        let was = b.lit.replace(lit);
        if let Some((part, _)) = lit {
            // (In a menu bar, the word of a menu.)
            let place = self.word_over().filter(|_| part == Part::Apps).or_else(|| self.seek_over().filter(|_| part == Part::Status)).unwrap_or(self.shapes()[part as usize]);
            let (at, (x, y)) = (self.lifted(part as usize, place).unwrap_or(place), self.pair((self.px(INSET.0), self.px(INSET.1))));
            let at = Shape { x: at.x - ground.x + x, y: at.y - ground.y + y, w: at.w - 2.0 * x, h: at.h - 2.0 * y, r: self.corner(self.px(16.0)) };
            // (Out, it appears there; in the hand it goes with the pointer.)
            if was.is_some() && hand.is_none() { b.wash.go(at)? } else { b.wash.put(at)? }
        }
        let bright = |lit: Option<(Part, bool)>| lit.map_or(0.0, |(_, down)| if down { 1.0 } else { RESTING });
        if bright(lit) != bright(was) { b.wash.fade(bright(lit)) } else { Ok(()) }
    }

    /// The pointer is there, or gone. (The apps have a light of their own.)
    pub(in crate::bar) fn point_base(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        let word = at.and_then(|(x, y)| self.word_at(x, y));
        let on = at.and_then(|(x, y)| self.part_at(x, y)).filter(|part| *part != Part::Apps || self.is_menu());
        let on = on.filter(|part| *part != Part::Apps || word.is_some());
        let seek = at.is_some_and(|(x, y)| self.on_seek(x, y));
        let other = self.word_lit(word) | self.seek_lit(seek);
        let Some(b) = self.base.as_mut().filter(|b| b.on != on || other) else { return Ok(()) };
        (b.on, b.pressed) = (on, None);
        self.lay_base()
    }

    /// The button went down, or came up: what is lit under the pointer is brighter while it is down, or an app's less.
    pub(in crate::bar) fn press_base(&mut self, down: bool) -> Result<()> {
        let Some(b) = self.base.as_mut().filter(|b| b.down != down) else { return Ok(()) };
        b.down = down;
        if down {
            b.pressed = b.on;
        }
        if self.hot.is_some() {
            self.light.fade(if down { RESTING } else { 1.0 })?;
        }
        self.lay_base()
    }
}

#[cfg(test)]
mod tests;
