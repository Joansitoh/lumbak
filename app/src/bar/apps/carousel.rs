//! Pictures to choose one from, in a card: the one there is in the middle with those that come before and after at its sides, its
//! name and what is said of it, a dot for each of them all, and an arrow at each side. The themes of the quick settings are in one,
//! and so are the ready-made arrangements of the Start menu. Whoever has one paints the pictures, and says which is in the middle.
//!
//! The row has no end: after the last comes the first. Only what is seen of it is painted; with another in the middle all of them
//! go on, and those that are the same are not painted again.
use crate::bar::*;
use lumbak_compose::{Context, Piece, Stand, Swing};
use std::any::Any;

/// From a dot to the next; and an arrow's circle, and how far it is from the card's side.
const APART: f32 = 15.0;
const ARROW: f32 = 34.0;
const SIDE: f32 = 9.0;
/// How much is seen of those at the sides.
const FAINT: f32 = 0.36;
/// It goes on by no more than so many at once: those between are not painted for it.
const FAR: i32 = 3;

/// Of the card, px at 100 %: how high it is, a picture, from one to the next, and the tops of the pictures, of the name, of what is
/// said of it and of the dots.
pub(in crate::bar) struct Sizes {
    pub high: f32,
    pub picture: (f32, f32),
    pub step: f32,
    pub top: f32,
    pub name: f32,
    pub said: f32,
    pub dots: f32,
}

/// What it shows now.
pub(in crate::bar) struct Told<'a> {
    pub sizes: &'static Sizes,
    /// How wide the card is, px, and what takes it there if it was of another width: at once, if nothing.
    pub wide: f32,
    pub swing: Option<Swing>,
    /// What each picture is of, and which of those is in the middle.
    pub all: &'a [usize],
    pub now: usize,
    pub words: [&'a str; 2],
    /// All of them are painted again.
    pub anew: bool,
    pub paint: &'a dyn Fn(&Context, usize, Shape) -> Result<()>,
}

/// What of it can be clicked: an arrow, a picture, or a dot, by their place in what it was told.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(in crate::bar) enum On {
    Turn(bool),
    Picture(usize),
    Dot(usize),
}

struct Slot {
    /// How far from the middle it is, and what it is of.
    at: i32,
    of: usize,
    piece: Piece,
}

struct Stage {
    card: Piece,
    ground: Plate,
    /// Holds the pictures.
    holds: Piece,
    arrows: [Piece; 2],
    /// The dots, how many, and the one that is lit.
    dots: Piece,
    many: usize,
    lit: Plate,
    wide: f32,
}

#[derive(Default)]
pub(in crate::bar) struct Carousel {
    stage: Option<Stage>,
    row: Vec<Slot>,
    now: Option<usize>,
    said: Option<(Piece, String)>,
}

/// From one of so many to another the short way round.
fn short(from: usize, to: usize, many: usize) -> i32 {
    let (many, by) = (many as i32, to as i32 - from as i32);
    (by + many / 2).rem_euclid(many) - many / 2
}

/// Where something that takes `of` begins, in the middle of `room`.
fn middle(of: f32, room: f32) -> f32 {
    ((room - of) / 2.0).round()
}

/// Which show, from the one in the middle: as many at each side as there is room for a part of, and none twice.
fn seen(many: usize, reach: i32) -> std::ops::RangeInclusive<i32> {
    let many = many as i32;
    -reach.min(many / 2)..=reach.min((many - 1) / 2)
}

impl Carousel {
    /// Where its card stands, once there is one.
    pub fn card(&self) -> Option<&Piece> {
        self.stage.as_ref().map(|stage| &stage.card)
    }

    /// How many are painted.
    #[cfg(test)]
    pub fn painted(&self) -> usize {
        self.row.len()
    }
}

/// That piece goes there, or is there at once.
fn to(piece: &Piece, x: f32, y: f32, swing: Option<Swing>) -> Result<()> {
    match swing {
        Some(swing) => piece.go(x, -y, swing),
        None => piece.hold(x, -y),
    }
}

