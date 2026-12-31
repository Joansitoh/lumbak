//! What Windows 7's bar has (docs/WINDOWS7.md), and Vista's some of (docs/VISTA.md): the Start orb; the frames of glass around open apps, one behind
//! another for several windows; the light that comes on under the pointer in the colour of an app's icon and goes along
//! with it; the darker ends of the bar; its flag; and the small sheet of glass at its end.
//!
//! The orb and the flag are painted, once; all the rest are gradients of the compositor's on boxes it moves and fades. A
//! move of the pointer is one new target for a spring, and nothing is painted for it.
use super::{CLEAR, ink};
use crate::bar::looks::flat::Flat;
use crate::bar::looks::skin::Skin;
use crate::bar::*;
use lumbak_compose::{ACROSS, Coat, DOWN, Glow, ball, logo, shaded};
use lumbak_core::aero::{FRAMES, frames};
use lumbak_core::flat::Row as Places;

/// How long a light takes to come or go, and a frame, ms.
const LIT: i64 = 250;
const FAST: i64 = 100;

/// The frame of an open app: whiter at its top left corner.
const OPEN: Coat = Coat {
    ramp: &[(0.0, ink(205, 0xF0F2F4)), (0.42, ink(150, 0xDBE0E5)), (0.75, ink(97, 0xA8B5BF)), (1.0, ink(67, 0x6E8594))],
    to: (0.25, 0.49),
    line: ink(170, 0x05080C),
    inner: ink(150, 0xF4F6F8),
    page: None,
};
/// What the one in front has over that, inside its dark line; and a pressed one.
const FRONT: Coat = Coat { ramp: &[(0.0, ink(128, 0xFFFFFF)), (0.6, ink(100, 0xFFFFFF)), (1.0, ink(128, 0xFFFFFF))], to: DOWN, line: ink(200, 0xFFFFFF), inner: CLEAR, page: None };
const PRESSED: Coat = Coat { ramp: &[(0.0, ink(130, 0x0A1622)), (0.2, ink(84, 0x0A1622)), (1.0, ink(40, 0x0A1622))], to: DOWN, line: ink(90, 0x05080C), inner: CLEAR, page: None };
/// The end of a frame behind another one.
const BEHIND: Coat = Coat { ramp: &[(0.0, ink(190, 0xE6EAEE)), (0.5, ink(120, 0xC4CFD8)), (1.0, ink(120, 0xC4CFD8))], to: DOWN, line: ink(170, 0x05080C), inner: CLEAR, page: None };
/// How far something of an app is, behind its icon: it goes on, it waits, it failed. And the button of one that asks for the user.
pub(in crate::bar) const DONE: [Coat; 3] = [
    Coat { ramp: &[(0.0, ink(190, 0xDDF7D2)), (0.45, ink(178, 0x93DB80)), (0.46, ink(178, 0x3FB52A)), (1.0, ink(200, 0x8BEA78))], to: DOWN, line: CLEAR, inner: CLEAR, page: None },
    Coat { ramp: &[(0.0, ink(200, 0xFFF9D0)), (0.45, ink(188, 0xF6E376)), (0.46, ink(188, 0xE3C116)), (1.0, ink(205, 0xFFF08A))], to: DOWN, line: CLEAR, inner: CLEAR, page: None },
    Coat { ramp: &[(0.0, ink(195, 0xFBD9D3)), (0.45, ink(184, 0xEE8F82)), (0.46, ink(184, 0xD23422)), (1.0, ink(200, 0xFF9484))], to: DOWN, line: CLEAR, inner: CLEAR, page: None },
];
pub(in crate::bar) const ASKS: Coat = Coat { ramp: &[(0.0, ink(245, 0xFFEFCB)), (0.45, ink(235, 0xF8C870)), (0.46, ink(240, 0xEDA63C)), (1.0, ink(250, 0xFFCB20))], to: DOWN, line: ink(200, 0xFFFBE6), inner: CLEAR, page: None };
/// Under the pointer, or under what a panel came out of, among the icons at the right.
pub(in crate::bar) const HOT: Coat = Coat { ramp: &[(0.0, ink(110, 0xFFFFFF)), (0.48, ink(58, 0xFFFFFF)), (0.481, ink(26, 0xFFFFFF)), (1.0, ink(64, 0xFFFFFF))], to: DOWN, line: ink(130, 0xFFFFFF), inner: CLEAR, page: None };
/// The desktop's strip.
const STRIP: Coat = Coat {
    ramp: &[(0.0, ink(200, 0xC3C5C5)), (0.05, ink(164, 0x858A8D)), (0.22, ink(130, 0x3A464E)), (0.23, ink(118, 0x0C151C)), (0.5, ink(109, 0x0E1920)), (0.92, ink(56, 0x28445B)), (1.0, ink(56, 0x28445B))],
    to: DOWN,
    line: ink(140, 0x090E14),
    inner: ink(136, 0x61696E),
    page: None,
};
const STRIP_HOT: Coat = Coat { ramp: &[(0.0, ink(150, 0xFFFFFF)), (0.22, ink(100, 0xFFFFFF)), (0.23, ink(60, 0xFFFFFF)), (1.0, ink(110, 0xFFFFFF))], to: DOWN, line: ink(160, 0xFFFFFF), inner: CLEAR, page: None };
/// The bar's ends are darker: at the left as far as Start, at the right from a little before the icons.
const DARK: Color = ink(57, 0);
const END: Coat = Coat { ramp: &[(0.0, DARK), (0.5, DARK), (1.0, CLEAR)], to: ACROSS, line: CLEAR, inner: CLEAR, page: None };
const BEGIN: Coat = Coat { ramp: &[(0.0, CLEAR), (1.0, DARK)], to: ACROSS, line: CLEAR, inner: CLEAR, page: None };
const LEFT: f32 = 100.0;
const RIGHT: f32 = 35.0;
/// The bar's edge: a dark line and a light one.
const EDGE: [Color; 2] = [ink(173, 0x04070A), ink(132, 0xCED6DC)];
const EDGE_VISTA: [Color; 2] = [ink(221, 0x3E4042), ink(200, 0xC2C6C8)];
/// How round a button is, how far the light goes from the pointer to each side, and how much of a frame an app that isn't
/// open has around it under the pointer.
const ROUND: f32 = 2.0;
const REACH: f32 = 72.0;
const MAYBE: f32 = 0.55;
/// The box of light on an icon of the tray or a sign, half way down the bar.
const BOX: f32 = 22.0;

