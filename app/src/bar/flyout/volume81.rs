//! The volume as Windows 8.1 has it (docs/WINDOWS81.md): a narrow white box over the sound's sign, with the output on
//! top, a slider that goes up, the speaker under it (which mutes) and the mixer's link at the foot. Of ours, the number.
use super::white::{Tall, White};
use super::*;

// Measured in a real one's picture.
const WIDE: f32 = 69.0;
const HIGH: f32 = 297.0;
/// From the bar to it.
const AWAY: f32 = 8.0;
/// The middles of the output, the number (ours) and the speaker, and where the slider goes from and to.
const OUTPUT: f32 = 32.0;
const NUMBER: f32 = 61.0;
const SPEAKER: f32 = 222.0;
const LINE: (f32, f32) = (76.0, 191.0);
/// A mark beside the track each tenth of it.
const MARKS: usize = 11;
/// Where the link at the foot goes.
pub(super) const MIXER: &str = "ms-settings:apps-volume";

const INK: Color = Color { A: 255, R: 0x26, G: 0x26, B: 0x26 };
pub(super) const TRACK: Color = Color { A: 255, R: 0xD6, G: 0xD6, B: 0xD6 };
pub(super) const LIT: Color = Color { A: 20, R: 0, G: 0, B: 0 };

pub(super) struct Volume {
    scale: f32,
    sign: Text,
    speaker: Said<char>,
    count: Digits,
    slider: Tall,
    light: Light,
    _still: (White, [Surface; 2]),
    spots: Vec<(Shape, Spot)>,
}

impl Volume {
    fn new(painter: &Painter, scale: f32, accent: Color, body: &Rise) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let white = White::new(painter, scale, body, (px(WIDE), px(HIGH)), accent, crate::say("Mixer", "Mezclador"))?;
        let light = Light::new(painter, LIT)?;
        light.plates.iter().try_for_each(|plate| body.hold(plate.visual()))?;
        let middle = px(WIDE / 2.0);
        let output = words(painter, &Text::plain_glyphs(painter, px(28.0), INK)?, "\u{E7F5}")?;
        output.place(middle - (output.size().0 as f32 / 2.0).round(), px(OUTPUT) - (output.size().1 as f32 / 2.0).round())?;
        body.hold(output.visual())?;
        let slider = Tall::new(painter, scale, [TRACK, accent], (middle, px(LINE.0)), px(LINE.1 - LINE.0))?;
        // The marks at both sides, where the knob's middle is at each tenth.
        let marks = Surface::new(painter, px(36.0) as u32, px(LINE.1 - LINE.0) as u32)?;
        let (bar, thin) = (slider.bar(), px(1.0).max(1.0));
        marks.paint(|dc| {
            (0..MARKS).try_for_each(|n| {
                let y = (bar.w / 2.0 + (bar.h - bar.w) * n as f32 / (MARKS - 1) as f32).round();
                [0.0, px(33.0)].into_iter().try_for_each(|x| fill(dc, Shape { x, y, w: px(3.0), h: thin, r: 0.0 }, TRACK))
            })
        })?;
        marks.place(middle - px(18.0), px(LINE.0))?;
        body.hold(marks.visual())?;
        body.hold(slider.track.visual())?;
        body.hold(slider.knob.visual())?;
        let count = Digits::new(painter, &Text::plain(painter, px(12.0), 400, INK)?, "0123456789", 3)?;
        body.hold(count.visual())?;
        let side = px(36.0);
        let spots = vec![
            (Shape { x: middle - px(20.0), y: px(OUTPUT) - px(20.0), w: px(40.0), h: px(40.0), r: 0.0 }, Spot::Go("ms-settings:sound")),
            (slider.answers(), Spot::Volume),
            (Shape { x: middle - side / 2.0, y: px(SPEAKER) - side / 2.0, w: side, h: side, r: 0.0 }, Spot::Mute),
            (white.at, Spot::Go(MIXER)),
        ];
        Ok(Volume { scale, sign: Text::plain_glyphs(painter, px(16.0), INK)?, speaker: Said { says: ' ', on: Surface::new(painter, 1, 1)? }, count, slider, light, _still: (white, [output, marks]), spots })
    }

    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    pub fn slider(&self) -> &Tall {
        &self.slider
    }

    /// The slider and its number show `part`, 0 to 1: at once, or on its way there.
    pub fn slide(&self, part: f32, at_once: bool) -> Result<()> {
        self.slider.slide(part, at_once)?;
        let said = format!("{:.0}", part * 100.0);
        self.count.show(&said)?;
        self.count.place(((self.px(WIDE) - self.count.wide(&said)) / 2.0).round(), self.px(NUMBER) - (self.count.high() / 2.0).round())
    }

    /// It says this. What gave its place to another is given back, to be kept until it has gone.
    fn show(&mut self, painter: &Painter, body: &Rise, q: &Quick, new: bool, held: bool) -> Result<Option<Surface>> {
        let Some((glyph, level)) = q.sound else { return Ok(None) };
        if !held {
            self.slide(f32::from(level) / 100.0, new)?;
        }
        if self.speaker.says == glyph {
            return Ok(None);
        }
        let side = self.px(36.0);
        let on = Surface::new(painter, side as u32, side as u32)?;
        let mut one = [0; 4];
        let what = &*glyph.encode_utf8(&mut one);
        let (w, h) = self.sign.measure(what)?;
        on.paint(|dc| self.sign.draw(dc, what, ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX))?;
        on.place(self.px(WIDE / 2.0) - side / 2.0, self.px(SPEAKER) - side / 2.0)?;
        body.hold(on.visual())?;
        change(&mut self.speaker, glyph, on, new).map(Some)
    }

    pub fn spots(&self) -> &[(Shape, Spot)] {
        &self.spots
    }

    /// (The slider shows by itself that it follows the pointer.)
    pub fn point(&mut self, on: Option<(Shape, Spot)>) -> Result<()> {
        self.light.go(on.filter(|(_, spot)| *spot != Spot::Volume).map(|(at, _)| at))
    }
}

impl Bar {
    /// The volume shows this; it opens, if it wasn't.
    pub(super) fn volume81(&mut self, painter: &Painter, q: &Quick) -> Result<()> {
        let (begun, held) = (Instant::now(), self.holds(Spot::Volume));
        let was = self.take_flyout(Panel::Volume);
        let new = was.is_none();
        let mut fly = match was {
            Some(fly) => fly,
            None => {
                let at = self.over_sign(self.sound_sign(), (self.px(WIDE), self.px(HIGH)), self.px(AWAY));
                let body = Rise::new(painter, &self.screen, at, self.plain(Kind::Box))?;
                Flyout { panel: Panel::Volume, at, whole: at, what: What::Tall(volume81::Volume::new(painter, self.screen.scale, self.link(), &body)?), body, under: None }
            }
        };
        if let What::Tall(volume) = &mut fly.what
            && let Some(gone) = volume.show(painter, &fly.body, q, new, held)?
        {
            self.bin(gone);
        }
        if new {
            fly.body.come(self.px(flat::RISE))?;
        }
        self.put_flyout(fly);
        if new {
            self.timed("volume", begun);
            self.lay()?;
        }
        Ok(())
    }
}
