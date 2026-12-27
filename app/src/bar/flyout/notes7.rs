//! What Windows 7's flag opens (docs/WINDOWS7.md, section 3): the list of `notes.rs` on a white sheet in a frame of glass.
//! Here is what is over it, how many there are and the way to be rid of them; and the band at its foot, with the way to
//! Windows' own settings for them.
use super::frame7::{self, BAND, Foot, Hover, INSIDE, LINE, LINK, WORDS};
use super::notes::{Below, Page, SEVEN, SIDE};
use super::*;
use lumbak_compose::{Coat, DOWN};
use lumbak_core::settings::Settings;
use std::any::Any;

const fn ink(rgb: u32) -> Color {
    Color { A: 255, R: (rgb >> 16) as u8, G: (rgb >> 8) as u8, B: rgb as u8 }
}

/// The blue of a title, and of the line around a box that is typed in.
pub const TITLE: Color = ink(0x003399);
pub const TYPED: Color = ink(0x3C7FB1);
/// A button of a notification under the pointer.
pub const PRESS: Coat = Coat { ramp: &[(0.0, ink(0xEAF6FD)), (0.48, ink(0xD9F0FC)), (0.481, ink(0xBEE6FD)), (1.0, ink(0xA7D9F5))], to: DOWN, line: TYPED, inner: Color { A: 0, ..WHITE }, page: None };
/// How big the title is, its middle, and the line under it: from there the list has a little air.
const SAYS: f32 = 16.0;
const MIDDLE: f32 = 32.0;
pub const HEAD: f32 = 57.0;
/// How high the whole of it is: with nothing to say, and at the most.
const LEAST: f32 = 200.0;
const MOST: f32 = 460.0;

/// How long it takes to be as high as what it holds asks for, ms.
pub const GROWS: i64 = 250;

/// What it needs for a list `long` px long, of the `room` there is.
pub fn tall(scale: f32, page: &Page, long: f32, room: f32) -> f32 {
    let px = |v: f32| (v * scale).round();
    (px(page.top) + long + under(scale)).max(px(LEAST)).min(px(MOST)).min(room)
}

/// What is under the list: the band, and the glass.
pub fn under(scale: f32) -> f32 {
    ((INSIDE + BAND) * scale).round()
}

pub struct Flag {
    scale: f32,
    title: Text,
    /// How many there are.
    count: Said<usize>,
    clear: Surface,
    _line: Plate,
    hover: Hover,
    foot: Foot,
}

impl Flag {
    /// In `body`, `wide` x `high` px.
    pub fn new(painter: &Painter, scale: f32, body: &Rise, (wide, high): (f32, f32)) -> Result<Flag> {
        let px = |v: f32| (v * scale).round();
        let hover = Hover::new(painter, scale, body, false)?;
        let clear = words(painter, &Text::plain(painter, px(WORDS), 400, LINK)?, crate::say("Clear all", "Borrar todas"))?;
        clear.place(wide - px(SIDE + SEVEN.pad) - clear.size().0 as f32, px(MIDDLE) - (clear.size().1 as f32 / 2.0).round())?;
        clear.visual().SetOpacity(0.0)?;
        body.hold(clear.visual())?;
        let line = Plate::new(painter, Shape { x: px(INSIDE), y: px(HEAD), w: wide - 2.0 * px(INSIDE), h: px(1.0).max(1.0), r: 0.0 }, LINE)?;
        body.hold(line.visual())?;
        let count = Said { says: usize::MAX, on: Surface::new(painter, 1, 1)? };
        body.hold(count.on.visual())?;
        let foot = Foot::new(painter, scale, body, (wide, high), BAND, &[(crate::say("Manage notifications", "Administrar notificaciones"), "ms-settings:notifications")])?;
        Ok(Flag { scale, title: Text::plain(painter, px(SAYS), 400, TITLE)?, count, clear, _line: line, hover, foot })
    }

    /// Where the words that clear them are.
    fn cleared(&self) -> Shape {
        let (w, h, px) = (self.clear.size().0 as f32, self.clear.size().1 as f32, |v: f32| (v * self.scale).round());
        Shape { x: px(SEVEN.wide) - px(SIDE + SEVEN.pad) - w, y: px(MIDDLE) - (h / 2.0).round(), w, h, r: 0.0 }
    }
}

impl Below for Flag {
    fn high(&self) -> f32 {
        under(self.scale)
    }

    fn takes(&self) -> i64 {
        0
    }

    fn down(&mut self, by: f32) {
        self.foot.down(by);
    }

    fn clears(&self, some: bool, new: bool) -> Result<()> {
        let seen = if some { 1.0 } else { 0.0 };
        if new { self.clear.visual().SetOpacity(seen) } else { self.clear.fade(seen) }
    }

    fn counts(&mut self, painter: &Painter, many: usize, new: bool) -> Result<Option<Surface>> {
        if self.count.says == many {
            return Ok(None);
        }
        let says = match many {
            0 => crate::say("No new notifications", "No hay notificaciones nuevas").to_string(),
            1 => crate::say("1 notification", "1 notificación").to_string(),
            _ => format!("{many} {}", crate::say("notifications", "notificaciones")),
        };
        let (on, px) = (words(painter, &self.title, &says)?, |v: f32| (v * self.scale).round());
        on.place(px(SIDE + SEVEN.pad), px(MIDDLE) - (on.size().1 as f32 / 2.0).round())?;
        let was = self.count.on.visual();
        was.Parent()?.Children()?.InsertAbove(on.visual(), was)?;
        change(&mut self.count, many, on, new).map(Some)
    }

    fn show(&mut self, _: &Painter, _: &Quick, _: &Settings, _: bool) -> Result<Option<Box<dyn Any>>> {
        Ok(None)
    }

    fn seen(&mut self) {}

    fn spots(&self, some: bool) -> Vec<(Shape, Spot)> {
        let (at, side) = (self.cleared(), (6.0 * self.scale).round());
        let mut spots = self.foot.spots.clone();
        spots.extend(some.then_some((Shape { x: at.x - side, y: at.y - side, w: at.w + 2.0 * side, h: at.h + 2.0 * side, r: 0.0 }, Spot::Clear)));
        spots
    }

    fn bar(&self) -> Option<Shape> {
        None
    }

    fn slide(&self, _: f32, _: bool) -> Result<()> {
        Ok(())
    }

    fn point(&mut self, on: Option<(Shape, Spot)>) -> Result<()> {
        let line = match on {
            Some((_, Spot::Clear)) => Some(frame7::underline(self.cleared())),
            Some((at, Spot::Go(_))) => self.foot.under(at),
            _ => None,
        };
        self.hover.mark(None, line)
    }
}