/// The orb: where the middle of the ball is on its button, and half of it across.
const ORB: (f32, f32, f32) = (27.0, 20.0, 18.0);
/// Vista's is bigger than its bar and stands out of it: so far, with its light.
const BIG: (f32, f32, f32) = (30.0, 18.0, 21.0);
const OUT: f32 = 6.0;
/// Its flag, in a square of 24 with its corner so far from the ball's middle: four panes in the wind.
const FLAG: (f32, f32) = (-11.4, -12.1);
const PANES: [(&str, Color, Color); 4] = [
    ("M3.6 2.6C6.3 1.2 9.2 1.2 12 2.6L10.4 10.6C7.6 9.2 4.7 9.2 2 10.6Z", ink(255, 0xD9502A), ink(255, 0xF2A33A)),
    ("M13.5 3.4C16.3 4.8 19.2 4.8 22 3.4L20.4 11.4C17.6 12.8 14.7 12.8 11.9 11.4Z", ink(255, 0x5DA445), ink(255, 0xBBD86E)),
    ("M1.7 12.2C4.4 10.8 7.3 10.8 10.1 12.2L8.5 20.2C5.7 18.8 2.8 18.8 .1 20.2Z", ink(255, 0x2F8FD6), ink(255, 0x9CD0F3)),
    ("M11.6 13C14.4 14.4 17.3 14.4 20.1 13L18.5 21C15.7 22.4 12.8 22.4 10 21Z", ink(255, 0xF6B021), ink(255, 0xFDE58C)),
];

