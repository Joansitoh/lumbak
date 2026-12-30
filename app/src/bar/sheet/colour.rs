//! A colour of the user's own, picked: a card that comes out by the swatch that asked for it, over the page. A square
//! with all the lights and shades of a hue, a strip with the hues, and a box with the colour's code, which can be typed
//! as well. What is picked is chosen at once; a press anywhere else, Esc or Enter puts the card away.
//!
//! The square and the strip are painted once, as it opens. Another hue is another colour of the plate under the square's
//! shades; the two rings are plates, and the code is windows onto a strip of its letters ([`Digits`]): under the hand
//! nothing is painted.
use super::icons::Hue;
use super::*;
use lumbak_compose::cover;
use lumbak_core::field::Field;
use lumbak_core::icon_look::{Rgb, Tint, mixed, picked};

const WIDE: f32 = 252.0;
const PAD: f32 = 16.0;
const SQUARE: f32 = 140.0;
const STRIP: f32 = 14.0;
const BOX: f32 = 32.0;
const APART: f32 = 14.0;
/// From the swatch to it, and how near the window's edges it may be.
const AWAY: f32 = 8.0;
/// Around the colour under each ring.
const RING: f32 = 18.0;
/// It is over the page's words: nothing of them is seen through it.
const CARD: Color = Color { A: 255, R: 38, G: 41, B: 52 };
const HIGH: f32 = 2.0 * PAD + SQUARE + STRIP + BOX + 2.0 * APART;
/// The code: what it is written with, and how long it is.
const LETTERS: &str = "#0123456789abcdef";
const LONG: usize = 7;

/// What the hand has of it: the square, or the strip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Track {
    Shades,
    Hues,
}

/// A ring with the colour in it, on a darker one that tells it from a light ground.
struct Ring([Plate; 2]);

impl Ring {
    fn new(painter: &Painter, (x, y): (f32, f32), tint: Rgb, scale: f32, under: &Surface) -> Result<Ring> {
        let [out, inside] = Self::shapes((x, y), scale);
        let both = [Plate::new(painter, out, Color { A: 110, R: 0, G: 0, B: 0 })?, Plate::new(painter, inside, colour(tint))?];
        both[1].edge((3.0 * scale).round(), WHITE)?;
        both.iter().try_for_each(|plate| under.visual().Children()?.InsertAtTop(plate.visual()))?;
        Ok(Ring(both))
    }

    fn shapes((x, y): (f32, f32), scale: f32) -> [Shape; 2] {
        [2.0, 0.0].map(|more| {
            let side = ((RING + more) * scale).round();
            Shape { x: x - side / 2.0, y: y - side / 2.0, w: side, h: side, r: side / 2.0 }
        })
    }

    /// To there, in that colour; `at_once`, under the hand.
    fn go(&self, to: (f32, f32), tint: Rgb, scale: f32, at_once: bool) -> Result<()> {
        for (plate, at) in self.0.iter().zip(Self::shapes(to, scale)) {
            if at_once { plate.put(at)? } else { plate.go(at)? }
        }
        self.0[1].tint(colour(tint))
    }
}

pub(super) struct Picker {
    /// What it picks for.
    pub of: Hue,
    at: Shape,
    scale: f32,
    /// Hue, how much colour and how bright. (Of a grey the colour alone doesn't say the hue.)
    is: (f32, f32, f32),
    code: Field,
    ground: Plate,
    rings: [Ring; 2],
    said: Digits,
    caret: Plate,
    _shades: Surface,
    card: Surface,
}