impl Bar {
    /// The card, before there is any picture on it.
    fn carousel_stage(&self, painter: &Painter, stand: &Stand, (wide, high): (f32, f32), ground: Shape, places: [Shape; 2], lit: Shape) -> Result<Stage> {
        let px = |v: f32| self.px(v);
        let card = stand.piece(wide as u32, high as u32)?;
        card.surface.cut()?; // (nothing in it goes past its sides)
        let under = Plate::new(painter, ground, Color { A: 17, ..WHITE })?;
        card.surface.visual().Children()?.InsertAtBottom(under.visual())?;
        let holds = stand.within(&card, 1, 1)?;
        let sign = |what: &str, pen: &Text, side: f32, tint: Color| -> Result<Piece> {
            let piece = stand.within(&card, side as u32, side as u32)?;
            piece.surface.paint(|dc| {
                let (gw, gh) = pen.measure(what)?;
                fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: side / 2.0 }, tint)?;
                pen.draw(dc, what, middle(gw, side), middle(gh, side), f32::MAX)
            })?;
            Ok(piece)
        };
        let dark = Color { A: 225, R: 46, G: 48, B: 56 };
        let arrows = [sign("\u{E76B}", &self.glyph, px(ARROW), dark)?, sign("\u{E76C}", &self.glyph, px(ARROW), dark)?];
        for (piece, at) in arrows.iter().zip(places) {
            piece.put(at.x, -at.y)?;
        }
        let dots = stand.within(&card, 1, 1)?;
        let lit = Plate::new(painter, lit, WHITE)?;
        card.surface.visual().Children()?.InsertAtTop(lit.visual())?;
        Ok(Stage { card, ground: under, holds, arrows, dots, many: 0, lit, wide })
    }

    /// Its name, and what is said of it, come from the side the pictures do, `way`. (`first`: at once; `other`: the card has another width.)
    fn carousel_names(&self, stand: &Stand, one: &mut Carousel, told: &Told, (way, first, other): (f32, bool, bool), gone: &mut Vec<Box<dyn Any>>) -> Result<()> {
        let Told { sizes, wide, swing, .. } = *told;
        let (px, Some(stage)) = (|v: f32| self.px(v), &one.stage) else { return Ok(()) };
        let [name, about] = told.words;
        let room = wide - px(20.0);
        if one.said.as_ref().is_none_or(|(_, was)| was != name) {
            let sizes_of = [(&self.title, name, 0.0), (&self.dim, about, px(sizes.said - sizes.name))].map(|(pen, what, y)| pen.measure(what).map(|size| (pen, what, y, size.0.min(room))));
            let lines = sizes_of.into_iter().collect::<Result<Vec<_>>>()?;
            let long = lines.iter().fold(1.0f32, |long, line| long.max(line.3.ceil()));
            let (aside, piece) = (px(18.0) * way, stand.within(&stage.card, long as u32, px(sizes.dots - sizes.name) as u32)?);
            piece.surface.paint(|dc| lines.iter().try_for_each(|(pen, what, y, wide)| pen.draw(dc, what, middle(*wide, long), *y, room)))?;
            piece.put(middle(long, wide), -px(sizes.name))?;
            if !first {
                piece.surface.enter_after(60, aside, 0.0)?;
            }
            if let Some((old, _)) = one.said.replace((piece, name.to_string())) {
                old.surface.exit(-aside, 0.0)?;
                gone.push(Box::new(old));
            }
        } else if let Some((piece, _)) = one.said.as_ref().filter(|_| other) {
            to(piece, middle(piece.surface.size().0 as f32, wide), px(sizes.name), swing)?;
        }
        Ok(())
    }

    /// It says that. What can be clicked in it, from the card's top left corner, what is over the rest first; what is on its way out is
    /// put in `gone`. The first time there is a card that nobody has put in its place ([`Carousel::card`]), and only then is `painter` needed.
    pub(in crate::bar) fn tell_carousel(&self, painter: Option<&Painter>, stand: &Stand, one: &mut Carousel, told: &Told, gone: &mut Vec<Box<dyn Any>>) -> Result<Vec<(Shape, On)>> {
        let Told { sizes, wide, swing, all, now, .. } = *told;
        let px = |v: f32| self.px(v);
        let ((w, h), high, first) = ((px(sizes.picture.0), px(sizes.picture.1)), px(sizes.high), one.stage.is_none());
        // (Closer, if there are many and it is narrow.)
        let (dot, apart) = (px(5.0), px(APART).min(((wide - px(20.0)) / all.len() as f32).floor()));
        let from = middle(apart * all.len() as f32, wide);
        let lit_at = |n: usize| Shape { x: from + apart * n as f32 + middle((3.0 * dot).min(apart), apart), y: px(sizes.dots) + middle(dot, apart), w: (3.0 * dot).min(apart), h: dot, r: dot / 2.0 };
        let arrow = |right: bool| Shape { x: if right { wide - px(SIDE + ARROW) } else { px(SIDE) }, y: px(sizes.top) + middle(px(ARROW), h), w: px(ARROW), h: px(ARROW), r: px(ARROW) / 2.0 };
        let ground = Shape { x: 0.0, y: 0.0, w: wide, h: high, r: self.round(18.0) };

        if let Some(painter) = painter.filter(|_| first) {
            one.stage = Some(self.carousel_stage(painter, stand, (wide, high), ground, [arrow(false), arrow(true)], lit_at(now))?);
        }
        let Some(stage) = &mut one.stage else { return Ok(Vec::new()) };
        let was = std::mem::replace(&mut stage.wide, wide);
        if was != wide {
            stage.card.surface.resize(wide as u32, high as u32)?;
            match swing {
                Some(swing) => stage.ground.go_as(ground, swing)?,
                None => stage.ground.put(ground)?,
            }
            for (piece, right) in stage.arrows.iter().zip([false, true]) {
                to(piece, arrow(right).x, arrow(right).y, swing)?;
            }
        }
        if stage.many != all.len() {
            // (One more or less: the row of them is another, through the one there was.)
            let dots = stand.within(&stage.card, (apart * all.len() as f32) as u32, apart as u32)?;
            dots.surface.paint(|dc| (0..all.len()).try_for_each(|n| fill(dc, Shape { x: apart * n as f32 + middle(dot, apart), y: middle(dot, apart), w: dot, h: dot, r: dot / 2.0 }, Color { A: 70, ..WHITE })))?;
            dots.put(from, -px(sizes.dots))?;
            if stage.many > 0 {
                dots.surface.enter(0.0, 0.0)?;
            }
            let old = std::mem::replace(&mut stage.dots, dots);
            old.surface.leave()?;
            gone.push(Box::new(old));
            stage.many = all.len();
            // (The lit one is over them.)
            let on = stage.card.surface.visual().Children()?;
            on.Remove(stage.lit.visual())?;
            on.InsertAtTop(stage.lit.visual())?;
        } else {
            to(&stage.dots, from, px(sizes.dots), swing)?;
        }
        if was != wide && swing.is_none() { stage.lit.put(lit_at(now))? } else { stage.lit.go(lit_at(now))? }

        // The pictures: the row goes on to the one there is now, and those that come had been waiting further on.
        let by = one.now.and_then(|was| all.iter().position(|of| *of == was)).map_or(0, |was| short(was, now, all.len()).clamp(-FAR, FAR));
        one.now = Some(all[now]);
        let place = |at: i32| middle(w, wide) + (px(sizes.step) * at as f32).round();
        let ride = if was != wide { swing } else { Some(Swing::alone()) };
        let reach = ((wide - w) / 2.0 / px(sizes.step)).ceil() as i32;
        let of = |at: i32| (now as i32 + at).rem_euclid(all.len() as i32) as usize;
        let mut old = std::mem::take(&mut one.row);
        for at in seen(all.len(), reach) {
            let opacity = if at == 0 { 1.0 } else { FAINT };
            let drawn = |piece: &Piece| piece.surface.paint(|dc| (told.paint)(dc, all[of(at)], Shape { x: 0.0, y: 0.0, w, h, r: 0.0 }));
            // (One that goes round to the other end is another; and with others in the row, each may move up by one.)
            let same = old.iter().position(|slot| slot.of == all[of(at)] && (slot.at - by == at || by == 0 && (slot.at - at).abs() == 1));
            let slot = if let Some(i) = same {
                let mut slot = old.swap_remove(i);
                if told.anew {
                    drawn(&slot.piece)?;
                }
                slot.at = at;
                to(&slot.piece, place(at), px(sizes.top), ride)?;
                slot.piece.surface.fade(opacity)?;
                slot
            } else {
                let piece = stand.within(&stage.holds, w as u32, h as u32)?;
                drawn(&piece)?;
                piece.put(place(at + if first { 0 } else { by }), -px(sizes.top))?;
                piece.surface.visual().SetOpacity(if first { opacity } else { 0.0 })?;
                if !first {
                    piece.go(place(at), -px(sizes.top), Swing::alone())?;
                    piece.surface.fade(opacity)?;
                }
                Slot { at, of: all[of(at)], piece }
            };
            one.row.push(slot);
        }
        for slot in old {
            slot.piece.go(place(slot.at - by), -px(sizes.top), Swing::alone())?;
            slot.piece.surface.fade(0.0)?;
            gone.push(Box::new(slot));
        }

        self.carousel_names(stand, one, told, (by.signum() as f32, first, was != wide), gone)?;

        // (A dot before the picture it is of: with both the same click, it is the dot that is lit.)
        let mut spots: Vec<(Shape, On)> = [false, true].map(|right| (arrow(right), On::Turn(right))).into();
        spots.extend((0..all.len()).map(|n| (Shape { x: from + apart * n as f32, y: px(sizes.dots), w: apart, h: apart, r: apart / 2.0 }, On::Dot(n))));
        spots.extend(one.row.iter().filter_map(|slot| {
            let (left, right) = (place(slot.at).max(0.0), (place(slot.at) + w).min(wide));
            (right > left).then_some((Shape { x: left, y: px(sizes.top), w: right - left, h, r: self.round(16.0) }, On::Picture(of(slot.at))))
        }));
        Ok(spots)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_short_way_round() {
        assert_eq!([(0, 1), (0, 14), (14, 0), (3, 3), (0, 7), (2, 12)].map(|(from, to)| short(from, to, 15)), [1, -1, 1, 0, 7, -5]);
    }

    /// None is seen twice however few there are, and the next one is always among them.
    #[test]
    fn few_are_not_repeated() {
        assert_eq!([1, 2, 3, 4, 5, 17].map(|many| seen(many, 2)), [0..=0, -1..=0, -1..=1, -2..=1, -2..=2, -2..=2]);
        for many in 2..9usize {
            assert!((0..many).all(|now| seen(many, 9).contains(&short(now, (now + 1) % many, many))));
        }
    }
}