pub(in crate::bar) struct Aero {
    /// As it is, with the pointer on it, and pressed or with its menu out: the last two over the first.
    orb: [Surface; 3],
    glows: [Glow; 3],
    turn: usize,
    /// The one of `glows` that is on, for the light to go where the pointer does; and where that is on the bar.
    lit: bool,
    at: f32,
    /// What holds it where it is bigger than the bar, in px of that: where its middle is and half of it across.
    ball: Option<(Glass, (f32, f32, f32))>,
    /// The user has another mark in its place.
    gone: bool,
    hangs: bool,
    /// Only 7's: the dark of the right end, where it begins and the rest of it; and the strip's light.
    ends: Option<[Plate; 2]>,
    strip: Option<Plate>,
    _still: Vec<Plate>,
}

/// The orb with its middle there, `r` px from it to its edge; `lit` it has more light, `down` less. `vista`: in a black ring, and darker.
pub(in crate::bar) fn orb(dc: &Context, (x, y, r): (f32, f32, f32), vista: bool, lit: bool, down: bool) -> Result<()> {
    // (Drawn as big as Windows 7's.)
    let scale = r / ORB.2;
    let round = |r: f32| Shape { x: x - r, y: y - r, w: 2.0 * r, h: 2.0 * r, r };
    if lit {
        ball(dc, round(r + 2.0 * scale), (0.5, 0.5), &[(0.0, ink(255, 0x9FE4FF)), (0.86, ink(200, 0x9FE4FF)), (1.0, ink(0, 0x9FE4FF))])?;
    }
    // A ring of light, a dark one, and the ball: grey glass over deep blue, with a hard edge between.
    if vista {
        fill(dc, round(r + 0.4 * scale), ink(120, 0x05080C))?;
        fill(dc, round(r - 0.2 * scale), ink(255, 0x0B1218))?;
    } else {
        fill(dc, round(r + 0.6 * scale), ink(110, 0xD6E6F2))?;
        fill(dc, round(r - 0.4 * scale), ink(255, 0x0A4470))?;
    }
    let ball_at = round(r - if vista { 1.9 } else { 1.4 } * scale);
    let glass = if vista {
        [(0.0, ink(255, 0xEFF5F8)), (0.16, ink(255, 0xB4C2CC)), (0.43, ink(255, 0x6F8896)), (0.45, ink(255, 0x0A3856)), (0.75, ink(255, 0x064E78)), (1.0, ink(255, 0x0A8CC0))]
    } else {
        [(0.0, ink(255, 0xD3E3EE)), (0.2, ink(255, 0x9FB6C6)), (0.44, ink(255, 0x44708D)), (0.47, ink(255, 0x03436F)), (0.75, ink(255, 0x04517F)), (1.0, ink(255, 0x0A78AE))]
    };
    shaded(dc, ball_at, &glass)?;
    ball(dc, ball_at, (0.5, 1.0), &[(0.0, ink(255, 0x05EEFF)), (0.22, ink(235, 0x0AC4EE)), (0.5, ink(120, 0x0B86BC)), (0.8, ink(0, 0x0B86BC))])?;
    if lit {
        let [much, some, little] = if vista { [120, 84, 60] } else { [190, 120, 70] };
        ball(dc, ball_at, (0.5, 0.5), &[(0.0, ink(much, 0xE8FBFF)), (0.6, ink(some, 0x9FE6FF)), (1.0, ink(little, 0x9FE6FF))])?;
    }
    let (fx, fy) = (x + FLAG.0 * scale, y + (FLAG.1 - if vista { 2.4 } else { 0.0 }) * scale);
    for (path, dark, light) in PANES {
        // (A dark line around, and a lighter pane in a darker one: the light of a gradient, with no brush for each.)
        logo(dc, path, (fx - 0.5 * scale, fy - 0.5 * scale), 25.0 * scale, ink(110, 0x05223A))?;
        logo(dc, path, (fx, fy), 24.0 * scale, dark)?;
        let _ = light;
    }
    ball(dc, Shape { x: fx + 3.0 * scale, y: fy + 3.0 * scale, w: 17.0 * scale, h: 17.0 * scale, r: 0.0 }, (0.5, 0.5), &[(0.0, ink(150, 0xFFFDE8)), (0.5, ink(70, 0xFFFDE8)), (1.0, ink(0, 0xFFFDE8))])?;
    if down {
        fill(dc, round(r - 0.4 * scale), ink(96, 0x02101C))?;
    }
    Ok(())
}

