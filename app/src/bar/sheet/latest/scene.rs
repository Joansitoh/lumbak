//! The scenes of what is new: likenesses of the bar's own things, painted here and brought in by the compositor one after
//! another. All in them is made up. Measures are at 100 %, from the scene's corner.
use super::*;
use crate::bar::start::templates;
use lumbak_compose::{Level, Ring, Swing, ball, mark, shaded};
use lumbak_core::blocks::Style;
use lumbak_core::mail::marks;

type Box4 = [f32; 4];

/// The ways of writing in the scenes and under them.
pub(super) struct Ink {
    pub big: Text,
    pub line: Text,
    pub bold: Text,
    small: Text,
    fine: Text,
    huge: Text,
    sign: Text,
    little: Text,
    large: Text,
}

impl Ink {
    pub fn new(painter: &Painter, scale: f32) -> Result<Ink> {
        let px = |v: f32| (v * scale).round();
        Ok(Ink {
            big: Text::new(painter, px(22.0), 600, WHITE)?,
            line: Text::new(painter, px(14.0), 400, Color { A: 200, ..WHITE })?,
            bold: Text::new(painter, px(14.0), 600, WHITE)?,
            small: Text::new(painter, px(11.5), 600, WHITE)?,
            fine: Text::new(painter, px(12.0), 400, WHITE)?,
            huge: Text::new(painter, px(24.0), 600, WHITE)?,
            sign: Text::glyphs(painter, px(16.0), WHITE)?,
            little: Text::glyphs(painter, px(11.0), WHITE)?,
            large: Text::glyphs(painter, px(34.0), WHITE)?,
        })
    }
}

const fn rgb(hex: u32) -> Color {
    Color { A: 255, R: (hex >> 16) as u8, G: (hex >> 8) as u8, B: hex as u8 }
}

const fn pale(part: u8) -> Color {
    Color { A: part, ..WHITE }
}

/// What a panel is made of here, and what is on it.
const PANEL: Color = Color { A: 255, R: 20, G: 23, B: 34 };
const DIM: Color = pale(150);

/// The hand that paints one thing, from its own corner.
struct Art<'a> {
    dc: &'a Context,
    k: f32,
    ink: &'a Ink,
    /// How wide what it paints on is, px: nothing written is cut.
    #[cfg(test)]
    wide: f32,
}

impl Art<'_> {
    fn at(&self, [x, y, w, h]: Box4, r: f32) -> Shape {
        let px = |v: f32| (v * self.k).round();
        Shape { x: px(x), y: px(y), w: px(w), h: px(h), r: px(r) }
    }

    fn block(&self, at: Box4, r: f32, tint: Color) -> Result<()> {
        fill(self.dc, self.at(at, r), tint)
    }

    /// From one colour at the top to another at the foot.
    fn shade(&self, at: Box4, r: f32, from: u32, to: u32) -> Result<()> {
        shaded(self.dc, self.at(at, r), &[(0.0, rgb(from)), (1.0, rgb(to))])
    }

    /// A panel, with the light on its edge.
    fn card(&self, at: Box4, r: f32) -> Result<()> {
        self.block(at, r, pale(46))?;
        let [x, y, w, h] = at;
        self.block([x + 1.0, y + 1.0, w - 2.0, h - 2.0], r - 1.0, PANEL)
    }

    /// Words from `x`, their middle at `y`.
    fn left(&self, pen: &Text, what: &str, x: f32, y: f32, tint: Color) -> Result<()> {
        let (_w, h) = pen.measure(what)?;
        #[cfg(test)]
        assert!(crate::lang::fits(what, _w / self.k, (_w / self.k + 2.0 * x.min(0.0)).min((self.wide + 1.0) / self.k - x).max(1.0)), "{what} is cut: {} of {}", x + _w / self.k, self.wide / self.k);
        pen.tinted(tint).draw(self.dc, what, (x * self.k).round(), (y * self.k - h / 2.0).round(), f32::MAX)
    }

    /// Words, or a sign, with their middle there.
    fn mid(&self, pen: &Text, what: &str, x: f32, y: f32, tint: Color) -> Result<()> {
        let w = pen.measure(what)?.0;
        self.left(pen, what, x - w / self.k / 2.0, y, tint)
    }

    /// An app's icon, so big, with its middle there.
    fn app(&self, (tint, sign): App, (x, y): (f32, f32), side: f32) -> Result<()> {
        self.block([x - side / 2.0, y - side / 2.0, side, side], side * 0.28, rgb(tint))?;
        let small = side < 30.0;
        // (Too small for a sign, it is only its colour and a mark.)
        if side < 20.0 {
            return self.block([x - side * 0.2, y - side * 0.2, side * 0.4, side * 0.4], side * 0.12, pale(210));
        }
        self.mid(if small { &self.ink.little } else { &self.ink.sign }, sign, x, y, WHITE)
    }

    /// Whose something is: a letter in its circle, from its middle and so big.
    fn round(&self, pen: &Text, letter: &str, (x, y, side): (f32, f32, f32), tint: u32) -> Result<()> {
        self.block([x - side / 2.0, y - side / 2.0, side, side], side / 2.0, rgb(tint))?;
        self.mid(pen, letter, x, y, WHITE)
    }

    /// An outline of SVG, 24 across, as wide as `wide`.
    fn path(&self, path: &str, (x, y): (f32, f32), wide: f32, tint: Color) -> Result<()> {
        lumbak_compose::logo(self.dc, path, ((x * self.k).round(), (y * self.k).round()), wide * self.k, tint)
    }

    /// The mark of new mail.
    fn mail(&self, (x, y): (f32, f32), side: f32) -> Result<()> {
        mark(self.dc, marks::of(marks::ANY).unwrap_or_default(), ((x * self.k).round(), (y * self.k).round()), side * self.k)
    }

    fn brand(&self, ai: Ai, (x, y): (f32, f32), wide: f32) -> Result<()> {
        brand(self.dc, ai, ((x * self.k).round(), (y * self.k).round()), wide * self.k, 1.0)
    }
}

type Paint = Box<dyn Fn(&Art) -> Result<()>>;

enum Thing {
    Painted(Painted),
    /// A plate that goes from one shape to another, so round at most; slowly, or as a glass that grows.
    Grown { from: Box4, to: Box4, round: f32, tint: Color, wait: u32, slow: bool },
}

/// What is painted once. It comes `wait` ms in, from that far.
struct Painted {
    at: Box4,
    from: (f32, f32),
    wait: u32,
    /// Where it is before it goes to its place, and how much bigger; when it goes, and in how long, ms.
    flight: Option<((f32, f32, f32), u32, u32)>,
    /// From when on only so much of it is seen. (Of nothing, it isn't there with no animations.)
    fades: Option<(u32, f32)>,
    /// A ring that empties: how much is left of it, and for how many seconds.
    dial: Option<(f32, u64)>,
    draw: Paint,
}

fn painted(at: Box4, from: (f32, f32), wait: u32, draw: impl Fn(&Art) -> Result<()> + 'static) -> Painted {
    Painted { at, from, wait, flight: None, fades: None, dial: None, draw: Box::new(draw) }
}