impl Picker {
    /// For a colour that `is` now, by the swatch at `by` in a window of `size`.
    pub fn new(painter: &Painter, window: &Window, (size, scale): ((f32, f32), f32), face: &Text, of: Hue, is: Rgb, by: Shape) -> Result<Picker> {
        let (at, [square, strip, code]) = (place(by, (WIDE, HIGH), size, scale), parts(scale));
        let line = scale.round();
        let card = Surface::new(painter, at.w as u32, at.h as u32)?;
        card.place(at.x, at.y)?;
        card.paint(|dc| {
            ground(dc, at, line)?;
            let (w, h) = (strip.w as u32, strip.h as u32);
            cover(dc, &hues(w).repeat(h as usize), (w, h), strip)?;
            fill(dc, code, Color { A: 26, ..WHITE })
        })?;
        let inside = card.visual().Children()?;
        let is_now = picked(is);
        let ground = Plate::new(painter, square, colour(mixed((is_now.0, 1.0, 1.0))))?;
        inside.InsertAtTop(ground.visual())?;
        let shades = Surface::new(painter, square.w as u32, square.h as u32)?;
        let (w, h) = shades.size();
        shades.paint(|dc| cover(dc, &shade(w, h), (w, h), Shape { x: 0.0, y: 0.0, ..square }))?;
        shades.place(square.x, square.y)?;
        inside.InsertAtTop(shades.visual())?;
        let rings = [Ring::new(painter, spot(square, is_now.1, 1.0 - is_now.2), is, scale, &card)?, Ring::new(painter, spot(strip, is_now.0, 0.5), mixed((is_now.0, 1.0, 1.0)), scale, &card)?];
        let said = Digits::new(painter, face, LETTERS, LONG)?;
        said.place(code.x + (12.0 * scale).round(), code.y + (code.h - said.high()) / 2.0)?;
        inside.InsertAtTop(said.visual())?;
        let tall = (16.0 * scale).round();
        let caret = Plate::new(painter, Shape { x: code.x, y: code.y + ((code.h - tall) / 2.0).round(), w: line, h: tall, r: 0.0 }, WHITE)?;
        inside.InsertAtTop(caret.visual())?;
        window.hold(card.visual())?;
        let mut picker = Picker { of, at, scale, is: is_now, code: Field::default(), ground, rings, said, caret, _shades: shades, card };
        picker.spell(is)?;
        // (From the side the swatch is on.)
        picker.card.enter(0.0, if at.y > by.y { -1.0 } else { 1.0 } * (10.0 * scale).round())?;
        Ok(picker)
    }

    /// It goes. (Keep it until it has gone.)
    pub fn leave(&self) -> Result<()> {
        self.card.exit(0.0, 0.0)
    }

    pub fn holds(&self, x: f32, y: f32) -> bool {
        self.at.has(x, y)
    }

    /// What of it a press there takes.
    pub fn hit(&self, x: f32, y: f32) -> Option<Track> {
        let ([square, strip, _], (x, y)) = (parts(self.scale), (x - self.at.x, y - self.at.y));
        // (The strip is thin, and its ring stands out of it: near it is on it.)
        let near = (7.0 * self.scale).round();
        let around = |s: Shape, near: f32| Shape { x: s.x - near, y: s.y - near, w: s.w + 2.0 * near, h: s.h + 2.0 * near, ..s };
        if around(strip, near).has(x, y) {
            Some(Track::Hues)
        } else {
            around(square, near).has(x, y).then_some(Track::Shades)
        }
    }

    /// The hand took that to there. The colour it is now.
    pub fn drag(&mut self, track: Track, x: f32, y: f32) -> Result<Rgb> {
        let ([square, strip, _], (x, y)) = (parts(self.scale), (x - self.at.x, y - self.at.y));
        let part = |v: f32, from: f32, all: f32| ((v - from) / all).clamp(0.0, 1.0);
        match track {
            Track::Shades => (self.is.1, self.is.2) = (part(x, square.x, square.w), 1.0 - part(y, square.y, square.h)),
            Track::Hues => self.is.0 = part(x, strip.x, strip.w),
        }
        let is = mixed(self.is);
        self.show(true)?;
        self.spell(is)?;
        Ok(is)
    }

    /// A letter was typed. The colour, if with it there is a whole one.
    pub fn typed(&mut self, unit: u16) -> Result<Option<Rgb>> {
        if !take(&mut self.code, unit) {
            return Ok(None);
        }
        self.write()?;
        let Tint::Fixed(is) = Tint::parse(&format!("#{}", self.code.text().trim_start_matches('#'))) else { return Ok(None) };
        self.is = picked(is);
        self.show(false)?;
        Ok(Some(is))
    }