/// The flag of the notifications, white; with none there its cloth is only just seen.
pub(in crate::bar) fn flag(on: &Surface, scale: f32, some: bool) -> Result<()> {
    let ((w, h), px) = (on.size(), |v: f32| (v * scale).round());
    let (x, y) = (((w as f32 - px(13.0)) / 2.0).round(), ((h as f32 - px(14.0)) / 2.0).round());
    let cloth = Color { A: if some { 255 } else { 120 }, ..WHITE };
    on.paint(|dc| {
        let slab = |left: f32, top: f32, w: f32, h: f32, grown: f32, tint| fill(dc, Shape { x: x + px(left) - grown, y: y + px(top) - grown, w: px(w) + 2.0 * grown, h: px(h) + 2.0 * grown, r: 0.0 }, tint);
        // (A dark line around all of it first, to be seen on any glass.)
        for (grown, pole, tint) in [(px(1.0), ink(90, 0x10202E), ink(90, 0x10202E)), (0.0, WHITE, cloth)] {
            slab(0.0, 0.0, 2.0, 14.0, grown, pole)?;
            slab(3.0, 1.0, 5.0, 7.0, grown, tint)?;
            slab(8.0, 2.0, 5.0, 6.0, grown, tint)?;
        }
        Ok(())
    })
}

impl Aero {
    /// On that ground, `wide` x `high` px, under all that comes on it later. The lights come over the frames.
    pub fn new(engine: &Engine, painter: &Painter, screen: &Screen, ground: &Glass, skin: &Skin, (wide, high): (f32, f32)) -> Result<Aero> {
        let (scale, hangs, vista) = (screen.scale, screen.edge == Edge::Top, skin.titled());
        let px = |v: f32| (v * scale).round();
        let hold = |plate: Plate| -> Result<Plate> {
            ground.hold(plate.visual())?;
            Ok(plate)
        };
        let coated = |x: f32, w: f32, coat| Plate::new(painter, Shape { x, y: 0.0, w, h: high, r: 0.0 }, CLEAR)?.coated(coat);
        let mut still = Vec::new();
        let ends = if vista { None } else {
            still.push(hold(coated(0.0, px(LEFT), &END)?)?);
            Some([hold(coated(wide - px(RIGHT), px(RIGHT), &BEGIN)?)?, hold(Plate::new(painter, Shape { x: wide, y: 0.0, w: 0.0, h: high, r: 0.0 }, DARK)?)?])
        };
        // (The side of the bar that is away from the edge of the screen.)
        for (n, tint) in (if vista { EDGE_VISTA } else { EDGE }).into_iter().enumerate() {
            still.push(hold(Plate::new(painter, Shape { x: 0.0, y: if hangs { high - 1.0 - n as f32 } else { n as f32 }, w: wide, h: 1.0, r: 0.0 }, tint)?)?);
        }
        let strip = if vista { None } else {
            still.push(hold(coated(wide - px(15.0), px(15.0), &STRIP)?)?);
            let inside = Shape { x: wide - px(15.0) + 1.0, y: 1.0, w: px(15.0) - 2.0, h: high - 2.0, r: 0.0 };
            Some(hold(Plate::new(painter, inside, CLEAR)?.coated(&STRIP_HOT)?.hidden()?)?)
        };
        // (Seen from the bar: one at the top has it standing out of its foot.)
        let ball = if vista { Some((BIG.0 * scale, if hangs { high - BIG.1 * scale } else { BIG.1 * scale }, BIG.2 * scale)) } else { None };
        let ball = ball.map(|at| Ok::<_, windows::core::Error>((Glass::bare(engine, screen, screen.turn(Shape { x: 0.0, y: screen.deep() + px(8.0), w: 2.0 * px(BIG.0), h: high + px(OUT), r: 0.0 }))?, at))).transpose()?;
        let made = |lit: bool, down: bool| -> Result<Surface> {
            let (on, at) = match &ball {
                Some((holder, (x, y, r))) => {
                    let on = Surface::new(painter, 2 * px(BIG.0) as u32, (high + px(OUT)) as u32)?;
                    holder.hold(on.visual())?;
                    (on, (*x, if hangs { *y } else { y + px(OUT) }, *r))
                }
                None => {
                    let on = Surface::new(painter, px(54.0) as u32, high as u32)?;
                    ground.hold(on.visual())?;
                    (on, (ORB.0 * scale, ORB.1 * scale, ORB.2 * scale))
                }
            };
            on.paint(|dc| orb(dc, at, vista, lit, down))?;
            if lit || down {
                on.visual().SetOpacity(0.0)?;
            }
            Ok(on)
        };
        let orb = [made(false, false)?, made(true, false)?, made(false, true)?];
        // (Inside of the frame's dark line, as all that comes over it.)
        let glow = || Glow::new(painter, (px(60.0) - 2.0, high - 2.0), px(ROUND) - 1.0, 2.0 * px(REACH));
        Ok(Aero { orb, ball, gone: false, hangs, glows: [glow()?, glow()?, glow()?], turn: 0, lit: false, at: 0.0, ends, strip, _still: still })
    }

