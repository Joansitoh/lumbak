//! What the subviews that ask for something are made of, the mail's and the passwords': cards that grow with what is on them, words in
//! as many lines as they take, a row that goes somewhere, a button, and a line to write in, where a password is a dot for each letter.
use super::*;
use super::vault::SEED;
use crate::bar::start::written;
use lumbak_core::field::Field;
use std::hash::BuildHasher;

/// A card's corners, and from its side to what is in it; a box to write in, and a button; what the circles are painted in (white is read
/// on all of them); and the sign of what went wrong.
pub(super) const CORNER: f32 = 18.0;
pub(super) const IN: f32 = 16.0;
pub(super) const WRITES: f32 = 40.0;
pub(super) const PRESSED: f32 = 36.0;
pub(super) const HUES: [[u8; 3]; 8] = [[128, 84, 208], [38, 104, 208], [192, 80, 40], [36, 126, 76], [178, 60, 132], [10, 124, 136], [148, 102, 16], [86, 102, 138]];
pub(super) const WARNS: &str = "\u{E7BA}";

/// What changes in a line to write in.
pub struct Line {
    /// Behind it all, where the box may grow. (Else it is painted.)
    base: Option<Plate>,
    /// While it has the keyboard.
    lit: Plate,
    pub(super) words: Surface,
    pub(super) caret: Plate,
    /// What is on it, as it is seen: of a password, its dots.
    pub(super) drawn: Option<(String, usize, std::ops::Range<usize>)>,
    open: bool,
}

impl Line {
    /// One whose box is a plate.
    pub(super) fn on(base: Plate, lit: Plate, words: Surface, caret: Plate) -> Line {
        Line { base: Some(base), lit, words, caret, drawn: None, open: false }
    }

    /// What is on it from now on. True: it was something else, and is to be written.
    pub(super) fn says(&mut self, now: (String, usize, std::ops::Range<usize>)) -> bool {
        let other = self.drawn.as_ref() != Some(&now);
        self.drawn = Some(now);
        other
    }

    /// It is so big, with its words so wide.
    pub(super) fn grows(&self, own: Shape, room: f32) -> Result<()> {
        [self.base.as_ref(), Some(&self.lit)].into_iter().flatten().filter(|plate| plate.to() != own).try_for_each(|plate| plate.go(own))?;
        self.words.resize(room as u32, own.h as u32)
    }

    /// Its words are there already, and the box comes round them.
    pub(super) fn comes(&self) -> Result<()> {
        let Some(base) = &self.base else { return Ok(()) };
        base.visual().SetOpacity(0.0)?;
        base.fade(1.0)
    }

    /// It has the keyboard or not. (Said again, the caret begins again: it stays lit while one types.)
    pub(super) fn opens(&mut self, open: bool, other: bool) -> Result<()> {
        if open != self.open {
            self.lit.fade(if open { 1.0 } else { 0.0 })?;
        }
        if open && (other || !self.open) {
            self.caret.blink()?;
        } else if !open && self.open {
            self.caret.fade(0.0)?;
        }
        self.open = open;
        Ok(())
    }
}

impl Bar {
    /// Where what is under the head starts, and how wide it is; and so inside a card.
    pub(super) fn form_room(&self) -> (f32, f32) {
        (self.px(EDGE), self.px(WIDE) - 2.0 * self.px(EDGE))
    }

    pub(super) fn form_inside(&self) -> (f32, f32) {
        let (x, w) = self.form_room();
        (x + self.px(IN), w - 2.0 * self.px(IN))
    }

    /// How round a corner is, square on a flat bar.
    pub(super) fn form_round(&self, r: f32) -> f32 {
        if self.flat() { 0.0 } else { self.px(r) }
    }

    /// A card, under what is on it, from `y` to `end`: once there it goes to another size on its spring. Where the next thing goes.
    pub(super) fn form_card(&self, painter: &Painter, laying: &mut Laying, key: Key, (y, end): (f32, f32)) -> Result<f32> {
        let (x, w) = self.form_room();
        let own = Shape { x: 0.0, y: 0.0, w, h: end - y, r: self.form_round(CORNER) };
        let under = laying.stand.visual().Children()?;
        let part = laying.piece(key, Shape { x, y, w: 1.0, h: 1.0, r: 0.0 }, |_| Ok(()))?;
        if let Inside::Dots(plate) = &part.inside {
            plate.go(own)?;
        } else {
            let (plate, visual) = (Plate::new(painter, own, self.raised())?, part.piece.surface.visual());
            if y == 0.0 {
                self.light_in(&plate)?;
            }
            visual.Children()?.InsertAtTop(plate.visual())?;
            under.Remove(visual)?;
            under.InsertAtBottom(visual)?;
            part.inside = Inside::Dots(plate);
        }
        Ok(end + self.px(GAP))
    }

