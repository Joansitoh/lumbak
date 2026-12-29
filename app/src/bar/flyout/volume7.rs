//! The volume as Windows 7 has it (docs/WINDOWS7.md, section 2): where the sound goes at the top, a button; a slider that
//! stands, with a wedge beside it that is wider the louder; the speaker, which mutes; and the mixer. The button brings the
//! outputs there are at its left, in a wider panel that comes in this one's place: the slider stays where it was.
use super::frame7::{self, BAND, BLACK, CHOSEN, Foot, GREY, Hover, INSIDE, LINE, WORDS};
use super::white::Tall;
use super::*;

// Measured in a real one's picture, px at 100 %.
const WIDE: f32 = 84.0;
const HIGH: f32 = 305.0;
/// The middles of the device's picture and the speaker, down; of them, across; and of the slider, across.
const DEVICE: f32 = 38.0;
const SPEAKER: f32 = 221.0;
const MIDDLE: f32 = 42.0;
const TRACK: f32 = 34.0;
/// The slider's top and how long it is.
const LONG: (f32, f32) = (76.0, 117.0);
const PICTURE: f32 = 32.0;
/// What the outputs have at its left: how wide, a row, and what is over the first.
const LIST: f32 = 224.0;
const ROW: f32 = 30.0;
const OVER: f32 = 34.0;
const MOST: usize = 6;
/// Where its link goes.
pub const MIXER: &str = "sndvol.exe";

const fn ink(rgb: u32) -> Color {
    Color { A: 255, R: (rgb >> 16) as u8, G: (rgb >> 8) as u8, B: rgb as u8 }
}

pub(super) struct Volume {
    scale: f32,
    /// How far its slider's part is from its left side: what the outputs take, if they are there.
    left: f32,
    sign: Text,
    speaker: Said<char>,
    slider: Tall,
    hover: Hover,
    /// The outputs there are, by id and name, and what is behind the one the sound goes to.
    outputs: Vec<(String, String)>,
    mark: Option<Plate>,
    /// They were asked for, or to be put away: the next time it is told how things are it is another panel.
    turns: bool,
    _still: (Surface, Option<Surface>),
    foot: Foot,
    spots: Vec<(Shape, Spot)>,
}