    /// What is lit under the pointer, over the frames of the apps.
    pub fn lights(&self) -> impl Iterator<Item = &Glow> {
        self.glows.iter()
    }

    /// The bar is there: an orb bigger than it goes along; and the right end is dark from a little before the first thing there.
    pub fn lay(&self, row: &Places, bar: Shape) -> Result<()> {
        if let Some((ball, _)) = &self.ball {
            let out = ball.to().h - bar.h;
            ball.go(Shape { x: bar.x, y: if self.hangs { bar.y } else { bar.y - out }, ..ball.to() })?;
        }
        let Some([begin, rest]) = &self.ends else { return Ok(()) };
        let (x, w, h) = (row.tray.x, begin.to().w, begin.to().h);
        begin.go(Shape { x: x - w, ..begin.to() })?;
        rest.go(Shape { x, y: 0.0, w: row.strip.end() - x, h, r: 0.0 })
    }

    /// Whether that point of the bar's is on what of the orb is out of it.
    pub fn out(&self, x: f32, y: f32) -> bool {
        !self.gone && self.ball.as_ref().is_some_and(|(ball, at)| (y < 0.0 || y >= ball.to().h - (OUT / BIG.0 * at.0).round()) && (x - at.0).hypot(y - at.1) <= at.2)
    }

    /// And a box with that, on a bar that is there.
    pub fn beyond(&self, bar: Shape) -> Option<Shape> {
        let (_, (x, y, r)) = self.ball.as_ref().filter(|_| !self.gone)?;
        let far = if self.hangs { y + r - bar.h } else { r - y }.max(0.0);
        // (As wide as the ball is where the bar ends.)
        let half = (r * r - (r - far) * (r - far)).max(0.0).sqrt();
        Some(Shape { x: bar.x + x - half, y: if self.hangs { bar.y + bar.h } else { bar.y - far }, w: 2.0 * half, h: far, r: 0.0 })
    }

    /// An orb bigger than the bar is over what came after it: the Start menu's foot.
    pub fn raise(&self) -> Result<()> {
        self.ball.as_ref().map_or(Ok(()), |(ball, _)| ball.raise())
    }

    /// The orb with the pointer on it, or pressed, or with its menu out.
    pub fn start(&self, hot: bool, down: bool) -> Result<()> {
        if self.gone {
            return Ok(());
        }
        self.orb[1].fade(if hot && !down { 1.0 } else { 0.0 })?;
        self.orb[2].fade(if down { 1.0 } else { 0.0 })
    }

    /// Another mark is in its place, or it is back.
    pub fn replace(&mut self, by: bool) -> Result<()> {
        self.gone = by;
        self.orb[0].fade(if by { 0.0 } else { 1.0 })?;
        self.orb[1..].iter().try_for_each(|orb| orb.fade(0.0))
    }

