//! The volume as Windows 10 has it: where the sound goes, and under that the speaker (which mutes), a slider and its
//! number. With more than one output an arrow unfolds them over it (under it, from a bar at the top: the slider is always
//! next to the bar), and choosing one folds them away.
//!
//! As in v2's quick settings what changes with use is moved, not painted: the slider is plates and its number [`Digits`].
use super::*;

// Measured in a real one's picture (its bar, 40, is 47 px there): the name's middle and the slider's over the foot, the
// middle of the speaker, where the slider goes from and to, and where the number ends.
const WIDE: f32 = 360.0;
const HIGH: f32 = 100.0;
const NAME: f32 = 78.0;
const SLIDER: f32 = 31.0;
const LEFT: f32 = 12.0;
const SPEAKER: f32 = 34.0;
const LINE: (f32, f32) = (65.0, 299.0);
const NUMBER: f32 = 341.0;
/// From the side to the arrow's middle; an output's row, over them all, and as many as there is room for.
const ARROW: f32 = 26.0;
const ROW: f32 = 36.0;
const AIR: f32 = 8.0;
const MOST: usize = 6;

const LIT: Color = Color { A: 26, ..WHITE };

pub(super) struct Volume {
    scale: f32,
    /// It comes down from a bar at the top.
    hangs: bool,
    word: Text,
    sign: Text,
    /// Where the sound goes: its id and its name.
    name: Said<(String, String)>,
    speaker: Said<char>,
    arrow: Surface,
    slider: Slider,
    count: Digits,
    outputs: Vec<Said<(String, String)>>,
    /// Behind the output the sound goes to.
    mark: Plate,
    light: Light,
    unfolded: bool,
    spots: Vec<(Shape, Spot)>,
}

impl Volume {
    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// The whole of it, folded or not.
    fn tall(&self) -> f32 {
        tall(self.scale)
    }

    /// The foot of the part with the slider: of all of it, or the outputs are under that.
    fn foot(&self) -> f32 {
        if self.hangs { self.px(HIGH) } else { self.tall() }
    }