impl Volume {
    fn new(painter: &Painter, scale: f32, outputs: Option<&[(&str, &str, bool)]>, body: &Rise) -> Result<Volume> {
        let px = |v: f32| (v * scale).round();
        let left = if outputs.is_some() { px(LIST) } else { 0.0 };
        let mark = outputs.map(|_| Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: px(3.0) }, WHITE)?.coated(&CHOSEN)?.hidden()).transpose()?;
        mark.iter().try_for_each(|mark| body.hold(mark.visual()))?;
        let hover = Hover::new(painter, scale, body, outputs.is_none())?;
        // What never changes: the picture, the slider's groove, the wedge and its three marks.
        let still = Surface::new(painter, px(WIDE) as u32, px(HIGH) as u32)?;
        still.paint(|dc| {
            frame7::speaker(dc, (px(MIDDLE) - px(PICTURE / 2.0), px(DEVICE) - px(PICTURE / 2.0)), px(PICTURE))?;
            let (top, long, thin) = (px(LONG.0), px(LONG.1), px(1.0).max(1.0));
            let (groove, w) = (px(TRACK) - px(2.5), px(5.0));
            fill(dc, Shape { x: groove, y: top, w, h: long, r: 0.0 }, ink(0xC3C6CA))?;
            fill(dc, Shape { x: groove + thin, y: top + thin, w: w - 2.0 * thin, h: long - 2.0 * thin, r: 0.0 }, ink(0xEDEFF1))?;
            // (Its outline is drawn in a box of 24, here as wide as the slider is long.)
            logo(dc, "M0 0H2.6L0 24z", (px(TRACK + 4.0), top), long, ink(0xD3DDE8))?;
            (0..3).try_for_each(|n| fill(dc, Shape { x: px(TRACK + 6.0), y: top + ((long - thin) * n as f32 / 2.0).round(), w: px(14.0), h: thin, r: 0.0 }, ink(0xCDD1D5)))
        })?;
        still.place(left, 0.0)?;
        body.hold(still.visual())?;
        let slider = Tall::new(painter, scale, [Color::default(), WHITE], (left + px(TRACK + 3.5), px(LONG.0)), px(LONG.1))?;
        // (Its knob is the same drawing, in 7's glass.)
        slider.knob.paint(|dc| {
            let k = 24.0 * scale;
            logo(dc, "M1 0H14L20 6L14 12H1z", (0.0, 0.0), k, ink(0x2A84B8))?;
            logo(dc, "M2 1H13.6L18.6 6L13.6 11H2z", (0.0, 0.0), k, ink(0xE4F8FE))?;
            logo(dc, "M3 6H17.2L13.2 10H3z", (0.0, 0.0), k, ink(0x8FDDF6))
        })?;
        body.hold(slider.knob.visual())?;
        let wide = left + px(WIDE);
        let foot = Foot::new(painter, scale, body, (wide, px(HIGH)), BAND, &[(crate::say("Mixer", "Mezclador"), MIXER)])?;
        let names = outputs.map(|all| Self::list(painter, scale, all, body)).transpose()?;
        let outputs = outputs.unwrap_or_default().iter().take(MOST).map(|(id, name, _)| (id.to_string(), name.to_string())).collect();
        Ok(Volume { scale, left, sign: Text::plain_glyphs(painter, px(16.0), ink(0x1B62C4))?, speaker: Said { says: ' ', on: Surface::new(painter, 1, 1)? }, slider, hover, outputs, mark, turns: false, _still: (still, names), foot, spots: Vec::new() })
    }

    /// The outputs' names, and the line between them and the slider.
    fn list(painter: &Painter, scale: f32, outputs: &[(&str, &str, bool)], body: &Rise) -> Result<Surface> {
        let px = |v: f32| (v * scale).round();
        let on = Surface::new(painter, px(LIST) as u32, px(HIGH - INSIDE - BAND) as u32)?;
        let word = Text::plain(painter, px(WORDS), 400, BLACK)?;
        let dim = word.tinted(GREY);
        on.paint(|dc| {
            let line = |pen: &Text, what: &str, middle: f32| -> Result<()> { pen.draw(dc, what, px(22.0), px(middle) - (pen.measure(what)?.1 / 2.0).round(), px(LIST - 34.0)) };
            line(&dim, crate::say("Play sound through:", "Reproducir el sonido en:"), INSIDE + OVER / 2.0 + 2.0)?;
            outputs.iter().take(MOST).enumerate().try_for_each(|(i, (_, name, _))| line(&word, name, INSIDE + OVER + ROW * (i as f32 + 0.5)))?;
            fill(dc, Shape { x: px(LIST) - px(1.0), y: px(INSIDE), w: px(1.0), h: px(HIGH - 2.0 * INSIDE - BAND), r: 0.0 }, LINE)
        })?;
        body.hold(on.visual())?;
        Ok(on)
    }

    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    fn row(&self, i: usize) -> Shape {
        Shape { x: self.px(INSIDE + 5.0), y: self.px(INSIDE + OVER + ROW * i as f32), w: self.px(LIST - INSIDE - 11.0), h: self.px(ROW - 2.0), r: self.px(3.0) }
    }

    pub fn turn(&mut self) {
        self.turns = !self.turns;
    }

    pub fn slider(&self) -> &Tall {
        &self.slider
    }

    pub fn slide(&self, part: f32, at_once: bool) -> Result<()> {
        self.slider.slide(part, at_once)
    }

    /// It says this. What gave its place to another is given back, to be kept until it has gone.
    fn show(&mut self, painter: &Painter, body: &Rise, q: &Quick, new: bool, held: bool) -> Result<Option<Surface>> {
        if let (Some(mark), Some(i)) = (&self.mark, q.outputs.iter().take(MOST).position(|o| o.2)) {
            if mark.to().w == 0.0 { mark.put(self.row(i))? } else { mark.go(self.row(i))? }
            mark.show(1.0, 120)?;
        }
        let around = |x: f32, y: f32, side: f32| Shape { x: self.left + self.px(x) - self.px(side / 2.0), y: self.px(y) - self.px(side / 2.0), w: self.px(side), h: self.px(side), r: 0.0 };
        let mut spots = vec![(self.slider.answers(), Spot::Volume), (around(MIDDLE, SPEAKER, 28.0), Spot::Mute)];
        if q.outputs.len() > 1 {
            spots.push((around(MIDDLE, DEVICE, 38.0), Spot::Outputs));
        }
        spots.extend((0..self.outputs.len()).map(|i| (self.row(i), Spot::Output(i))));
        spots.extend(&self.foot.spots);
        self.spots = spots;
        let Some((glyph, level)) = q.sound else { return Ok(None) };
        if !held {
            self.slide(f32::from(level) / 100.0, new)?;
        }
        if self.speaker.says == glyph {
            return Ok(None);
        }
        let side = self.px(28.0);
        let on = Surface::new(painter, side as u32, side as u32)?;
        let mut one = [0; 4];
        let what = &*glyph.encode_utf8(&mut one);
        let (w, h) = self.sign.measure(what)?;
        on.paint(|dc| self.sign.draw(dc, what, ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX))?;
        on.place(self.left + self.px(MIDDLE) - side / 2.0, self.px(SPEAKER) - side / 2.0)?;
        body.hold(on.visual())?;
        change(&mut self.speaker, glyph, on, new).map(Some)
    }

    pub fn spots(&self) -> &[(Shape, Spot)] {
        &self.spots
    }

    /// (The slider shows by itself that it follows the pointer.)
    pub fn point(&mut self, on: Option<(Shape, Spot)>) -> Result<()> {
        self.hover.go(on.filter(|(_, spot)| *spot != Spot::Volume).map(|(at, _)| at), &self.foot)
    }
}