    pub fn desktop(&self, much: f32) -> Result<()> {
        self.strip.as_ref().map_or(Ok(()), |strip| strip.show(much, LIT))
    }
}

impl Bar {
    /// The box of light of a thing, on a stretch of the bar: around the icon or the sign, or along the words.
    pub(in crate::bar) fn boxed(&self, at: Shape, on: Hit) -> Shape {
        let px = |v: f32| self.px(v);
        let small = match on {
            Hit::Tray(_) | Hit::Arrow | Hit::Sign(_) | Hit::Notes | Hit::Switch => true,
            Hit::Desktop => self.titled(),
            Hit::App(n) => self.titled() && self.shown.get(n).is_some_and(|app| app.1.count == 0),
            _ => false,
        };
        match on {
            _ if small => {
                let side = px(BOX).min(at.w);
                // (Vista's arrow has a round one.)
                let (side, r) = if on == Hit::Arrow && self.titled() { (px(18.0), px(9.0)) } else { (side, px(ROUND)) };
                Shape { x: at.x + ((at.w - side) / 2.0).round(), y: ((at.h - side) / 2.0).round(), w: side, h: side, r }
            }
            Hit::Turn(_) => at,
            Hit::App(_) => Shape { r: px(ROUND), ..at },
            _ => Shape { y: px(4.0), h: at.h - 2.0 * px(4.0), r: px(ROUND), ..at },
        }
    }
}


/// What lies in a frame, not on its line.
fn inside(at: Shape) -> Shape {
    Shape { x: at.x + 1.0, y: at.y + 1.0, w: at.w - 2.0, h: at.h - 2.0, r: (at.r - 1.0).max(0.0) }
}

impl Bar {
    /// The pointer is there: the light that is on goes along.
    pub(in crate::bar) fn trail(&mut self, x: f32) -> Result<()> {
        // (Vista's stays where it is.)
        if self.titled() {
            return Ok(());
        }
        let left = match self.flat.as_ref().and_then(|f| f.lit.0) {
            Some(Hit::App(n)) => self.tile_at(n),
            _ => 0.0,
        };
        let Some(a) = self.flat.as_mut().and_then(|f| f.aero.as_mut()) else { return Ok(()) };
        a.at = x;
        if a.lit { a.glows[a.turn].follow(x - left) } else { Ok(()) }
    }

    /// The pointer went from one thing of the bar to another (or off it), or the button went down or came up there.
    pub(in crate::bar) fn light_up(&mut self, was: Option<Hit>, on: Option<Hit>, down: bool) -> Result<()> {
        let vista = self.titled();
        let spot = match on {
            Some(Hit::App(n)) if vista && self.shown.get(n).is_none_or(|app| app.1.count == 0) => None,
            Some(Hit::App(n)) if was != on => Some((self.tile_to(n), n)),
            _ => None,
        };
        let inner = self.titled_inner();
        let Some(f) = &mut self.flat else { return Ok(()) };
        let out = f.from == Some(Hit::Start);
        let Some(a) = &mut f.aero else { return Ok(()) };
        if was != on {
            if std::mem::take(&mut a.lit) {
                a.glows[a.turn].show(0.0, LIT)?;
            }
            if let Some((at, n)) = spot {
                let hue = f.hues.get(n).copied().unwrap_or(lumbak_core::aero::PALE);
                a.turn = (a.turn + 1) % a.glows.len();
                a.lit = true;
                let light = &a.glows[a.turn];
                light.raise()?;
                if vista {
                    light.fit((inner.w, inner.h), inner.w)?;
                    light.put((at.0 + inner.x, at.1 + inner.y), inner.w / 2.0, titles::BLUE)?;
                } else {
                    light.put((at.0 + 1.0, at.1 + 1.0), a.at - at.0, Color { A: 255, R: hue[0], G: hue[1], B: hue[2] })?;
                }
                light.show(1.0, FAST)?;
            }
        }
        if was == Some(Hit::Start) || on == Some(Hit::Start) {
            let hot = on == Some(Hit::Start);
            a.start(hot, out || hot && down)?;
        }
        if was == Some(Hit::Desktop) || on == Some(Hit::Desktop) {
            a.desktop(if on != Some(Hit::Desktop) { 0.0 } else if down { 0.45 } else { 1.0 })?;
        }
        Ok(())
    }