    /// The rings are on the colour, and the square is of its hue.
    fn show(&self, at_once: bool) -> Result<()> {
        let ([square, strip, _], (hue, s, v)) = (parts(self.scale), self.is);
        let pure = mixed((hue, 1.0, 1.0));
        self.ground.tint(colour(pure))?;
        self.rings[0].go(spot(square, s, 1.0 - v), mixed(self.is), self.scale, at_once)?;
        self.rings[1].go(spot(strip, hue, 0.5), pure, self.scale, at_once)
    }

    /// The box says that colour's code.
    fn spell(&mut self, is: Rgb) -> Result<()> {
        self.code.clear();
        Tint::Fixed(is).text().encode_utf16().for_each(|unit| _ = self.code.typed(unit));
        self.write()
    }

    fn write(&self) -> Result<()> {
        let [.., code] = parts(self.scale);
        self.said.show(self.code.text())?;
        let x = code.x + (13.0 * self.scale).round() + self.said.wide(self.code.text()).round();
        self.caret.put(Shape { x, ..self.caret.to() })?;
        self.caret.blink()
    }

    /// Where the square, the strip and the box are, in the window: for a trial.
    pub fn places(&self) -> [Shape; 3] {
        parts(self.scale).map(|s| Shape { x: s.x + self.at.x, y: s.y + self.at.y, ..s })
    }
}

fn colour([r, g, b]: Rgb) -> Color {
    Color { A: 255, R: r, G: g, B: b }
}

/// The ground of a card over the page, at `at` in the window, with a line along its edge.
pub(super) fn ground(dc: &Context, at: Shape, line: f32) -> Result<()> {
    fill(dc, Shape { x: 0.0, y: 0.0, ..at }, Color { A: 255, R: 78, G: 81, B: 92 })?;
    fill(dc, Shape { x: line, y: line, w: at.w - 2.0 * line, h: at.h - 2.0 * line, r: at.r - line }, CARD)
}

/// The point so far across and down.
fn spot(s: Shape, across: f32, down: f32) -> (f32, f32) {
    ((s.x + s.w * across).round(), (s.y + s.h * down).round())
}

/// Its square, its strip and its box, from its own corner.
fn parts(scale: f32) -> [Shape; 3] {
    let px = |v: f32| (v * scale).round();
    let (x, w) = (px(PAD), px(WIDE) - 2.0 * px(PAD));
    let square = Shape { x, y: px(PAD), w, h: px(SQUARE), r: px(10.0) };
    let strip = Shape { x, y: square.y + square.h + px(APART), w, h: px(STRIP), r: px(STRIP) / 2.0 };
    [square, strip, Shape { x, y: strip.y + strip.h + px(APART), w, h: px(BOX), r: px(10.0) }]
}

/// Where a card of `card` (at 100 %) goes in the window: under what asked for it, or over it if there is no room, and whole.
pub(super) fn place(by: Shape, card: (f32, f32), (wide, tall): (f32, f32), scale: f32) -> Shape {
    let px = |v: f32| (v * scale).round();
    let (w, h, away) = (px(card.0), px(card.1), px(AWAY));
    let under = by.y + by.h + away;
    let y = if under + h + away <= tall { under } else { by.y - away - h };
    let whole = |v: f32, side: f32, all: f32| v.min(all - away - side).max(away).round();
    Shape { x: whole(by.x + by.w - w, w, wide), y: whole(y, h, tall), w, h, r: px(16.0) }
}

/// A key goes into the code, if it is of one. With a whole one there, a letter starts another.
fn take(code: &mut Field, unit: u16) -> bool {
    match unit {
        0x08 | 0x7f => code.typed(unit),
        _ => {
            let Some(c) = char::from_u32(unit.into()).map(|c| c.to_ascii_lowercase()).filter(|c| LETTERS.contains(*c)) else { return false };
            if code.text().len() == LONG || !code.text().starts_with('#') && code.text().len() == LONG - 1 {
                code.clear();
            }
            (c != '#' || code.text().is_empty()) && code.typed(c as u16)
        }
    }
}

/// The shades over a hue: from the left white less and less, and from the top black more and more. Premultiplied BGRA.
fn shade(w: u32, h: u32) -> Vec<u8> {
    let part = |n: u32, all: u32| n as f32 / (all.max(2) - 1) as f32;
    let row = |y: u32| (0..w).map(move |x| (part(x, w), 1.0 - part(y, h)));
    (0..h).flat_map(row).flat_map(|(s, v)| [v * (1.0 - s), v * (1.0 - s), v * (1.0 - s), 1.0 - v * s].map(|c| (c * 255.0).round() as u8)).collect()
}