    fn new(painter: &Painter, scale: f32, accent: Tint, body: &Rise) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let nowhere = Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 };
        let (sign, small) = (Text::plain_glyphs(painter, px(24.0), WHITE)?, Text::plain_glyphs(painter, px(12.0), WHITE)?);
        let mark = Plate::new(painter, nowhere, accent)?.hidden()?;
        let light = Light::new(painter, LIT)?;
        body.hold(mark.visual())?;
        light.plates.iter().try_for_each(|plate| body.hold(plate.visual()))?;
        let foot = if body.hangs() { px(HIGH) } else { tall(scale) };
        let slider = Slider::new(painter, scale, accent, px(LINE.0), px(LINE.1 - LINE.0), foot - px(SLIDER))?;
        slider.plates().try_for_each(|plate| body.hold(plate.visual()))?;
        let count = Digits::new(painter, &Text::plain(painter, px(24.0), 400, WHITE)?, "0123456789", 3)?;
        body.hold(count.visual())?;
        let arrow = Surface::new(painter, px(32.0) as u32, px(32.0) as u32)?;
        arrow.paint(|dc| {
            let what = if body.hangs() { "\u{E70D}" } else { "\u{E70E}" };
            let (w, h) = small.measure(what)?;
            small.draw(dc, what, ((px(32.0) - w) / 2.0).round(), ((px(32.0) - h) / 2.0).round(), f32::MAX)
        })?;
        arrow.place(px(WIDE - ARROW - 16.0), foot - px(NAME) - px(16.0))?;
        arrow.visual().SetOpacity(0.0)?;
        body.hold(arrow.visual())?;
        let none = || Surface::new(painter, 1, 1);
        Ok(Volume { scale, hangs: body.hangs(), word: Text::plain(painter, px(15.0), 400, WHITE)?, sign, name: Said { says: Default::default(), on: none()? }, speaker: Said { says: ' ', on: none()? }, arrow, slider, count, outputs: Vec::new(), mark, light, unfolded: false, spots: Vec::new() })
    }

    /// How high it is as it is now.
    fn high(&self) -> f32 {
        self.px(HIGH) + if self.unfolded { self.list() } else { 0.0 }
    }

    /// And its outputs, all of them.
    fn list(&self) -> f32 {
        self.px(AIR) + self.px(ROW) * self.outputs.len() as f32
    }

    fn row(&self, i: usize) -> Shape {
        self.row_of(i, self.outputs.len())
    }

    /// Of so many, the place of this one.
    fn row_of(&self, i: usize, all: usize) -> Shape {
        let h = self.px(ROW);
        let y = if self.hangs { self.foot() + h * i as f32 } else { self.tall() - self.px(HIGH) - h * (all - i) as f32 };
        Shape { x: 0.0, y, w: self.px(WIDE), h, r: 0.0 }
    }

    pub fn slider(&self) -> &Slider {
        &self.slider
    }

    /// The slider and its number show `part`, 0 to 1: at once, or on its way there.
    pub fn slide(&self, part: f32, at_once: bool) -> Result<()> {
        self.slider.slide(part, at_once)?;
        let said = format!("{:.0}", part * 100.0);
        self.count.show(&said)?;
        self.count.place(self.px(NUMBER) - self.count.wide(&said), self.slider.middle - (self.count.high() / 2.0).round())
    }

    /// Words on one line, in the middle of `at`'s height, for the body to hold.
    fn words(&self, painter: &Painter, body: &Rise, what: &str, at: Shape) -> Result<Surface> {
        let on = Surface::new(painter, at.w as u32, at.h as u32)?;
        let high = self.word.measure(what)?.1;
        on.paint(|dc| self.word.draw(dc, what, 0.0, ((at.h - high) / 2.0).round(), at.w))?;
        on.place(at.x, at.y)?;
        body.hold(on.visual())?;
        Ok(on)
    }

    /// It says this. What gave its place to another is given back, to be kept until it has gone. `new`: it has just
    /// been made, so all is there at once. `held`: the pointer has the slider, which is already where that is.
    fn show(&mut self, painter: &Painter, body: &Rise, q: &Quick, new: bool, held: bool) -> Result<Vec<Surface>> {
        let mut gone = Vec::new();
        let Some((glyph, level)) = q.sound else { return Ok(gone) };
        if !held {
            self.slide(level as f32 / 100.0, new)?;
        }
        if self.speaker.says != glyph {
            let side = self.px(48.0);
            let on = Surface::new(painter, side as u32, side as u32)?;
            on.paint(|dc| {
                let (what, one) = (&mut [0; 4], glyph);
                let what = &*one.encode_utf8(what);
                // (All of them stand on their left end: the waves come and go, the speaker stays.)
                let (w, h) = self.sign.measure(what)?;
                self.sign.draw(dc, what, ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX)
            })?;
            on.place(self.px(SPEAKER) - side / 2.0, self.foot() - self.px(SLIDER) - side / 2.0)?;
            body.hold(on.visual())?;
            gone.push(change(&mut self.speaker, glyph, on, new)?);
        }
        let outputs = &q.outputs[..q.outputs.len().min(MOST)];
        let choice = outputs.len() > 1;
        if self.outputs.iter().map(|o| (&o.says.0[..], &o.says.1[..])).ne(outputs.iter().map(|o| (o.0, o.1))) {
            for old in std::mem::take(&mut self.outputs) {
                old.on.leave()?;
                gone.push(old.on);
            }
            // (Their places count from how many they are.)
            let rows: Vec<Shape> = (0..outputs.len()).map(|i| Shape { x: self.px(LEFT), w: self.px(WIDE - 2.0 * LEFT), ..self.row_of(i, outputs.len()) }).collect();
            for (at, (id, name, _)) in rows.into_iter().zip(outputs) {
                let on = self.words(painter, body, name, at)?;
                // (Folded they are out of sight, or they would show as it comes up.)
                if self.unfolded { on.enter(0.0, 0.0)? } else { on.visual().SetOpacity(0.0)? }
                self.outputs.push(Said { says: (id.to_string(), name.to_string()), on });
            }
            self.arrow.fade(if choice { 1.0 } else { 0.0 })?;
        }
        let at = outputs.iter().position(|o| o.2);
        if let Some(i) = at {
            if self.mark.to().w == 0.0 || !self.unfolded { self.mark.put(self.row(i))? } else { self.mark.go(self.row(i))? }
        }
        if let Some((id, name, _)) = at.map(|i| outputs[i]).filter(|o| (o.0, o.1) != (&self.name.says.0[..], &self.name.says.1[..])) {
            let right = if choice { ARROW + 16.0 } else { LEFT };
            let on = self.words(painter, body, name, Shape { x: self.px(LEFT), y: self.foot() - self.px(NAME) - self.px(16.0), w: self.px(WIDE - LEFT - right), h: self.px(32.0), r: 0.0 })?;
            gone.push(change(&mut self.name, (id.to_string(), name.to_string()), on, new)?);
            // Another one was chosen: that is what they were out for.
            self.fold(false)?;
        }
        if !choice {
            self.fold(false)?;
        }
        self.mark.show(if at.is_some() && self.unfolded { 1.0 } else { 0.0 }, 120)?;
        self.lay();
        Ok(gone)
    }

    fn fold(&mut self, out: bool) -> Result<()> {
        if std::mem::replace(&mut self.unfolded, out) != out {
            let seen = if out { 1.0 } else { 0.0 };
            self.arrow.turn(180.0 * seen)?;
            self.mark.show(seen, 120)?;
            self.outputs.iter().try_for_each(|o| o.on.fade(seen))?;
            self.light.go(None)?;
        }
        Ok(())
    }

    /// What can be clicked, and where.
    fn lay(&mut self) {
        let (foot, side) = (self.foot(), self.px(48.0));
        let mut spots = vec![
            (Shape { x: self.px(SPEAKER) - side / 2.0, y: foot - self.px(SLIDER) - side / 2.0, w: side, h: side, r: 0.0 }, Spot::Mute),
            (self.slider.answers(), Spot::Volume),
        ];
        if self.outputs.len() > 1 {
            spots.push((Shape { x: 0.0, y: foot - self.px(NAME) - self.px(18.0), w: self.px(WIDE), h: self.px(36.0), r: 0.0 }, Spot::Outputs));
        }
        if self.unfolded {
            spots.extend((0..self.outputs.len()).map(|i| (self.row(i), Spot::Output(i))));
        }
        self.spots = spots;
    }

    pub fn spots(&self) -> &[(Shape, Spot)] {
        &self.spots
    }

    /// (The slider shows by itself that it follows the pointer.)
    pub fn point(&mut self, on: Option<(Shape, Spot)>) -> Result<()> {
        self.light.go(on.filter(|(_, spot)| *spot != Spot::Volume).map(|(at, _)| at))
    }
}