impl Painted {
    fn flies(self, from: (f32, f32, f32), wait: u32, long: u32) -> Painted {
        Painted { flight: Some((from, wait, long)), ..self }
    }

    fn fades(self, wait: u32, to: f32) -> Painted {
        Painted { fades: Some((wait, to)), ..self }
    }

    fn until(self, wait: u32) -> Painted {
        self.fades(wait, 0.0)
    }
}

/// A ring so big with that much left, for so many seconds.
fn dial(at: (f32, f32, f32), wait: u32, left: (f32, u64)) -> Painted {
    Painted { dial: Some(left), ..painted([at.0, at.1, at.2, at.2], (0.0, 0.0), wait, |_| Ok(())) }
}

impl From<Painted> for Thing {
    fn from(it: Painted) -> Thing {
        Thing::Painted(it)
    }
}

/// Where Lumbi stands in it.
pub(super) fn stands(hot: Hot, scale: f32) -> Foothold {
    let (mid, foot, side) = match hot {
        Hot::Passwords => (482.0, 104.0, 84.0),
        Hot::Tasks => (691.0, 66.0, 64.0),
        Hot::Mail => (330.0, 110.0, 88.0),
        Hot::Start => (614.0, 84.0, 76.0),
        Hot::Accounts => (640.0, 66.0, 80.0),
        Hot::Yours => (627.0, 104.0, 80.0),
    };
    Foothold { mid: mid * scale, foot: foot * scale, side: side * scale }
}

/// How big Lumbi is where it is the biggest.
pub(super) fn biggest(scale: f32) -> f32 {
    HOT.iter().map(|hot| stands(*hot, scale).side).fold(0.0, f32::max)
}

/// The ground's colours, at its top and its foot, and the light on it: where its middle is, and its colour.
fn ground(hot: Hot) -> (u32, u32, (f32, f32), u32) {
    match hot {
        Hot::Passwords => (0x17405A, 0x101A2C, (408.0, 165.0), 0x4FB3D9),
        Hot::Tasks => (0x2F306E, 0x181A3C, (408.0, 150.0), 0x6E7BFF),
        Hot::Mail => (0x11433A, 0x111B2C, (408.0, 170.0), 0x37D39A),
        Hot::Start => (0x55284A, 0x1B1230, (330.0, 165.0), 0xFF7AA8),
        Hot::Accounts => (0x33415A, 0x1A2130, (500.0, 165.0), 0x8FA9C8),
        Hot::Yours => (0x1D4B7C, 0x101A30, (408.0, 150.0), 0x62B4FF),
    }
}

/// One of them, as it shows.
pub(super) struct Slide {
    pub ground: Surface,
    /// What holds the rest.
    pub back: Surface,
    _painted: Vec<Surface>,
    _plates: Vec<Plate>,
    _dials: Vec<(Level, Ring)>,
}