/// All the hues, in a line.
fn hues(w: u32) -> Vec<u8> {
    (0..w).map(|x| mixed((x as f32 / (w.max(2) - 1) as f32, 1.0, 1.0))).flat_map(|[r, g, b]| [b, g, r, 255]).collect()
}

impl Sheet {
    /// The hand has something whose every step is a choice.
    pub(super) fn sliding(&self) -> bool {
        matches!(self.held, Some(Held::Slider(_) | Held::Colour(_)))
    }

    /// The app whose own look the Icons page has.
    pub(super) fn app(&self) -> Option<&str> {
        self.body.page.leaf.icons.as_ref()?.app.as_deref()
    }

    /// The settings as a control for that look sees them: with an app's own in place of the look of all.
    pub(super) fn seen(&self, whose: Whose, chosen: &Settings) -> Settings {
        let own = self.app().filter(|_| whose == Whose::App).map(|app| own::own_look(&own_icons::there().looks, app));
        Settings { icon_look: own.unwrap_or(chosen.icon_look), ..chosen.clone() }
    }

    /// What such a control said: for an app's own look, that isn't in the settings, it is done here.
    pub(super) fn done(&self, whose: Whose, said: Said) -> Said {
        match (whose, said) {
            (Whose::App, Said::Chosen(to, last)) => {
                self.app().into_iter().for_each(|app| own_icons::give(app, to.icon_look, last));
                Said::Nothing
            }
            (_, said) => said,
        }
    }

    /// The colour being picked is this.
    pub(super) fn paint(&self, is: icon_look::Rgb, chosen: &Settings, last: bool) -> Said {
        let Some(of) = self.picker.as_ref().map(|picker| picker.of) else { return Said::Nothing };
        let mut to = self.seen(of.whose(), chosen);
        match of {
            Hue::Accent => to.accent = lumbak_core::accent::Accent::Fixed(is),
            Hue::Ground => to.bar_tint = icon_look::Tint::Fixed(is),
            Hue::Quick => to.quick_accent = icon_look::Tint::Fixed(is),
            Hue::Start => to.start_tint = icon_look::Tint::Fixed(is),
            Hue::Icons(_, which) => to.icon_look = which.with(icon_look::Tint::Fixed(is), to.icon_look),
        }
        self.done(of.whose(), Said::Chosen(to, last))
    }

    /// The card to pick that colour comes out by its swatch, on the one there is; and it is the one chosen.
    pub(super) fn pick_colour(&mut self, painter: &Painter, chosen: &Settings, of: Hue, at: Shape) -> Result<Said> {
        let is = match of {
            Hue::Accent => accent::rgb(),
            Hue::Ground => chosen.bar_tint.colour(accent::rgb()).unwrap_or([TINT.R, TINT.G, TINT.B]),
            Hue::Quick => chosen.quick_accent.colour(accent::rgb()).or(lumbak_core::theme::named(chosen.quick_theme).accent).unwrap_or_else(accent::rgb),
            Hue::Start => chosen.start_tint.colour(accent::rgb()).unwrap_or(FIRST),
            Hue::Icons(whose, which) => which.of(&self.seen(whose, chosen).icon_look).colour(accent::rgb()).unwrap_or(FIRST),
        };
        let body = &self.body;
        let by = Shape { x: at.x + body.px(SIDE), y: at.y + body.px(HEAD) - body.page.roll.to(), ..at };
        self.picker = Some(Picker::new(painter, &self.window, (body.size, body.scale), &body.texts[Pen::Face as usize], of, is, by)?);
        let said = self.paint(is, chosen, true);
        self.tell(painter, chosen)?;
        Ok(said)
    }

    /// That card goes.
    pub(super) fn put_away(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        if let Some(picker) = self.picker.take() {
            picker.leave()?;
            self.bin(picker);
            self.tell(painter, chosen)?;
        }
        Ok(())
    }