fn tall(scale: f32) -> f32 {
    (HIGH * scale).round() + (AIR * scale).round() + (ROW * scale).round() * MOST as f32
}

impl Bar {
    /// The volume shows this; it opens, if it wasn't.
    pub fn volume(&mut self, painter: &Painter, q: &Quick) -> Result<()> {
        if self.aero() {
            return self.volume7(painter, q);
        }
        if self.windows81() {
            return self.volume81(painter, q);
        }
        let (begun, held, scale) = (Instant::now(), self.holds(Spot::Volume), self.screen.scale);
        let was = self.take_flyout(Panel::Volume);
        let new = was.is_none();
        let mut fly = match was {
            Some(fly) => fly,
            None => {
                let whole = self.corner_of(self.px(WIDE), tall(scale));
                let body = Rise::new(painter, &self.screen, whole, self.plain(Kind::Box))?;
                Flyout { panel: Panel::Volume, at: whole, whole, what: What::Volume(volume::Volume::new(painter, scale, self.lit(false), &body)?), body, under: None }
            }
        };
        if let What::Volume(volume) = &mut fly.what {
            volume.show(painter, &fly.body, q, new, held)?.into_iter().for_each(|gone| self.bin(gone));
        }
        self.volume_fits(fly, new)?;
        if new {
            self.timed("volume", begun);
        }
        Ok(())
    }

    /// The outputs unfold over it, or fold away.
    pub fn unfold(&mut self) -> Result<()> {
        let Some(mut fly) = self.take_flyout(Panel::Volume) else { return Ok(()) };
        if let What::Seven(volume) = &mut fly.what {
            // (With them it is another panel, which comes when it is told how things are: next.)
            volume.turn();
            self.put_flyout(fly);
            return Ok(());
        }
        if let What::Volume(volume) = &mut fly.what {
            volume.fold(!volume.unfolded)?;
            volume.lay();
        }
        self.volume_fits(fly, false)
    }

    /// It goes back in its place, as high as it is now.
    fn volume_fits(&mut self, mut fly: Flyout, new: bool) -> Result<()> {
        let was = fly.at.h;
        let high = if let What::Volume(volume) = &fly.what { volume.high() } else { was };
        let (far, up) = (fly.whole.h - high, self.px(flat::RISE));
        fly.at = Shape { y: if fly.body.hangs() { fly.whole.y } else { fly.whole.y + far }, h: high, ..fly.whole };
        if new {
            // (Its top comes up with what is on it, though there is more of it over that.)
            fly.body.cut(far + up, 0)?;
            fly.body.cut(far, 250)?;
            fly.body.come(up)?;
        } else if high != was {
            fly.body.cut(far, 167)?;
        }
        self.put_flyout(fly);
        // (Not at each step of the slider: it cuts the window's region again.)
        if high != was { self.lay() } else { Ok(()) }
    }
}