    /// The plates of an app that has just come: the ends of the frames behind, its own, what the one in front has over
    /// it, and a pressed one. None is seen until [`Bar::framed`] says so.
    pub(in crate::bar) fn new_frame(&self, painter: &Painter, f: &Flat, (left, top): (f32, f32)) -> Result<Vec<Plate>> {
        let (wide, high) = (self.px(self.button()), self.px(self.high()));
        let at = |s: lumbak_core::flat::Span| Shape { x: left + s.x, y: top, w: s.w, h: high, r: self.px(ROUND) };
        let [first, one, two] = frames(1, wide, self.screen.scale);
        [(at(two), &BEHIND), (at(one), &BEHIND), (at(first), &OPEN), (inside(at(first)), &FRONT), (inside(at(first)), &PRESSED)]
            .into_iter()
            .map(|(at, coat)| {
                let plate = Plate::new(painter, at, CLEAR)?.coated(coat)?.hidden()?;
                f.rows.hold_mark(&plate)?;
                Ok(plate)
            })
            .collect()
    }

    /// The frames of app `i` are as its windows ask, and its icon is in the middle of the first of them.
    pub(in crate::bar) fn framed(&self, f: &Flat, i: usize, marks: Marks) -> Result<()> {
        let Some([two, one, open, front, pressed]) = self.marks.get(i).map(Vec::as_slice) else { return Ok(()) };
        let (hot, wide, left) = (f.lit.0 == Some(Hit::App(i)), self.px(self.button()), self.tile_at(i));
        let down = hot && f.lit.1;
        let places = frames(marks.count, wide, self.screen.scale);
        for (plate, s) in [(two, places[2]), (one, places[1]), (open, places[0])] {
            plate.go(Shape { x: left + s.x, w: s.w, ..plate.to() })?;
        }
        for plate in [front, pressed] {
            plate.go(Shape { x: left + 1.0, w: places[0].w - 2.0, ..plate.to() })?;
        }
        let shows = |on: bool| if on { 1.0 } else { 0.0 };
        two.show(shows(marks.count >= FRAMES), LIT)?;
        one.show(shows(marks.count > 1), LIT)?;
        open.show(if marks.count > 0 { 1.0 } else if hot { MAYBE } else { 0.0 }, LIT)?;
        front.show(shows(marks.front.is_some() && !down), LIT)?;
        pressed.show(shows(down), FAST)?;
        self.tiles.get(i).map_or(Ok(()), |tile| tile.lean(((places[0].w - wide) / 2.0).round()))
    }
}

#[cfg(test)]
mod tests {
    use super::seen::{SIZE, Seen};
    use super::*;
    use lumbak_compose::Shot;
    use lumbak_core::settings::Look;

    /// A colour of the user's is the bar's too, and 8.1's, without another bar.
    #[test]
    fn the_glass_goes_to_another_accent() -> Result<()> {
        for (look, name) in [(Look::Windows7, "bar-accent"), (Look::Windows81, "81-accent")] {
            let mut trial = Seen::new(look, false, 1.0)?;
            let at = (450, SIZE.1 - 20);
            let was = trial.seen(name)?.at(at.0, at.1);
            accent::follow(lumbak_core::accent::Accent::Fixed([200, 40, 40]), true);
            trial.bar.recolour()?;
            let is = trial.seen(name)?.at(at.0, at.1);
            // (Blue, green, red.)
            assert!(is[2] > was[2] && is[0] < was[0], "{name}: {was:?} {is:?}");
            accent::follow(lumbak_core::accent::Accent::Own, true);
        }
        Ok(())
    }

    /// How much more of its red than of its blue a px has.
    fn warm(seen: &Shot, x: f32, y: i32) -> i32 {
        let [b, _, r, _] = seen.at(x as i32, y);
        i32::from(r) - i32::from(b)
    }

