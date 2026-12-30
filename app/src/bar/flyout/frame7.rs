//! What Windows 7's panels share (docs/WINDOWS7.md, section 2): the links in the band at their foot, what lights up under
//! the pointer, and the pictures at their top, drawn from boxes, balls and gradients. Their frame of glass with the white
//! sheet in it is a coat of the skin's; they fade in and out where they are.
use lumbak_compose::rgb;
use super::*;
use lumbak_compose::{Coat, DOWN, ball, shaded};

pub const BLACK: Color = rgb(0);
pub const GREY: Color = rgb(0x6D6D6D);
pub const LINK: Color = rgb(0x0066CC);
/// The line between two parts of a sheet.
pub const LINE: Color = rgb(0xD6E5F5);
const CLEAR: Color = Color { A: 0, R: 255, G: 255, B: 255 };

/// From the panel's edge to its sheet; the band at its foot, with one link and with two; and from one link to the next.
pub const INSIDE: f32 = 8.0;
pub const BAND: f32 = 43.0;
pub const BANDS: f32 = 61.0;
const NEXT: f32 = 18.0;
/// How round what lights up is.
pub const ROUND: f32 = 3.0;
/// How big its words are.
pub const WORDS: f32 = 12.0;

/// Under the pointer, and behind what is chosen; and a button of pictures under the pointer.
pub const HOT: Coat = Coat { ramp: &[(0.0, rgb(0xFAFBFD)), (1.0, rgb(0xEBF3FD))], to: DOWN, line: rgb(0xB8D6FB), inner: CLEAR, page: None };
pub const CHOSEN: Coat = Coat { ramp: &[(0.0, rgb(0xDCEBFC)), (1.0, rgb(0xC1DBFC))], to: DOWN, line: rgb(0x7DA2CE), inner: rgb(0xEBF4FD), page: None };
pub const BUTTON: Coat = Coat { ramp: &[(0.0, rgb(0xF9F9F9)), (0.48, rgb(0xF4F4F4)), (0.481, rgb(0xE8E8E8)), (1.0, rgb(0xF1F1F1))], to: DOWN, line: rgb(0xB4B4B4), inner: rgb(0xFCFCFC), page: None };

/// The words at its foot that lead somewhere.
pub struct Foot {
    links: Vec<Surface>,
    /// Where each answers, and where its words are.
    pub spots: Vec<(Shape, Spot)>,
    words: Vec<Shape>,
}

impl Foot {
    /// In the middle of the last `band` px of the sheet of `body`, which is `wide` x `high` px.
    pub fn new(painter: &Painter, scale: f32, body: &Rise, (wide, high): (f32, f32), band: f32, links: &[(&str, &'static str)]) -> Result<Foot> {
        let px = |v: f32| (v * scale).round();
        let pen = Text::plain(painter, px(WORDS), 400, LINK)?;
        let first = high - px(INSIDE + band / 2.0 + NEXT * (links.len() as f32 - 1.0) / 2.0);
        let mut foot = Foot { links: Vec::new(), spots: Vec::new(), words: Vec::new() };
        for (n, (says, to)) in links.iter().enumerate() {
            let on = words(painter, &pen, says)?;
            let (w, h) = (on.size().0 as f32, on.size().1 as f32);
            let at = Shape { x: ((wide - w) / 2.0).round(), y: first + px(NEXT) * n as f32 - (h / 2.0).round(), w, h, r: 0.0 };
            on.place(at.x, at.y)?;
            body.stick(on.visual())?;
            foot.links.push(on);
            foot.words.push(at);
            foot.spots.push((Shape { x: at.x - px(6.0), w: w + px(12.0), y: at.y - px(1.0), h: h + px(2.0), r: 0.0 }, Spot::Go(to)));
        }
        Ok(foot)
    }

    /// The panel's foot, and they with it, is so many px further down than it was.
    pub fn down(&mut self, by: f32) {
        self.spots.iter_mut().map(|(at, _)| at).chain(&mut self.words).for_each(|at| at.y += by);
    }

    /// The line under the words of what is there, if that is one of its links.
    pub fn under(&self, on: Shape) -> Option<Shape> {
        self.spots.iter().position(|(at, _)| *at == on).map(|n| underline(self.words[n]))
    }
}

/// The line under the words that are at `at`.
pub fn underline(at: Shape) -> Shape {
    Shape { y: at.y + (at.h * 0.86).round(), h: (at.h / 16.0).round().max(1.0), ..at }
}

/// A light with that finish.
pub fn light(painter: &Painter, scale: f32, coat: &'static Coat) -> Result<Light> {
    let mut light = Light::new(painter, CLEAR)?;
    for plate in &mut light.plates {
        let at = Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: (ROUND * scale).round() };
        *plate = Plate::new(painter, at, CLEAR)?.coated(coat)?.hidden()?;
    }
    Ok(light)
}

/// What says where the pointer is: a pale blue box under a thing, and a line under the words of a link.
pub struct Hover {
    round: f32,
    box_: Light,
    line: Light,
}

impl Hover {
    /// For `body` to hold: what comes after it in there goes over it. `button`: the box is a button's.
    pub fn new(painter: &Painter, scale: f32, body: &Rise, button: bool) -> Result<Hover> {
        let hold = |light: &Light| light.plates.iter().try_for_each(|plate| body.hold(plate.visual()));
        let box_ = light(painter, scale, if button { &BUTTON } else { &HOT })?;
        let line = Light::new(painter, LINK)?;
        hold(&box_)?;
        hold(&line)?;
        Ok(Hover { round: (ROUND * scale).round(), box_, line })
    }