    /// The hand takes the colour being picked to there.
    pub(super) fn drag_colour(&mut self, track: Track, x: f32, y: f32, chosen: &Settings) -> Result<Said> {
        let Some(picker) = &mut self.picker else { return Ok(Said::Nothing) };
        let is = picker.drag(track, x, y)?;
        Ok(self.paint(is, chosen, false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(typed: &str) -> String {
        let mut code = Field::default();
        typed.encode_utf16().for_each(|unit| _ = take(&mut code, unit));
        code.text().to_string()
    }

    #[test]
    fn a_code_is_all_that_can_be_typed() {
        assert_eq!(["#5FD6A8", "5fd6a8", "#5g f#d", "ab\u{8}c", "\r\u{1b}\u{1}"].map(after), ["#5fd6a8", "5fd6a8", "#5fd", "ac", ""]);
    }

    #[test]
    fn after_a_whole_code_a_letter_starts_another() {
        assert_eq!(["#5fd6a81", "5fd6a81", "#5fd6a8#"].map(after), ["1", "1", "#"]);
    }

    /// Over the hue's plate, the shades make each point of the square the colour that a press there picks.
    #[test]
    fn the_square_shows_what_it_picks() {
        let (w, h, hue) = (11, 11, 0.4);
        let (shades, pure) = (shade(w, h), mixed((hue, 1.0, 1.0)));
        for (x, y) in [(0, 0), (10, 0), (5, 5), (3, 8), (10, 10)] {
            let at = &shades[((y * w + x) * 4) as usize..][..4];
            let seen = [2, 1, 0].map(|n: usize| at[n] as f32 + pure[2 - n] as f32 * (255 - at[3]) as f32 / 255.0);
            let picks = mixed((hue, x as f32 / 10.0, 1.0 - y as f32 / 10.0));
            assert!(seen.iter().zip(picks).all(|(a, b)| (a - b as f32).abs() <= 2.0), "{x} {y}: {seen:?} {picks:?}");
        }
    }

    #[test]
    fn it_is_whole_in_the_window_and_not_over_its_swatch() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let size = (SIZE.0 * scale, SIZE.1 * scale);
            for y in (0..=590).step_by(10) {
                let by = Shape { x: 780.0 * scale, y: y as f32 * scale, w: 30.0 * scale, h: 30.0 * scale, r: 0.0 };
                let at = place(by, (WIDE, HIGH), size, scale);
                assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= size.0 && at.y + at.h <= size.1);
                assert!(at.y >= by.y + by.h || at.y + at.h <= by.y, "{scale} {y}: {at:?}");
            }
        }
    }

    /// The hand picks what is under it, the code says it, and a code typed is picked too.
    #[test]
    fn what_is_dragged_and_what_is_typed_are_the_same_colour() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let face = Text::new(&painter, 13.0, 600, WHITE)?;
        let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1000, bottom: 800 }, PANE)?;
        let by = Shape { x: 700.0, y: 100.0, w: 30.0, h: 30.0, r: 15.0 };
        let mut picker = Picker::new(&painter, &window, (SIZE, 1.0), &face, Hue::Accent, [255, 0, 0], by)?;
        assert_eq!(picker.code.text(), "#ff0000");
        let [square, strip, _] = picker.places();
        let middle = |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0);
        // Half the way along the hues, with all its colour and light: a cyan. And its lower half, darker.
        let (x, y) = middle(strip);
        assert_eq!((picker.hit(x, y), picker.drag(Track::Hues, x, y)?), (Some(Track::Hues), [0, 255, 255]));
        let (x, y) = middle(square);
        assert_eq!((picker.hit(x, y), picker.drag(Track::Shades, x, y)?), (Some(Track::Shades), [64, 128, 128]));
        assert_eq!(picker.code.text(), "#408080");
        // (To black and back, the hue is the one it had.)
        assert_eq!(picker.drag(Track::Shades, x, 5000.0)?, [0, 0, 0]);
        assert_eq!(picker.drag(Track::Shades, 5000.0, 0.0)?, [0, 255, 255]);
        let typed: Vec<_> = "7C5CFF".encode_utf16().map(|unit| picker.typed(unit)).collect::<Result<_>>()?;
        assert_eq!(typed, [None, None, None, None, None, Some([0x7c, 0x5c, 0xff])]);
        Ok(())
    }
}