    #[test]
    fn the_light_is_of_the_icons_colour_under_the_pointer_and_goes_with_it() -> Result<()> {
        let mut trial = Seen::new(Look::Windows7, false, 1.0)?;
        let (middle, foot) = (trial.bar.middle(Hit::App(1)), SIZE.1 - 4);
        let still = trial.seen("bar-still")?;
        assert!(warm(&still, middle, foot) < -40);
        trial.point(Hit::App(1), 20.0)?;
        let right = trial.seen("bar-hot-right")?;
        assert!(warm(&right, middle - 26.0, SIZE.1 - 12) > warm(&still, middle - 26.0, SIZE.1 - 12) + 40, "the orange one is lit in orange");
        trial.point(Hit::App(1), -20.0)?;
        let left = trial.seen("bar-hot-left")?;
        assert!(left.at(middle as i32 - 26, foot)[0] > right.at(middle as i32 - 26, foot)[0] + 20, "and whitest under the pointer");
        assert_eq!(left.at(trial.bar.middle(Hit::App(2)) as i32, foot), still.at(trial.bar.middle(Hit::App(2)) as i32, foot), "its neighbour is not");
        Ok(())
    }

    #[test]
    fn the_app_in_front_is_whiter_and_stands_before_its_other_windows() -> Result<()> {
        let mut trial = Seen::new(Look::Windows7, false, 1.0)?;
        trial.show(5)?;
        trial.point(Hit::Start, 0.0)?;
        let seen = trial.seen("bar-front-stack")?;
        let (one, all) = (trial.bar.span(Hit::App(2)).ok_or(windows::Win32::Foundation::E_FAIL)?, trial.bar.span(Hit::App(3)).ok_or(windows::Win32::Foundation::E_FAIL)?);
        let y = SIZE.1 - 20;
        let bright = |x: f32| seen.at(x as i32, y).iter().take(3).map(|v| i32::from(*v)).sum::<i32>();
        assert!(bright(all.x + 45.0) > bright(one.x + 52.0) + 100, "{} {}", bright(all.x + 45.0), bright(one.x + 52.0));
        // The first frame's dark line, the light of the next one, its line, the last one and the end.
        let edges = [51.0, 53.0, 55.0, 57.0, 59.0].map(|x| bright(all.x + x));
        assert!(edges[1] > edges[0] + 100 && edges[1] > edges[2] + 100 && edges[3] > edges[4] + 100, "{edges:?}");
        Ok(())
    }

    /// On a bar at the top and at another scale: its edge is at its foot, everything is under the pointer where it is
    /// seen, and what is lit comes and goes.
    #[test]
    fn it_is_whole_at_the_top_and_at_another_scale() -> Result<()> {
        let mut trial = Seen::new(Look::Windows7, true, 1.5)?;
        for on in [Hit::Start, Hit::App(0), Hit::App(3), Hit::Arrow, Hit::Tray(0), Hit::Notes, Hit::Sign(1), Hit::Clock, Hit::Desktop] {
            let at = (trial.bar.middle(on), 30.0);
            assert!(trial.bar.hit(at.0, at.1) == Some(on), "{}", at.0);
            trial.bar.point(Some(at))?;
        }
        let seen = trial.seen("bar-top")?;
        let y = |y: i32| i32::from(seen.at(420, y)[1]);
        assert!(y(58) > y(56) + 20 && y(59) < y(58) - 60, "{} {} {}", y(56), y(58), y(59));
        Ok(())
    }

    /// Every kind of thing that comes out of it is seen beside it, and not on it.
    #[test]
    fn a_name_and_the_pictures_stand_off_the_bar() -> Result<()> {
        let mut trial = Seen::new(Look::Windows7, false, 1.0)?;
        for (name, windows) in [("bar-name", &[][..]), ("bar-pictures", &[(4, "A made-up window"), (5, "Another one"), (6, "A third")][..])] {
            trial.bar.peek(&trial.engine, &trial.painter, Some((Hit::App(3), "Made up")), windows)?;
            trial.seen(name)?;
            let foot = trial.bar.peek.as_ref().map(|p| p.at.y + p.at.h);
            assert_eq!(foot, Some(trial.bar.ground().y - 8.0));
        }
        Ok(())
    }
}