    /// Some words from `y` down, in as many lines as they take. Where they end.
    pub(super) fn form_says(&self, laying: &mut Laying, key: Key, (x, y, w): (f32, f32, f32), text: &str, pen: &Text) -> Result<f32> {
        let high = pen.high(text, w, 8)?;
        laying.piece(key, Shape { x, y, w, h: high, r: 0.0 }, |dc| pen.write(dc, text, (0.0, 0.0), w, 8))?;
        Ok(y + high)
    }

    /// The same of something that went wrong, with its sign.
    pub(super) fn form_warns(&self, laying: &mut Laying, key: Key, (x, y, w): (f32, f32, f32), text: &str) -> Result<f32> {
        let (left, pen) = (self.px(26.0), self.dim.tinted(Color { A: 235, ..WHITE }));
        let high = pen.high(text, w - left, 8)?;
        laying.piece(key, Shape { x, y, w, h: high.max(self.px(18.0)), r: 0.0 }, |dc| {
            self.glyph.draw(dc, WARNS, 0.0, 0.0, f32::MAX)?;
            pen.write(dc, text, (left, 0.0), w - left, 8)
        })?;
        Ok(y + high.max(self.px(18.0)))
    }

    /// A card that goes somewhere else in the subview, with its sign.
    pub(super) fn form_goes(&self, laying: &mut Laying, key: Key, y: f32, (sign, text): (&str, &str), spot: Spot) -> Result<f32> {
        let (x, w) = self.form_room();
        let at = Shape { x, y, w, h: self.px(ROW), r: self.form_round(CORNER) };
        laying.spots.push((at, spot));
        laying.piece(key, at, |dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
            let ((sw, sh), (_, h), (iw, ih), mark) = (self.glyph.measure(sign)?, self.face.measure(text)?, self.quick.style.mark.measure(INTO)?, &self.quick.style.mark);
            self.glyph.draw(dc, sign, (self.px(24.0) - sw / 2.0).round(), ((at.h - sh) / 2.0).round(), f32::MAX)?;
            self.face.draw(dc, text, self.px(42.0), ((at.h - h) / 2.0).round(), w - self.px(42.0 + 30.0))?;
            mark.draw(dc, INTO, w - self.px(IN) - iw, ((at.h - ih) / 2.0).round(), f32::MAX)
        })?;
        Ok(y + at.h)
    }

    /// How what is bigger than the rest is written, where the bar has nothing of that size.
    pub(super) fn form_pen(&self, painter: &Painter, size: f32) -> Result<Text> {
        if self.flat() { Text::plain(painter, self.px(size), 600, WHITE) } else { Text::new(painter, self.px(size), 600, WHITE) }
    }

    /// A letter in a circle of its own colour.
    pub(super) fn form_circle(&self, dc: &Context, at: Shape, (letter, hue): (&str, usize), pen: &Text) -> Result<()> {
        let ([red, green, blue], (w, h)) = (HUES[hue], pen.measure(letter)?);
        fill(dc, at, Color { A: 255, R: red, G: green, B: blue })?;
        pen.draw(dc, letter, at.x + ((at.w - w) / 2.0).round(), at.y + ((at.h - h) / 2.0).round(), f32::MAX)
    }

    /// A button so wide; `lit`, in the accent.
    pub(super) fn form_button(&self, painter: &Painter, laying: &mut Laying, key: Key, (x, y, w): (f32, f32, f32), (text, lit): (&str, bool), spot: Option<Spot>) -> Result<f32> {
        let at = Shape { x, y, w, h: self.px(PRESSED), r: self.form_round(12.0) };
        laying.spots.extend(spot.map(|spot| (at, spot)));
        let pen = if lit { self.face.tinted(accent::ink(self.accent(false), accent::WORDS)) } else { self.face.clone() };
        let own = Shape { x: 0.0, y: 0.0, ..at };
        let words = |dc: &Context| {
            let (tw, th) = pen.measure(text)?;
            pen.draw(dc, text, ((w - tw.min(w)) / 2.0).round(), ((at.h - th) / 2.0).round(), w)
        };
        let part = laying.piece(key, at, |dc| if lit { Ok(()) } else { fill(dc, own, RAISED).and_then(|()| words(dc)) })?;
        if part.new && lit {
            // (The plate follows the accent by itself, and the words go over it.)
            let (plate, over) = (Plate::new(painter, own, self.lit(false))?, Surface::new(painter, at.w as u32, at.h as u32)?);
            over.paint(words)?;
            let inside = part.piece.surface.visual().Children()?;
            inside.InsertAtTop(plate.visual())?;
            inside.InsertAtTop(over.visual())?;
            part.inside = Inside::Button { _lit: plate, _words: over };
        }
        Ok(y + at.h)
    }

    /// A switch, in the middle of something so `high`.
    pub(super) fn form_switch(&self, painter: &Painter, laying: &mut Laying, (key, spot): (Key, Spot), (x, y, high): (f32, f32, f32), on: bool) -> Result<()> {
        let (w, h, scale) = (self.px(SWITCH.0), self.px(SWITCH.1), self.screen.scale);
        let track = Shape { x: 0.0, y: ((high - h) / 2.0).round(), w, h, r: h / 2.0 };
        laying.spots.push((Shape { x, y: y + track.y, ..track }, spot));
        let part = laying.piece(key, Shape { x, y, w, h: high, r: 0.0 }, |dc| fill(dc, track, Color { A: 36, ..WHITE }))?;
        match &mut part.inside {
            Inside::Switch(lit, one, was) if *was != on => {
                lit.fade(if on { 1.0 } else { 0.0 })?;
                one.go(knob(track, on, scale))?;
                *was = on;
            }
            Inside::Switch(..) => {}
            inside => {
                let (lit, one) = (Plate::new(painter, track, self.lit(false))?, Plate::new(painter, knob(track, on, scale), WHITE)?);
                lit.visual().SetOpacity(if on { 1.0 } else { 0.0 })?;
                edge_knob(&one, scale)?;
                let over = part.piece.surface.visual().Children()?;
                over.InsertAtTop(lit.visual())?;
                over.InsertAtTop(one.visual())?;
                *inside = Inside::Switch(lit, one, on);
            }
        }
        Ok(())
    }

    /// A line to write in, with its sign, and what is written in it: of a password, a dot for each letter. `open`: it has the keyboard.
    pub(super) fn form_line(&self, painter: &Painter, laying: &mut Laying, (key, spot): (Key, Spot), (x, y, w): (f32, f32, f32), (sign, hint): (&str, &str), (field, open): (&Field, bool)) -> Result<f32> {
        let (px, r) = (|v: f32| self.px(v), self.form_round(12.0));
        let (at, left) = (Shape { x, y, w, h: px(WRITES), r }, px(40.0));
        laying.spots.push((at, spot));
        let part = laying.piece(key, at, |dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
            let (gw, gh) = self.glyph.measure(sign)?;
            self.glyph.draw(dc, sign, (px(20.0) - gw / 2.0).round(), ((at.h - gh) / 2.0).round(), f32::MAX)
        })?;
        if part.new {
            let lit = Plate::new(painter, Shape { x: 0.0, y: 0.0, ..at }, Color { A: 14, ..WHITE })?.hidden()?;
            lit.edge_of(painter, px(1.5), self.lit(false))?;
            let words = Surface::new(painter, (w - left - px(12.0)) as u32, at.h as u32)?;
            words.place(left, 0.0)?;
            let caret = Plate::new(painter, Shape { x: 0.0, y: ((at.h - px(18.0)) / 2.0).round(), w: px(2.0), h: px(18.0), r: px(1.0) }, self.lit(false))?.hidden()?;
            words.visual().Children()?.InsertAtTop(caret.visual())?;
            let inside = part.piece.surface.visual().Children()?;
            inside.InsertAtTop(lit.visual())?;
            inside.InsertAtTop(words.visual())?;
            part.inside = Inside::Line(Line { base: None, lit, words, caret, drawn: None, open: false });
        }
        let Inside::Line(line) = &mut part.inside else { return Ok(y + at.h) };
        let masked = (field.is_secret() && !field.is_kept()).then(|| field.masked());
        let seen = masked.as_ref().unwrap_or(field);
        // (Of what is kept, only which text it is.)
        let text = if field.is_kept() { SEED.hash_one(seen.text()).to_string() } else { seen.text().to_string() };
        let other = line.says((text, seen.caret(), seen.selection()));
        if other {
            written(&line.words, &line.caret, &self.face, seen, hint, self.screen.scale)?;
            field.rolled.set(seen.rolled.get());
        }
        line.opens(open, other)?;
        Ok(y + at.h)
    }
}