impl Bar {
    /// The volume shows this; it opens, if it wasn't.
    pub(super) fn volume7(&mut self, painter: &Painter, q: &Quick) -> Result<()> {
        let (begun, held) = (Instant::now(), self.holds(Spot::Volume));
        let mut was = self.take_flyout(Panel::Volume);
        let (is, turns) = match &was {
            Some(Flyout { what: What::Seven(volume), .. }) => (volume.mark.is_some(), volume.turns),
            _ => (false, false),
        };
        let wide = is != turns && q.outputs.len() > 1;
        // It is as it was, but for what moves; or with others, or without them, it is another.
        let same = matches!(&was, Some(Flyout { what: What::Seven(volume), .. }) if is == wide && (!wide || volume.outputs.iter().map(|o| (&o.0[..], &o.1[..])).eq(q.outputs.iter().take(MOST).map(|o| (o.0, o.1)))));
        let mut fly = match was.take_if(|_| same) {
            Some(fly) => fly,
            None => {
                let mut at = self.over_sign(self.sound_sign(), (self.px(WIDE), self.px(HIGH)), self.above());
                if wide {
                    at = Shape { x: at.x - self.px(LIST), w: at.w + self.px(LIST), ..at };
                }
                let body = self.rise7(painter, at, self.glazed(false))?;
                let volume = Volume::new(painter, self.screen.scale, wide.then_some(q.outputs), &body)?;
                Flyout { panel: Panel::Volume, at, whole: at, what: What::Seven(Box::new(volume)), body, under: None }
            }
        };
        if let What::Seven(volume) = &mut fly.what {
            let gone = volume.show(painter, &fly.body, q, !same, held)?;
            gone.into_iter().for_each(|gone| self.bin(gone));
        }
        if !same {
            fly.body.come(0.0)?;
        }
        self.put_flyout(fly);
        if let Some(old) = was {
            old.body.go()?;
            self.bin(old);
        }
        if !same {
            self.timed("volume", begun);
            self.lay()?;
        }
        Ok(())
    }
}