    pub fn go(&mut self, on: Option<Shape>, foot: &Foot) -> Result<()> {
        self.mark(on, on.and_then(|at| foot.under(at)))
    }

    /// The same with the line for words that aren't at a foot.
    pub fn mark(&mut self, on: Option<Shape>, line: Option<Shape>) -> Result<()> {
        self.box_.go(on.filter(|_| line.is_none()).map(|at| Shape { r: self.round, ..at }))?;
        self.line.go(line)
    }
}

/// A loudspeaker, in a square of `side` px.
pub fn speaker(dc: &Context, (x, y): (f32, f32), side: f32) -> Result<()> {
    let k = side / 24.0;
    let at = |l: f32, t: f32, w: f32, h: f32| Shape { x: x + l * k, y: y + t * k, w: w * k, h: h * k, r: 0.0 };
    ball(dc, at(2.0, 19.5, 20.0, 4.0), (0.5, 0.5), &[(0.0, Color { A: 90, ..BLACK }), (1.0, Color { A: 0, ..BLACK })])?;
    // Its side, its front, and the light on the front's edge.
    logo(dc, "M15 1.5L21 4.5V18.5L15 22.5z", (x, y), side, rgb(0x39424C))?;
    logo(dc, "M2.5 4L15 1.5V22.5L2.5 19.5z", (x, y), side, rgb(0x8E9BA8))?;
    logo(dc, "M3.3 4.7L14.2 2.5V21.4L3.3 18.8z", (x, y), side, rgb(0x66727F))?;
    ball(dc, at(3.9, 6.6, 10.2, 11.6), (0.35, 0.3), &[(0.0, rgb(0xFFFFFF)), (0.55, rgb(0xB9C2CB)), (0.85, rgb(0x7C8894)), (1.0, rgb(0x3C4650))])?;
    ball(dc, at(6.0, 8.9, 6.0, 7.0), (0.6, 0.65), &[(0.0, rgb(0xDCE2E8)), (0.7, rgb(0x8894A0)), (1.0, rgb(0x4B5560))])?;
    ball(dc, at(7.6, 10.7, 2.8, 3.3), (0.35, 0.3), &[(0.0, rgb(0xFFFFFF)), (1.0, rgb(0x9AA6B2))])
}

/// Two screens and the world, in a square of `side` px; grey when it isn't reached.
pub fn network(dc: &Context, (x, y): (f32, f32), side: f32, reached: bool) -> Result<()> {
    let k = side / 24.0;
    let at = |l: f32, t: f32, w: f32, h: f32| Shape { x: x + l * k, y: y + t * k, w: w * k, h: h * k, r: k };
    let screen = |l: f32, t: f32| -> Result<()> {
        shaded(dc, at(l + 4.5, t + 9.5, 4.5, 2.5), &[(0.0, rgb(0x8A949E)), (1.0, rgb(0xC6CDD4))])?;
        shaded(dc, at(l + 2.5, t + 11.6, 8.5, 1.4), &[(0.0, rgb(0xE2E6EA)), (1.0, rgb(0x98A2AC))])?;
        shaded(dc, at(l, t, 13.5, 10.0), &[(0.0, rgb(0xF2F4F6)), (1.0, rgb(0x8C97A2))])?;
        shaded(dc, Shape { r: 0.0, ..at(l + 1.0, t + 1.0, 11.5, 8.0) }, &[(0.0, rgb(0x9FDCFF)), (0.48, rgb(0x3F9FE6)), (0.481, rgb(0x1C74C8)), (1.0, rgb(0x4FC0F4))])
    };
    screen(1.0, 1.5)?;
    screen(7.5, 8.0)?;
    let (light, dark, land) = if reached { (rgb(0xC8F0FF), rgb(0x1766B8), rgb(0x4CB04A)) } else { (rgb(0xF4F4F4), rgb(0x8A8A8A), rgb(0xB4B4B4)) };
    ball(dc, at(1.0, 12.5, 10.5, 10.5), (0.35, 0.28), &[(0.0, light), (0.45, Color { A: 255, R: (light.R / 2) + dark.R / 2, G: light.G / 2 + dark.G / 2, B: light.B / 2 + dark.B / 2 }), (1.0, dark)])?;
    logo(dc, "M4 14.6C5.4 13.6 7 13.5 7.6 14.4C8 15.2 6.6 15.6 6.4 16.4C6.2 17.3 5 17.2 4.4 18C3.4 17.8 2.6 16.4 4 14.6zM8 17.6C9.2 17 10.4 17.2 10.6 18.2C10.4 19.8 9.6 21 8.6 21.6C7.8 21 8 20 7.4 19.2C7.2 18.4 7.4 18 8 17.6z", (x, y), side, Color { A: 220, ..land })
}

/// A battery that stands, so full, in a square of `side` px.
pub fn battery(dc: &Context, (x, y): (f32, f32), side: f32, percent: u8) -> Result<()> {
    let k = side / 24.0;
    let at = |l: f32, t: f32, w: f32, h: f32, r: f32| Shape { x: x + l * k, y: y + t * k, w: w * k, h: h * k, r: r * k };
    let across = [(0.0, rgb(0xF6F7F8)), (0.35, rgb(0xD5D9DD)), (1.0, rgb(0x8B939B))];
    shaded(dc, at(9.5, 1.0, 5.0, 3.0, 1.0), &across)?;
    shaded(dc, at(5.5, 3.0, 13.0, 20.0, 3.0), &[(0.0, rgb(0x9AA2AA)), (1.0, rgb(0x5C656E))])?;
    shaded(dc, at(6.5, 4.0, 11.0, 18.0, 2.2), &across)?;
    let most = 16.0;
    let high = (most * f32::from(percent.min(100)) / 100.0).max(1.5);
    let full = if percent > 10 { [(0.0, rgb(0xB8F58C)), (0.5, rgb(0x4CC61E)), (1.0, rgb(0x2C9410))] } else { [(0.0, rgb(0xFFB9A0)), (0.5, rgb(0xE8481C)), (1.0, rgb(0xA82208))] };
    shaded(dc, at(7.5, 5.0 + most - high, 9.0, high, 1.4), &full)?;
    // The light along its left side.
    fill(dc, at(8.3, 5.0, 2.0, most, 1.0), Color { A: 110, ..WHITE })
}

/// The hands' colour.
pub const HAND: Color = rgb(0x2B4A56);

/// The face of the clock, `side` px across: a ring of metal, a mark for each minute, and glass over all.
pub fn face(dc: &Context, side: f32) -> Result<()> {
    let k = side / 24.0;
    let round = |by: f32| Shape { x: by * k, y: by * k, w: side - 2.0 * by * k, h: side - 2.0 * by * k, r: side };
    for (by, colours) in [
        (0.0, [(0.0, rgb(0x9BA5AC)), (1.0, rgb(0x6E7A82))]),
        (0.2, [(0.0, rgb(0xFFFFFF)), (1.0, rgb(0xA9B4BB))]),
        (0.9, [(0.0, rgb(0x8E9AA2)), (1.0, rgb(0xF4F7F8))]),
        (1.2, [(0.0, rgb(0xD3DCE0)), (1.0, rgb(0xFBFCFD))]),
    ] {
        shaded(dc, round(by), &colours)?;
    }
    // The minutes: every fifth is longer, and every fifteenth the longest. All one drawing.
    let mut marks = String::new();
    for n in 0..60 {
        let (sin, cos) = (n as f32 * std::f32::consts::TAU / 60.0).sin_cos();
        let (long, half) = if n % 15 == 0 { (1.5, 0.13) } else if n % 5 == 0 { (1.1, 0.1) } else { (0.35, 0.07) };
        let at = |far: f32, aside: f32| format!("{:.3} {:.3}", 12.0 + sin * far + cos * aside, 12.0 - cos * far + sin * aside);
        marks += &format!("M{}L{}L{}L{}z", at(10.0, -half), at(10.0, half), at(10.0 - long, half), at(10.0 - long, -half));
    }
    logo(dc, &marks, (0.0, 0.0), side, rgb(0x4B7D92))?;
    // The light on the glass: all of it but what a curve cuts from the left's middle to the right's.
    logo(dc, "M1.4 12.6A10.6 10.6 0 0 1 22.6 11C17 8.6 8 9.4 1.4 12.6z", (0.0, 0.0), side, Color { A: 120, ..WHITE })
}

/// Five bars that say how good the signal is, of 0 to 4, in a square of `side` px.
pub fn bars(dc: &Context, (x, y): (f32, f32), side: f32, good: u8) -> Result<()> {
    let k = side / 24.0;
    (0..5u8).try_for_each(|n| {
        let high = 5.0 + 4.5 * f32::from(n);
        let at = Shape { x: x + (1.0 + 4.6 * f32::from(n)) * k, y: y + (23.0 - high) * k, w: 3.6 * k, h: high * k, r: 0.0 };
        let [top, end] = if n <= good { [rgb(0x8FD88A), rgb(0x2C8C34)] } else { [rgb(0xE8E8E8), rgb(0xBDBDBD)] };
        shaded(dc, at, &[(0.0, top), (1.0, end)])
    })
}

#[cfg(test)]
mod tests;