impl Slide {
    pub fn new(painter: &Painter, hot: Hot, scale: f32, ink: &Ink) -> Result<Slide> {
        let px = |v: f32| (v * scale).round();
        let (w, h) = (px(STAGE.1), px(STAGE.2));
        let ground = {
            let (top, foot, (x, y), light) = ground(hot);
            let there = Surface::new(painter, w as u32, h as u32)?;
            there.paint(|dc| {
                shaded(dc, Shape { x: 0.0, y: 0.0, w, h, r: px(20.0) }, &[(0.0, rgb(top)), (1.0, rgb(foot))])?;
                // (All of it inside: its corners are round.)
                let half = (y.min(STAGE.2 - y) - 2.0, x.min(STAGE.1 - x) - 2.0);
                let ink = |a| Color { A: a, ..rgb(light) };
                ball(dc, Shape { x: px(x - half.1), y: px(y - half.0), w: px(2.0 * half.1), h: px(2.0 * half.0), r: 0.0 }, (0.5, 0.5), &[(0.0, ink(80)), (0.45, ink(34)), (1.0, ink(0))])
            })?;
            there
        };
        let back = Surface::new(painter, 1, 1)?;
        let (inside, moves) = (back.visual().Children()?, moves());
        let (mut all, mut plates, mut dials) = (Vec::new(), Vec::new(), Vec::new());
        for thing in things(hot) {
            match thing {
                Thing::Painted(it) => {
                    if !moves && it.fades.is_some_and(|fades| fades.1 == 0.0) {
                        continue;
                    }
                    let [x, y, w, h] = it.at.map(px);
                    let there = Surface::new(painter, w as u32, h as u32)?;
                    there.paint(|dc| (it.draw)(&Art { dc, k: scale, ink, #[cfg(test)] wide: w }))?;
                    there.place(x, y)?;
                    if let Some((left, long)) = it.dial {
                        let level = Level::new(painter)?;
                        let ring = Ring::new(painter, &level, w, 2.0 * scale, WHITE.into(), pale(50).into())?;
                        level.put(left)?;
                        if moves {
                            level.drain_from(left, Duration::from_secs(long))?;
                        }
                        there.visual().Children()?.InsertAtTop(ring.visual())?;
                        dials.push((level, ring));
                    }
                    // (What it comes with and what it goes with are on two: neither stops the other.)
                    match it.fades {
                        Some((wait, to)) => {
                            let holder = Surface::new(painter, 1, 1)?;
                            holder.visual().Children()?.InsertAtTop(there.visual())?;
                            inside.InsertAtTop(holder.visual())?;
                            if moves { holder.fade_after(wait, to)? } else { holder.visual().SetOpacity(to)? }
                            all.push(holder);
                        }
                        None => inside.InsertAtTop(there.visual())?,
                    }
                    if moves {
                        there.enter_after(it.wait, px(it.from.0), px(it.from.1))?;
                        if let Some(((from_x, from_y, big), wait, long)) = it.flight {
                            there.fly_after(wait, long, Some((px(from_x), px(from_y), big)), (x, y, 1.0))?;
                        }
                    }
                    all.push(there);
                }
                Thing::Grown { from, to, round, tint, wait, slow } => {
                    let shape = |[x, y, w, h]: Box4| Shape { x: px(x), y: px(y), w: px(w), h: px(h), r: px(round.min(h / 2.0).min(w / 2.0)) };
                    let plate = Plate::new(painter, shape(if moves { from } else { to }), tint)?;
                    if tint == PANEL {
                        plate.edge(scale.round(), pale(46))?;
                    }
                    if moves {
                        // (Not seen before it is its turn.)
                        plate.visual().SetOpacity(0.0)?;
                        plate.fade_after(wait, 1.0)?;
                        let swing = if slow { Swing::slow(0.4) } else { Swing::grows() };
                        plate.go_as(shape(to), swing.after(wait as f32 / 1000.0))?;
                    }
                    inside.InsertAtTop(plate.visual())?;
                    plates.push(plate);
                }
            }
        }
        Ok(Slide { ground, back, _painted: all, _plates: plates, _dials: dials })
    }
}

/// What a scene is made of, from the back to the front.
fn things(hot: Hot) -> Vec<Thing> {
    match hot {
        Hot::Passwords => passwords(),
        Hot::Tasks => tasks(),
        Hot::Mail => mail(),
        Hot::Start => start(),
        Hot::Accounts => accounts(),
        Hot::Yours => yours(),
    }
}

const COPY: &str = "\u{E8C8}";
const PIN: &str = "\u{E718}";
const PLUS: &str = "\u{E710}";
const CROSS: &str = "\u{E711}";
/// What is well, and what is written on it.
const GOOD: Color = rgb(0x18864B);
/// Some apps, each with its colour and its sign.
const MAIL: App = (0x35A7D8, "\u{E715}");
const FILES: App = (0xE9A23B, "\u{E8B7}");
const MUSIC: App = (0xF0566F, "\u{E8D6}");
const NOTES: App = (0x8C6BF2, "\u{E70B}");
const PHOTOS: App = (0xE26BB8, "\u{E91B}");
const CAMERA: App = (0x9A5BD6, "\u{E722}");
const PLACES: App = (0x2F9BD8, "\u{E707}");
const CHAT: App = (0x2FAE7C, "\u{E8BD}");
const WORLD: App = (0x4F8DFF, "\u{E774}");
const DAYS: App = (0xE0604A, "\u{E787}");
const HOURS: App = (0x4B62D9, "\u{E823}");
const GAMES: App = (0x5F7391, "\u{E7FC}");
const SUMS: App = (0x3D9A62, "\u{E8EF}");

type App = (u32, &'static str);

/// The vault opens with Windows Hello, a password is copied from its list, and an entry is kept on the screen as a card, beside a password
/// just made.
fn passwords() -> Vec<Thing> {
    const LIST: Box4 = [76.0, 34.0, 312.0, 252.0];
    const CARD: Box4 = [430.0, 104.0, 310.0, 182.0];
    const OPENS: u32 = 1300;
    const COPIES: u32 = 2500;
    let say = crate::say::<&'static str>;
    let on = |[x, y, w, h]: Box4| [LIST[0] + x, LIST[1] + y, w, h];
    let of = |[x, y, w, h]: Box4| [CARD[0] + x, CARD[1] + y, w, h];
    let rows = [(0xC05028, "ACME"), (0x7E54D0, say("Bookshop", "Librería")), (0x0A7C88, say("Town library", "Biblioteca"))];
    let mut all: Vec<Thing> = vec![
        painted(LIST, (0.0, 30.0), 60, move |art| {
            art.card([0.0, 0.0, LIST[2], LIST[3]], 24.0)?;
            art.mid(&art.ink.sign, "\u{E72B}", 28.0, 27.0, WHITE)?;
            art.left(&art.ink.bold, say("Passwords", "Contraseñas"), 48.0, 27.0, WHITE)?;
            art.mid(&art.ink.sign, PIN, 284.0, 27.0, DIM)
        }).into(),
        painted(on([16.0, 52.0, 280.0, 186.0]), (0.0, 12.0), 180, move |art| {
            art.mid(&art.ink.large, "\u{E72E}", 140.0, 32.0, WHITE)?;
            art.block([0.0, 76.0, 280.0, 40.0], 13.0, pale(24))?;
            art.left(&art.ink.line, say("Master password", "Contraseña maestra"), 16.0, 96.0, DIM)?;
            art.block([0.0, 126.0, 280.0, 40.0], 13.0, accent::now())?;
            art.mid(&art.ink.bold, say("Open with Windows Hello", "Abrir con Windows Hello"), 140.0, 146.0, accent::ink(accent::now(), accent::WORDS))
        }).until(OPENS).into(),
        painted(on([16.0, 50.0, 280.0, 38.0]), (0.0, 14.0), OPENS + 100, move |art| {
            art.block([0.0, 0.0, 280.0, 38.0], 13.0, pale(24))?;
            art.mid(&art.ink.sign, "\u{E721}", 20.0, 19.0, DIM)?;
            art.left(&art.ink.line, say("Search", "Buscar"), 38.0, 19.0, DIM)
        }).into(),
        painted(on([16.0, 96.0, 280.0, 142.0]), (0.0, 14.0), OPENS + 180, |art| art.block([0.0, 0.0, 280.0, 142.0], 16.0, pale(17))).into(),
    ];
    all.extend(rows.into_iter().enumerate().map(|(n, (tint, name))| {
        painted(on([16.0, 98.0 + 46.0 * n as f32, 280.0, 46.0]), (0.0, 16.0), OPENS + 240 + 70 * n as u32, move |art| {
            art.round(&art.ink.bold, name.get(..name.chars().next().map_or(0, char::len_utf8)).unwrap_or_default(), (29.0, 23.0, 30.0), tint)?;
            art.left(&art.ink.bold, name, 56.0, 14.0, WHITE)?;
            if n > 0 { art.left(&art.ink.fine, ["", "janedoe", "jane@example.com"][n], 56.0, 32.0, DIM) } else { Ok(()) }
        }).into()
    }));
    let line = on([72.0, 98.0 + 22.0, 190.0, 20.0]);
    all.extend([
        painted(line, (0.0, 0.0), OPENS + 240, |art| art.left(&art.ink.fine, "jane@example.com", 0.0, 10.0, DIM)).until(COPIES).into(),
        painted(line, (0.0, 6.0), COPIES + 60, move |art| art.left(&art.ink.fine, say("Password copied", "Contraseña copiada"), 0.0, 10.0, WHITE)).into(),
        dial((LIST[0] + 262.0, LIST[1] + 111.0, 20.0), COPIES, (1.0, 30)).into(),
        // Free on the screen: its pin is lit.
        painted(CARD, (0.0, 26.0), 1900, move |art| {
            art.card([0.0, 0.0, CARD[2], CARD[3]], 22.0)?;
            art.round(&art.ink.bold, "A", (34.0, 33.0, 36.0), 0xC05028)?;
            art.left(&art.ink.bold, "ACME", 64.0, 33.0, WHITE)?;
            art.block([264.0, 18.0, 30.0, 30.0], 15.0, accent::now())?;
            art.mid(&art.ink.sign, PIN, 279.0, 33.0, accent::ink(accent::now(), accent::WORDS))?;
            art.block([14.0, 62.0, 282.0, 106.0], 16.0, pale(17))?;
            art.left(&art.ink.fine, say("Password", "Contraseña"), 30.0, 79.0, DIM)?;
            art.left(&art.ink.bold, "••••••••••", 30.0, 97.0, WHITE)?;
            art.mid(&art.ink.sign, "\u{E7B3}", 240.0, 88.0, WHITE)?;
            art.mid(&art.ink.sign, COPY, 274.0, 88.0, WHITE)?;
            art.left(&art.ink.fine, say("Code", "Código"), 30.0, 122.0, DIM)?;
            art.left(&art.ink.huge, "482 913", 30.0, 146.0, WHITE)?;
            art.mid(&art.ink.sign, COPY, 274.0, 138.0, WHITE)
        }).into(),
        dial((of([229.0, 0.0, 0.0, 0.0])[0], of([0.0, 127.0, 0.0, 0.0])[1], 22.0), 2100, (0.8, 24)).into(),
        painted([556.0, 34.0, 184.0, 56.0], (30.0, 0.0), 3100, |art| {
            art.card([0.0, 0.0, 184.0, 56.0], 18.0)?;
            let mut x = 18.0;
            for (what, tint) in [("k", 0xFFFFFF), ("7", 0xFFD68C), ("#", 0xFFA4A4), ("R", 0x8EC8FF), ("w", 0xFFFFFF), ("–", 0xFFA4A4), ("T", 0x8EC8FF), ("q", 0xFFFFFF), ("2", 0xFFD68C), ("m", 0xFFFFFF), ("!", 0xFFA4A4), ("4", 0xFFD68C)] {
                art.left(&art.ink.bold, what, x, 23.0, rgb(tint))?;
                x += art.ink.bold.measure(what)?.0 / art.k + 0.6;
            }
            (0..4).try_for_each(|n| art.block([18.0 + 38.0 * n as f32, 40.0, 34.0, 4.0], 2.0, pale(40)))
        }).into(),
    ]);
    // What it is worth.
    all.extend((0..4).map(|n| {
        let x = 574.0 + 38.0 * n as f32;
        Thing::Grown { from: [x, 74.0, 4.0, 4.0], to: [x, 74.0, 34.0, 4.0], round: 2.0, tint: rgb(0x7CD894), wait: 3400 + 110 * n, slow: false }
    }));
    all.push(painted([208.0, 294.0, 400.0, 20.0], (0.0, 0.0), 400, move |art| {
        art.mid(&art.ink.fine, say("lumbak is not affiliated with Bitwarden.", "lumbak no está afiliado a Bitwarden."), 200.0, 10.0, pale(140))
    }).into());
    all
}

/// The windows fly from where they are to their places, with the desktops under them; and typing finds one.
fn tasks() -> Vec<Thing> {
    const HIGH: f32 = 104.0;
    const TOP: f32 = 66.0;
    const TYPES: u32 = 2700;
    type Was = (f32, f32, f32);
    /// Each window: where it is and how wide in its place, where it was and how much bigger; and its app.
    const WINDOWS: [(f32, f32, Was, App); 4] = [
        (66.0, 184.0, (44.0, 36.0, 1.6), PHOTOS), (266.0, 150.0, (262.0, 96.0, 1.5), NOTES),
        (432.0, 184.0, (352.0, 28.0, 1.65), SUMS), (632.0, 118.0, (584.0, 80.0, 1.6), CHAT),
    ];
    let say = crate::say::<&'static str>;
    let names = [say("Trip to Lisbon", "Viaje a Lisboa"), say("Meeting notes", "Notas de la reunión"), say("Budget", "Presupuesto"), "Chat"];
    let search = |typed: bool| move |art: &Art| -> Result<()> {
        art.card([0.0, 0.0, 280.0, 34.0], 17.0)?;
        art.mid(&art.ink.sign, "\u{E721}", 22.0, 17.0, DIM)?;
        if !typed {
            return art.left(&art.ink.line, say("Type to find a window", "Escribe para buscar una ventana"), 42.0, 17.0, DIM);
        }
        art.left(&art.ink.line, "lisb", 42.0, 17.0, WHITE)?;
        art.block([44.0 + art.ink.line.measure("lisb")?.0 / art.k, 9.0, 1.5, 16.0], 0.0, accent::now())
    };
    let mut all: Vec<Thing> = vec![
        painted([268.0, 14.0, 280.0, 34.0], (0.0, -14.0), 900, search(false)).until(TYPES + 60).into(),
        painted([268.0, 14.0, 280.0, 34.0], (0.0, 0.0), TYPES, search(true)).into(),
        painted([62.0, 62.0, 192.0, 112.0], (0.0, 0.0), TYPES + 250, |art| art.block([0.0, 0.0, 192.0, 112.0], 11.0, accent::now())).into(),
    ];
    for (n, (x, w, from, app)) in WINDOWS.into_iter().enumerate() {
        let window = painted([x, TOP, w, HIGH], (0.0, 0.0), 40 * n as u32, move |art| window(art, n, w, HIGH)).flies(from, 750, 460);
        let name = painted([x - 6.0, 176.0, w + 12.0, 24.0], (0.0, 8.0), 1150, move |art| {
            let (what, room) = (names[n], w + 12.0);
            let wide = art.ink.small.measure(what)?.0 / art.k + 40.0;
            let left = (room - wide) / 2.0;
            art.block([left, 0.0, wide, 24.0], 12.0, Color { A: 214, R: 18, G: 20, B: 34 })?;
            art.app(app, (left + 15.0, 12.0), 15.0)?;
            art.left(&art.ink.small, what, left + 28.0, 12.0, WHITE)
        });
        // (The one that was looked for stays as it was.)
        let other = |it: Painted| if n == 0 { it } else { it.fades(TYPES + 250, 0.34) };
        all.extend([other(window).into(), other(name).into()]);
    }
    const DESKS: [(u32, u32); 3] = [(0x4F6BFF, 0x2A2D74), (0xE08A5B, 0x7A2F55), (0x3FA99A, 0x17474F)];
    all.extend((0..4).map(|n| {
        painted([137.0 + 137.0 * n as f32, 214.0, 131.0, 88.0], (0.0, 30.0), 1000 + 70 * n as u32, move |art| {
            if n == 0 {
                art.block([0.0, 0.0, 131.0, 88.0], 14.0, accent::now())?;
                art.block([2.0, 2.0, 127.0, 84.0], 12.0, rgb(0x272A55))?;
            } else {
                art.block([0.0, 0.0, 131.0, 88.0], 14.0, pale(26))?;
            }
            let Some((top, foot)) = DESKS.get(n) else {
                art.mid(&art.ink.sign, PLUS, 65.5, 35.0, WHITE)?;
                return art.mid(&art.ink.fine, say("New desktop", "Nuevo escritorio"), 65.5, 74.0, WHITE);
            };
            let number = n + 1;
            art.shade([8.0, 8.0, 115.0, 54.0], 7.0, *top, *foot)?;
            let small: &[(Box4, u32)] = match n {
                0 => &[([14.0, 14.0, 42.0, 26.0], 0xF6A66B), ([48.0, 26.0, 34.0, 26.0], 0xF2F3F7), ([66.0, 13.0, 40.0, 24.0], 0x3D9A62), ([96.0, 28.0, 21.0, 28.0], 0x24283C)],
                1 => &[([20.0, 15.0, 54.0, 36.0], 0xF2F3F7), ([66.0, 22.0, 46.0, 32.0], 0x2B3046)],
                _ => &[([36.0, 14.0, 60.0, 40.0], 0x24283C)],
            };
            small.iter().try_for_each(|(at, tint)| art.block(*at, 3.0, rgb(*tint)))?;
            art.mid(&art.ink.fine, &crate::say(format!("Desktop {number}"), format!("Escritorio {number}")), 65.5, 74.0, WHITE)
        }).into()
    }));
    all
}

/// One of the windows: some photos, a page of notes, some sums, and a chat.
fn window(art: &Art, which: usize, w: f32, h: f32) -> Result<()> {
    let lines = |tint: Color, x: f32, y: f32, step: f32, longs: &[f32]| longs.iter().enumerate().try_for_each(|(n, long)| art.block([x, y + step * n as f32, *long, 4.0], 2.0, tint));
    let (paper, ink) = [(0x1C1F2E, 0xFFFFFF), (0xF4F5F9, 0x2A2E40), (0xF7F9F8, 0x24402F), (0x20243A, 0xFFFFFF)][which];
    let faint = |a| Color { A: a, ..rgb(ink) };
    art.block([0.0, 0.0, w, h], 8.0, rgb(paper))?;
    (0..3).try_for_each(|n| art.block([w - 11.0 - 8.0 * n as f32, 6.0, 4.0, 4.0], 2.0, faint(120)))?;
    match which {
        0 => {
            // A tram's hill over the river, and the other photos under it.
            let [x, y, wide, high] = [8.0, 16.0, w - 16.0, 56.0];
            art.shade([x, y, wide, high], 0.0, 0xFFC27A, 0xE0617A)?;
            art.block([x + 118.0, y + 12.0, 18.0, 18.0], 9.0, rgb(0xFFF0C9))?;
            art.path("M0 5.6C3 3.4 5.5 3.9 8 5.1C11 6.5 13 5.2 16 4.7C19.5 4.2 22 5.4 24 6V8H0Z", (x, y), wide, rgb(0x9C3F68))?;
            art.path("M0 7.2C5 6.2 9 7.4 13 6.9C17 6.4 21 7.3 24 6.9V8H0Z", (x, y), wide, rgb(0x5B2A56))?;
            let long = (wide - 12.0) / 4.0;
            [(0x6FB6E0, 0x2F6FA8), (0xF6D58A, 0xD9803F), (0x8FC79A, 0x34785A), (0xD9A7E0, 0x7A4A9C)].into_iter().enumerate().try_for_each(|(n, (top, foot))| art.shade([x + (long + 4.0) * n as f32, 76.0, long, 20.0], 3.0, top, foot))
        }
        1 => {
            art.block([14.0, 18.0, 66.0, 7.0], 3.5, faint(230))?;
            lines(faint(90), 14.0, 34.0, 9.0, &[118.0, 108.0, 84.0])?;
            for (n, long) in [70.0, 88.0, 54.0].into_iter().enumerate() {
                let y = 65.0 + 12.0 * n as f32;
                art.block([14.0, y, 7.0, 7.0], 2.0, if n < 2 { rgb(0x8C6BF2) } else { faint(60) })?;
                art.block([27.0, y + 1.5, long, 4.0], 2.0, faint(110))?;
            }
            Ok(())
        }
        2 => {
            art.block([14.0, 18.0, 48.0, 7.0], 3.5, faint(230))?;
            lines(faint(80), 14.0, 36.0, 12.0, &[34.0, 42.0, 28.0, 38.0, 32.0])?;
            lines(faint(150), 66.0, 36.0, 12.0, &[14.0, 18.0, 12.0, 16.0, 18.0])?;
            for (n, high) in [26.0, 40.0, 33.0, 52.0, 62.0].into_iter().enumerate() {
                art.block([98.0 + 15.0 * n as f32, 92.0 - high, 10.0, high], 3.0, if n == 4 { rgb(0x2E9E63) } else { rgb(0xA9D8BE) })?;
            }
            Ok(())
        }
        _ => [(10.0, 64.0, false), (30.0, 76.0, true), (10.0, 48.0, false), (54.0, 52.0, true)].into_iter().enumerate().try_for_each(|(n, (x, long, mine))| {
            art.block([x, 18.0 + 20.0 * n as f32, long, 15.0], 7.5, if mine { rgb(0x2FAE7C) } else { pale(40) })?;
            art.block([x + 8.0, 23.5 + 20.0 * n as f32, long - 18.0, 4.0], 2.0, pale(170))
        }),
    }
}

/// A message and the code of another, both out of the bar's pill; and the code is copied.
fn mail() -> Vec<Thing> {
    const PILL: Box4 = [150.0, 268.0, 180.0, 38.0];
    const NEWS: Box4 = [66.0, 110.0, 344.0, 126.0];
    const CODE: Box4 = [430.0, 110.0, 320.0, 126.0];
    const COPIES: u32 = 3300;
    let say = crate::say::<&'static str>;
    let key = |art: &Art, at: Box4, ground: Color, what: &str, ink: Color| -> Result<()> {
        art.block(at, 11.0, ground)?;
        art.mid(&art.ink.small, what, at[0] + at[2] / 2.0, at[1] + at[3] / 2.0, ink)
    };
    // The digits of the code: where each is, from the card's corner.
    let place = |n: usize| [18.0 + 39.0 * n as f32 + if n > 2 { 8.0 } else { 0.0 }, 16.0, 34.0, 44.0];
    let digit = |art: &Art, n: usize, [x, y, w, h]: Box4, ground: Color| -> Result<()> {
        art.block([x, y, w, h], 10.0, ground)?;
        art.mid(&art.ink.huge, &"482913"[n..=n], x + w / 2.0, y + h / 2.0, WHITE)
    };
    let mut all: Vec<Thing> = vec![
        Thing::Grown { from: PILL, to: NEWS, round: 24.0, tint: PANEL, wait: 450, slow: false },
        Thing::Grown { from: PILL, to: CODE, round: 24.0, tint: PANEL, wait: 1750, slow: false },
        painted(PILL, (0.0, 12.0), 0, move |art| {
            art.card([0.0, 0.0, 180.0, 38.0], 19.0)?;
            art.mail((14.0, 10.0), 18.0)?;
            art.left(&art.ink.small, say("2 new messages", "2 correos nuevos"), 42.0, 19.0, WHITE)
        }).into(),
        painted([340.0, 268.0, 196.0, 38.0], (0.0, 12.0), 60, |art| {
            art.card([0.0, 0.0, 196.0, 38.0], 19.0)?;
            [WORLD, FILES, MUSIC, NOTES, CHAT].into_iter().enumerate().try_for_each(|(n, app)| art.app(app, (26.0 + 36.0 * n as f32, 19.0), 22.0))
        }).into(),
        painted([546.0, 268.0, 120.0, 38.0], (0.0, 12.0), 120, |art| {
            art.card([0.0, 0.0, 120.0, 38.0], 19.0)?;
            art.mid(&art.ink.sign, "\u{E701}", 24.0, 19.0, WHITE)?;
            art.mid(&art.ink.sign, "\u{E767}", 50.0, 19.0, WHITE)?;
            art.mid(&art.ink.small, "9:41", 90.0, 19.0, WHITE)
        }).into(),
        painted(NEWS, (0.0, 18.0), 740, move |art| {
            art.mail((18.0, 18.0), 44.0)?;
            art.left(&art.ink.fine, say("Mail", "Correo"), 76.0, 22.0, DIM)?;
            art.left(&art.ink.bold, "Jane Doe", 76.0, 39.0, WHITE)?;
            art.left(&art.ink.line, say("Lunch on Friday?", "¿Comemos el viernes?"), 76.0, 58.0, pale(200))?;
            art.mid(&art.ink.little, CROSS, 313.0, 31.0, WHITE)
        }).into(),
        dial((NEWS[0] + 300.0, NEWS[1] + 18.0, 26.0), 740, (0.94, 12)).into(),
    ];
    let keys = [say("Mark read", "Leído"), say("Archive", "Archivar"), say("Delete", "Eliminar")];
    all.extend(keys.into_iter().enumerate().map(|(n, what)| {
        painted([NEWS[0] + 18.0 + 104.0 * n as f32, NEWS[1] + 78.0, 100.0, 32.0], (0.0, 14.0), 980 + 70 * n as u32, move |art| key(art, [0.0, 0.0, 100.0, 32.0], pale(26), what, WHITE)).into()
    }));
    let row = [CODE[0] + 18.0, CODE[1] + 76.0, 180.0, 34.0];
    let button = [CODE[0] + 204.0, CODE[1] + 77.0, 98.0, 32.0];
    all.extend([
        painted(CODE, (0.0, 18.0), 2040, move |art| {
            (0..6).try_for_each(|n| digit(art, n, place(n), pale(26)))?;
            art.mid(&art.ink.little, CROSS, 289.0, 38.0, WHITE)
        }).into(),
        dial((CODE[0] + 276.0, CODE[1] + 25.0, 26.0), 2040, (0.98, 30)).into(),
        painted(row, (0.0, 14.0), 2140, move |art| {
            art.block([0.0, 1.0, 32.0, 32.0], 9.0, rgb(0xC05028))?;
            art.mid(&art.ink.bold, "A", 16.0, 17.0, WHITE)?;
            art.left(&art.ink.small, "ACME", 42.0, 9.0, WHITE)?;
            art.left(&art.ink.fine, say("Your sign-in code", "Tu código de acceso"), 42.0, 25.0, DIM)
        }).into(),
        painted(button, (0.0, 14.0), 2210, move |art| key(art, [0.0, 0.0, 98.0, 32.0], accent::now(), say("Copy", "Copiar"), accent::ink(accent::now(), accent::WORDS))).into(),
    ]);
    all.extend((0..6).map(|n| {
        let [x, y, w, h] = place(n);
        painted([CODE[0] + x, CODE[1] + y, w, h], (0.0, 0.0), COPIES + 65 * n as u32, move |art| digit(art, n, [0.0, 0.0, 34.0, 44.0], GOOD)).into()
    }));
    all.push(painted(button, (0.0, 0.0), COPIES, move |art| key(art, [0.0, 0.0, 98.0, 32.0], GOOD, say("Copied", "Copiado"), WHITE)).into());
    all
}

/// An app is dragged to its place in the menu, a folder opens there, and beside it are some of the templates.
fn start() -> Vec<Thing> {
    const MENU: Box4 = [66.0, 20.0, 376.0, 282.0];
    const DRAGS: u32 = 1000;
    const OPENS: u32 = 2200;
    /// The middle of the first app, from one to the next, and the tops of the two rows.
    const FIRST: (f32, f32) = (116.0, 69.0);
    const ROWS: [f32; 2] = [78.0, 240.0];
    const DOWN: f32 = 86.0;
    const DROPS: u32 = DRAGS + 400;
    /// The open folder's part of the menu.
    const OPEN: Box4 = [78.0, 142.0, 352.0, 92.0];
    let say = crate::say::<&'static str>;
    let travel = [(PLACES, say("Maps", "Mapas")), (PHOTOS, say("Photos", "Fotos")), (DAYS, say("Calendar", "Calendario")), (SUMS, say("Budget", "Presupuesto"))];
    let at = |n: usize, y: f32| [FIRST.0 + FIRST.1 * n as f32 - 34.0, y, 68.0, 58.0];
    let named = |app: App, name: &'static str| move |art: &Art| -> Result<()> {
        art.app(app, (34.0, 18.0), 36.0)?;
        art.mid(&art.ink.fine, name, 34.0, 48.0, pale(220))
    };
    // From the place it had to the one it has now.
    let row = |was: usize, now: usize, wait: u32, long: u32, draw: Paint| {
        let ([x, y, ..], to) = (at(was, ROWS[0]), at(now, ROWS[0]));
        painted(to, (0.0, 14.0), 220 + 50 * was as u32, draw).flies((x, y, 1.0), wait, long).into()
    };
    let folder = move |art: &Art| -> Result<()> {
        art.block([16.0, 0.0, 36.0, 36.0], 10.5, pale(44))?;
        art.mid(&art.ink.fine, say("Travel", "Viajes"), 34.0, 48.0, pale(220))
    };
    let mut all: Vec<Thing> = vec![
        painted(MENU, (0.0, 26.0), 60, move |art| {
            art.card([0.0, 0.0, MENU[2], MENU[3]], 24.0)?;
            art.block([14.0, 14.0, 348.0, 34.0], 13.0, pale(22))?;
            art.mid(&art.ink.sign, "\u{E721}", 34.0, 31.0, DIM)?;
            art.left(&art.ink.line, say("Type to search", "Escribir para buscar"), 52.0, 31.0, DIM)
        }).into(),
        Thing::Grown { from: [OPEN[0], OPEN[1], OPEN[2], 6.0], to: OPEN, round: 16.0, tint: pale(20), wait: OPENS, slow: false },
        painted([OPEN[0], OPEN[1], OPEN[2], 30.0], (0.0, 8.0), OPENS + 160, move |art| art.left(&art.ink.small, say("Travel", "Viajes"), 18.0, 17.0, WHITE)).into(),
        row(0, 0, DRAGS, 1, Box::new(named(MAIL, say("Mail", "Correo")))),
        row(1, 2, DRAGS + 260, 260, Box::new(named(NOTES, say("Notes", "Notas")))),
        row(2, 3, DRAGS + 180, 260, Box::new(folder)),
        row(3, 4, DRAGS + 100, 260, Box::new(named(FILES, say("Files", "Archivos")))),
    ];
    // The small icons on the folder's face are its apps: they go from it to their places. (Until then, on it as it goes.)
    let mini = |n: usize| (18.0 + 16.5 * (n % 2) as f32, 2.0 + 16.5 * (n / 2) as f32);
    let (was, now) = (at(2, ROWS[0]), at(3, ROWS[0]));
    all.push(painted(now, (0.0, 14.0), 320, move |art| travel.into_iter().enumerate().try_for_each(|(n, (app, _))| {
        let (x, y) = mini(n);
        art.app(app, (x + 7.75, y + 7.75), 15.5)
    })).flies((was[0], was[1], 1.0), DRAGS + 180, 260).until(OPENS - 60).into());
    for (n, (app, name)) in travel.into_iter().enumerate() {
        let ((x, y), left) = (mini(n), at(n, 0.0)[0]);
        all.push(painted([left + 17.0, OPEN[1] + 32.0, 34.0, 34.0], (0.0, 0.0), OPENS - 140, move |art| art.app(app, (17.0, 17.0), 34.0)).flies((now[0] + x, now[1] + y, 15.5 / 34.0), OPENS, 360).into());
        all.push(painted([left, OPEN[1] + 68.0, 68.0, 18.0], (0.0, 6.0), OPENS + 260, move |art| art.mid(&art.ink.fine, name, 34.0, 9.0, pale(220))).into());
    }
    let under = [(HOURS, say("Clock", "Reloj")), (CAMERA, say("Camera", "Cámara")), (CHAT, "Chat"), (WORLD, "Web"), (GAMES, say("Games", "Juegos"))];
    all.extend(under.into_iter().enumerate().map(|(n, (app, name))| {
        let [x, y, w, h] = at(n, ROWS[1]);
        painted([x, y, w, h], (0.0, 14.0), 300 + 50 * n as u32, named(app, name)).flies((x, y - DOWN, 1.0), OPENS, 300).into()
    }));
    // (Over the others, with the pointer that takes it. Its name isn't dragged.)
    let called = |n: usize| {
        let [x, y, w, _] = at(n, ROWS[0]);
        [x, y + 39.0, w, 18.0]
    };
    let name = move |art: &Art| art.mid(&art.ink.fine, say("Music", "Música"), 34.0, 9.0, pale(220));
    all.push(painted(called(4), (0.0, 14.0), 420, name).until(DRAGS - 60).into());
    all.push(painted(called(1), (0.0, 0.0), DROPS, name).into());
    all.push(row(4, 1, DRAGS, 460, Box::new(|art| art.app(MUSIC, (34.0, 18.0), 36.0))));
    let hand = at(1, ROWS[0]);
    all.push(painted([hand[0] + 38.0, hand[1] + 18.0, 22.0, 26.0], (20.0, 26.0), DRAGS - 360, |art| {
        const ARROW: &str = "M4 1V20L8.8 15.8L11.9 23L15.2 21.6L12.1 14.6H18.5Z";
        art.path(ARROW, (0.0, 0.0), 22.0, Color { A: 230, R: 12, G: 14, B: 22 })?;
        art.path(ARROW, (1.8, 2.6), 17.5, WHITE)
    }).flies((at(4, ROWS[0])[0] + 38.0, hand[1] + 18.0, 1.0), DRAGS, 460).until(OPENS - 500).into());
    all.extend([Style::Dashboard, Style::Games, Style::Planner, Style::Panorama].into_iter().enumerate().map(|(n, style)| {
        let (x, y) = (478.0 + 142.0 * (n % 2) as f32, 84.0 + 112.0 * (n / 2) as f32);
        painted([x, y, 130.0, 104.0], (26.0, 0.0), 600 + 130 * n as u32, move |art| {
            templates::pictured(art.dc, style, art.at([0.0, 0.0, 130.0, 82.0], 0.0), art.k * 0.87)?;
            art.mid(&art.ink.fine, templates::styled(Some(style)), 65.0, 94.0, pale(230))
        }).into()
    }));
    all
}

/// The AIs are connected at the left, and each account comes out with what is left of its plan.
fn accounts() -> Vec<Thing> {
    const LIST: Box4 = [70.0, 40.0, 236.0, 246.0];
    const STEP: f32 = 38.0;
    let say = crate::say::<&'static str>;
    let ais: Vec<Ai> = ["claude_cli", "codex_local", "gemini", "copilot", "cursor"].into_iter().filter_map(|id| Ai::all().find(|ai| ai.source().id == id)).collect();
    let y = |n: usize| LIST[1] + 46.0 + STEP * n as f32;
    let names = ais.clone();
    let mut all: Vec<Thing> = vec![painted(LIST, (0.0, 30.0), 60, move |art| {
        art.card([0.0, 0.0, LIST[2], LIST[3]], 24.0)?;
        art.left(&art.ink.bold, say("AI accounts", "Cuentas de IA"), 20.0, 27.0, WHITE)?;
        names.iter().enumerate().try_for_each(|(n, ai)| {
            let mid = 46.0 + STEP * (n as f32 + 0.5);
            art.brand(*ai, (20.0, mid - 9.0), 18.0)?;
            art.left(&art.ink.line, ai.source().name, 50.0, mid, WHITE)?;
            art.block([194.0, mid - 12.0, 24.0, 24.0], 12.0, pale(28))?;
            art.mid(&art.ink.little, PLUS, 206.0, mid, WHITE)
        })
    }).into()];
    let ticked = |n: usize, wait: u32| -> Thing {
        painted([LIST[0] + 194.0, y(n) + STEP / 2.0 - 12.0, 24.0, 24.0], (0.0, 0.0), wait, |art| {
            art.block([0.0, 0.0, 24.0, 24.0], 12.0, GOOD)?;
            art.mid(&art.ink.little, "\u{E73E}", 12.0, 12.0, WHITE)
        }).into()
    };
    all.extend([ticked(0, 700), ticked(1, 1900)]);
    let own = [(0, say("Personal", "Personal"), say("72% left", "Queda el 72 %"), 0.72, "3 h 20 min", 850), (0, say("Work", "Trabajo"), say("31% left", "Queda el 31 %"), 0.31, "1 h 05 min", 1150), (1, say("Personal", "Personal"), say("88% left", "Queda el 88 %"), 0.88, "4 h 40 min", 2050)];
    for (n, (which, whose, left, part, time, wait)) in own.into_iter().enumerate() {
        let (at, Some(ai)) = ([326.0, 66.0 + 75.0 * n as f32, 420.0, 70.0], ais.get(which).copied()) else { continue };
        all.push(painted(at, (-20.0, 0.0), wait, move |art| {
            art.card([0.0, 0.0, 420.0, 70.0], 18.0)?;
            art.block([14.0, 14.0, 42.0, 42.0], 13.0, pale(20))?;
            art.brand(ai, (24.0, 24.0), 22.0)?;
            art.left(&art.ink.bold, ai.source().name, 70.0, 19.0, WHITE)?;
            art.left(&art.ink.line, whose, 78.0 + art.ink.bold.measure(ai.source().name)?.0 / art.k, 19.0, DIM)?;
            art.left(&art.ink.bold, left, 402.0 - art.ink.bold.measure(left)?.0 / art.k, 19.0, WHITE)?;
            art.block([70.0, 34.0, 332.0, 6.0], 3.0, pale(36))?;
            art.left(&art.ink.fine, &format!("{} {} {time}", say("Resets", "Se reinicia"), say("in", "en")), 70.0, 54.0, DIM)
        }).into());
        let bar = [at[0] + 70.0, at[1] + 34.0, 332.0 * part, 6.0];
        all.push(Thing::Grown { from: [bar[0], bar[1], 6.0, 6.0], to: bar, round: 3.0, tint: if part < 0.4 { rgb(0xF2B04E) } else { accent::now() }, wait: wait + 260, slow: false });
    }
    all
}

/// The apps of Windows' taskbar come down to lumbak's, in order, with a folder and a file after them; and the configuration goes in a file
/// from one PC to another, that is as the first one then.
fn yours() -> Vec<Thing> {
    const APPS: [App; 5] = [WORLD, MAIL, MUSIC, NOTES, CHAT];
    const LANDS: u32 = 700;
    const GOES: u32 = 2300;
    let say = crate::say::<&'static str>;
    let (from, to) = (|n: usize| 118.0 + 38.0 * n as f32, |n: usize| 266.0 + 36.0 * n as f32);
    // What is kept in a PC in small: nothing yet, or lumbak's own bar over its own colours.
    let screen = |art: &Art, whole: bool| -> Result<()> {
        if !whole {
            art.block([0.0, 0.0, 144.0, 84.0], 6.0, rgb(0x3A3E4C))?;
            return art.block([0.0, 74.0, 144.0, 10.0], 5.0, rgb(0x2A2D38));
        }
        art.shade([0.0, 0.0, 144.0, 84.0], 6.0, 0x5B78FF, 0x6A3FA0)?;
        art.path("M0 8.6C4 6.4 8 6.6 12 8.4C16 10.2 20 9 24 7V12.9C24 13.5 23.5 14 22.9 14H1.1C.5 14 0 13.5 0 12.9Z", (0.0, 0.0), 144.0, rgb(0x46308A))?;
        for [x, w] in [[17.0, 28.0], [48.0, 50.0], [101.0, 26.0]] {
            art.block([x, 71.0, w, 9.0], 4.5, rgb(0x10131E))?;
        }
        APPS.into_iter().enumerate().try_for_each(|(n, app)| art.block([53.0 + 8.5 * n as f32, 73.0, 5.0, 5.0], 1.5, rgb(app.0)))
    };
    let mut all: Vec<Thing> = vec![
        // Windows' own: a strip from side to side.
        painted([92.0, 20.0, 632.0, 36.0], (0.0, -16.0), 60, |art| {
            art.block([0.0, 0.0, 632.0, 36.0], 7.0, pale(40))?;
            art.mid(&art.ink.fine, "9:41", 604.0, 18.0, pale(200))
        }).into(),
        painted([92.0, 104.0, 152.0, 42.0], (0.0, 24.0), 160, move |art| {
            art.card([0.0, 0.0, 152.0, 42.0], 21.0)?;
            art.left(&art.ink.small, say("Good morning", "Buenos días"), 20.0, 21.0, WHITE)
        }).into(),
        painted([254.0, 104.0, 268.0, 42.0], (0.0, 24.0), 220, |art| art.card([0.0, 0.0, 268.0, 42.0], 21.0)).into(),
        painted([532.0, 104.0, 192.0, 42.0], (0.0, 24.0), 280, |art| {
            art.card([0.0, 0.0, 192.0, 42.0], 21.0)?;
            for (n, sign) in ["\u{E701}", "\u{E767}", "\u{E83F}"].into_iter().enumerate() {
                art.mid(&art.ink.sign, sign, 30.0 + 30.0 * n as f32, 21.0, WHITE)?;
            }
            art.mid(&art.ink.small, "9:41", 152.0, 21.0, WHITE)
        }).into(),
    ];
    for (n, app) in APPS.into_iter().enumerate() {
        let (x, wait) = (from(n), LANDS + 110 * n as u32);
        // (Windows keeps its own.)
        all.push(painted([x - 12.0, 26.0, 24.0, 24.0], (0.0, -16.0), 60, move |art| art.app(app, (12.0, 12.0), 24.0)).fades(wait, 0.4).into());
        all.push(painted([to(n), 113.0, 24.0, 24.0], (0.0, 0.0), wait - 60, move |art| art.app(app, (12.0, 12.0), 24.0)).flies((x - 12.0, 26.0, 1.0), wait, 460).into());
    }
    all.extend([
        painted([to(5), 113.0, 24.0, 24.0], (0.0, -34.0), LANDS + 900, |art| {
            art.path("M1.5 5.5A2 2 0 0 1 3.5 3.5H9L11.5 6H20.5A2 2 0 0 1 22.5 8V18.5A2 2 0 0 1 20.5 20.5H3.5A2 2 0 0 1 1.5 18.5Z", (0.0, 0.0), 24.0, rgb(0xE0A030))?;
            art.path("M1.5 9.5H22.5V18.5A2 2 0 0 1 20.5 20.5H3.5A2 2 0 0 1 1.5 18.5Z", (0.0, 0.0), 24.0, rgb(0xFFD067))
        }).into(),
        painted([to(6), 113.0, 24.0, 24.0], (0.0, -34.0), LANDS + 1020, |art| {
            art.path("M4 3.5A2 2 0 0 1 6 1.5H14.5L20 7V20.5A2 2 0 0 1 18 22.5H6A2 2 0 0 1 4 20.5Z", (0.0, 0.0), 24.0, rgb(0xF2F4FA))?;
            art.path("M14.5 1.5L20 7H16A1.5 1.5 0 0 1 14.5 5.5Z", (0.0, 0.0), 24.0, rgb(0xB4BDD2))?;
            [(7.5, 9.0, 6.0), (7.5, 12.5, 9.0), (7.5, 16.0, 9.0)].into_iter().try_for_each(|(x, y, w)| art.block([x, y, w, 2.0], 1.0, rgb(0x7C88A6)))
        }).into(),
    ]);
    for (n, x) in [152.0, 512.0].into_iter().enumerate() {
        all.push(painted([x, 180.0, 152.0, 107.0], (0.0, 24.0), 420 + 90 * n as u32, |art| {
            art.block([62.0, 90.0, 28.0, 14.0], 0.0, rgb(0x565B6B))?;
            art.block([46.0, 102.0, 60.0, 5.0], 2.5, rgb(0x757B8D))?;
            art.block([0.0, 0.0, 152.0, 92.0], 10.0, rgb(0x0D0F17))
        }).into());
        all.push(painted([x + 4.0, 184.0, 144.0, 84.0], (0.0, 24.0), 420 + 90 * n as u32, move |art| screen(art, n == 0)).into());
    }
    // The way of the file, a dot at a time.
    all.extend((0..10).map(|n| {
        let x = if n < 5 { 316.0 } else { 370.0 } + 14.0 * n as f32;
        painted([x, 224.0, 4.0, 4.0], (0.0, 0.0), GOES - 500 + 130 * n as u32, |art| art.block([0.0, 0.0, 4.0, 4.0], 2.0, pale(130))).into()
    }));
    all.extend([
        painted([516.0, 184.0, 144.0, 84.0], (0.0, 0.0), GOES + 900, move |art| screen(art, true)).into(),
        painted([384.0, 196.0, 48.0, 60.0], (0.0, 0.0), GOES - 60, |art| {
            art.path("M1 3.5A2.5 2.5 0 0 1 3.5 1H16L23 8V27A2.5 2.5 0 0 1 20.5 29.5H3.5A2.5 2.5 0 0 1 1 27Z", (0.0, 0.0), 48.0, rgb(0xF4F6FC))?;
            art.path("M16 1L23 8H18A2 2 0 0 1 16 6Z", (0.0, 0.0), 48.0, rgb(0xB4BDD2))?;
            art.path(lumbak_compose::HEAD, (12.0, 25.0), 24.0, rgb(0x2B3350))
        }).flies((204.0, 196.0, 0.6), GOES, 620).into(),
    ]);
    all
}
