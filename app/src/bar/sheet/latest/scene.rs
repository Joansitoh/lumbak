//! The scenes of what is new: likenesses of the bar's own things, painted here and brought in by the compositor one after
//! another. All in them is made up. Measures are at 100 %, from the scene's corner.
use super::*;
use lumbak_compose::{Swing, ball, shaded};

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

    /// What somebody says, in its bubble: at the left, or against the right edge.
    fn says(&self, pen: &Text, what: &str, wide: f32, high: f32, mine: bool) -> Result<()> {
        let long = pen.measure(what)?.0 / self.k + 28.0;
        let x = if mine { wide - long } else { 0.0 };
        self.block([x, 0.0, long, high], high / 2.0, if mine { accent::now() } else { pale(44) })?;
        self.left(pen, what, x + 14.0, high / 2.0, if mine { accent::ink(accent::now(), accent::WORDS) } else { WHITE })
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
    draw: Paint,
}

fn painted(at: Box4, from: (f32, f32), wait: u32, draw: impl Fn(&Art) -> Result<()> + 'static) -> Painted {
    Painted { at, from, wait, flight: None, fades: None, draw: Box::new(draw) }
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

impl From<Painted> for Thing {
    fn from(it: Painted) -> Thing {
        Thing::Painted(it)
    }
}

/// Where Lumbi stands in it.
pub(super) fn stands(hot: Hot, scale: f32) -> Foothold {
    let (mid, foot, side) = match hot {
        Hot::Lumbi => (640.0, 74.0, 72.0),
        Hot::Talk => (408.0, 116.0, 92.0),
        Hot::Passwords => (560.0, 86.0, 76.0),
        Hot::Vista => (727.0, 264.0, 60.0),
        Hot::Player => (408.0, 84.0, 76.0),
        Hot::Languages => (408.0, 114.0, 90.0),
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
        Hot::Lumbi => (0x2F306E, 0x181A3C, (408.0, 160.0), 0x6E7BFF),
        Hot::Talk => (0x55284A, 0x1B1230, (408.0, 160.0), 0xFF7AA8),
        Hot::Passwords => (0x17405A, 0x101A2C, (408.0, 165.0), 0x4FB3D9),
        Hot::Vista => (0x0F5A5E, 0x07202C, (470.0, 160.0), 0x7FE0B8),
        Hot::Player => (0x33284F, 0x15122A, (408.0, 175.0), 0xA98BFF),
        Hot::Languages => (0x1D4B7C, 0x101A30, (408.0, 160.0), 0x62B4FF),
    }
}

/// One of them, as it shows.
pub(super) struct Slide {
    pub ground: Surface,
    /// What holds the rest.
    pub back: Surface,
    _painted: Vec<Surface>,
    _plates: Vec<Plate>,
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
        let (mut all, mut plates) = (Vec::new(), Vec::new());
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
        Ok(Slide { ground, back, _painted: all, _plates: plates })
    }
}

/// What a scene is made of, from the back to the front.
fn things(hot: Hot) -> Vec<Thing> {
    match hot {
        Hot::Lumbi => lumbi(),
        Hot::Talk => talk(),
        Hot::Passwords => passwords(),
        Hot::Vista => vista(),
        Hot::Player => player(),
        Hot::Languages => languages(),
    }
}

const PENCIL: &str = "\u{E70F}";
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
const CHAT: App = (0x2FAE7C, "\u{E8BD}");
const WORLD: App = (0x4F8DFF, "\u{E774}");
const GAMES: App = (0x5F7391, "\u{E7FC}");
const SUMS: App = (0x3D9A62, "\u{E8EF}");

type App = (u32, &'static str);

/// The arrow of the mouse: it shows at `wait` where it comes `from`, goes `to` its place at `goes`, and has gone `until` then.
fn pointer(from: (f32, f32), to: (f32, f32), (wait, goes, until): (u32, u32, u32)) -> Thing {
    painted([to.0, to.1, 22.0, 26.0], (0.0, 8.0), wait, |art| {
        const ARROW: &str = "M4 1V20L8.8 15.8L11.9 23L15.2 21.6L12.1 14.6H18.5Z";
        art.path(ARROW, (0.0, 0.0), 22.0, Color { A: 230, R: 12, G: 14, B: 22 })?;
        art.path(ARROW, (1.8, 2.6), 17.5, WHITE)
    }).flies((from.0, from.1, 1.0), goes, 520).until(until).into()
}

/// Lumbi is told something, and does it a step at a time in the app's own window; it asks before the message goes.
fn lumbi() -> Vec<Thing> {
    const SAID: Box4 = [66.0, 48.0, 292.0, 230.0];
    const WINDOW: Box4 = [388.0, 74.0, 362.0, 228.0];
    /// When each step begins, and the last one ends.
    const STEPS: [u32; 4] = [900, 1700, 2500, 3400];
    const SENDS: u32 = 4900;
    let say = crate::say::<&'static str>;
    let of = |[x, y, w, h]: Box4| [WINDOW[0] + x, WINDOW[1] + y, w, h];
    let message = say("I'm ten minutes late", "Llego diez minutos tarde");
    let mut all: Vec<Thing> = vec![
        painted(SAID, (0.0, 30.0), 60, |art| {
            art.card([0.0, 0.0, SAID[2], SAID[3]], 24.0)?;
            art.left(&art.ink.bold, "Lumbi", 20.0, 27.0, WHITE)?;
            art.mid(&art.ink.sign, "\u{E720}", 264.0, 27.0, DIM)
        }).into(),
        painted([SAID[0] + 12.0, SAID[1] + 52.0, 268.0, 30.0], (0.0, 14.0), 360, move |art| art.says(&art.ink.fine, say("Tell Ana I'm ten minutes late", "Dile a Ana que llego diez minutos tarde"), 268.0, 30.0, true)).into(),
        painted(WINDOW, (0.0, 34.0), STEPS[0], |art| {
            art.card([0.0, 0.0, WINDOW[2], WINDOW[3]], 14.0)?;
            art.app(CHAT, (22.0, 19.0), 20.0)?;
            art.left(&art.ink.small, "Chat", 40.0, 19.0, WHITE)?;
            art.mid(&art.ink.little, CROSS, 342.0, 19.0, DIM)?;
            art.block([1.0, 38.0, 112.0, 176.0], 0.0, pale(10))?;
            for (n, (letter, tint, long)) in [("B", 0x7E54D0, 40.0), ("A", 0xC05028, 28.0), ("M", 0x0A7C88, 48.0)].into_iter().enumerate() {
                let mid = 62.0 + 42.0 * n as f32;
                art.round(&art.ink.small, letter, (26.0, mid, 26.0), tint)?;
                if n != 1 { art.block([46.0, mid - 3.0, long, 6.0], 3.0, pale(110))? } else { art.left(&art.ink.small, "Ana", 46.0, mid, WHITE)? }
            }
            Ok(())
        }).into(),
        // Ana's own chat, once it is found.
        painted(of([6.0, 84.0, 102.0, 40.0]), (0.0, 0.0), STEPS[1] + 520, |art| art.block([0.0, 0.0, 102.0, 40.0], 11.0, pale(34))).into(),
        painted(of([114.0, 40.0, 246.0, 134.0]), (0.0, 12.0), STEPS[1] + 560, |art| {
            for ([x, y, w], tint) in [([14.0, 14.0, 128.0], pale(34)), ([126.0, 44.0, 106.0], pale(64)), ([14.0, 74.0, 92.0], pale(34))] {
                art.block([x, y, w, 24.0], 12.0, tint)?;
                art.block([x + 12.0, y + 10.0, w - 24.0, 4.0], 2.0, pale(130))?;
            }
            Ok(())
        }).into(),
        painted(of([124.0, 184.0, 226.0, 32.0]), (0.0, 0.0), STEPS[1] + 560, |art| art.block([0.0, 0.0, 226.0, 32.0], 16.0, pale(24))).into(),
        painted(of([124.0, 184.0, 226.0, 32.0]), (-10.0, 0.0), STEPS[2] + 520, move |art| {
            art.left(&art.ink.fine, message, 14.0, 16.0, WHITE)?;
            art.block([17.0 + art.ink.fine.measure(message)?.0 / art.k, 8.0, 1.5, 16.0], 0.0, accent::now())
        }).until(SENDS).into(),
        painted(of([118.0, 142.0, 232.0, 30.0]), (0.0, 26.0), SENDS + 60, move |art| art.says(&art.ink.fine, message, 232.0, 30.0, true)).into(),
        pointer((700.0, 270.0), (WINDOW[0] + 60.0, WINDOW[1] + 100.0), (STEPS[0] + 260, STEPS[1], STEPS[2])),
        pointer((WINDOW[0] + 60.0, WINDOW[1] + 100.0), (WINDOW[0] + 220.0, WINDOW[1] + 198.0), (STEPS[2] - 80, STEPS[2], STEPS[3])),
    ];
    let steps = [say("Open the chat", "Abrir el chat"), say("Find Ana", "Buscar a Ana"), say("Write the message", "Escribir el mensaje")];
    for (n, step) in steps.into_iter().enumerate() {
        let y = SAID[1] + 96.0 + 40.0 * n as f32;
        all.push(painted([SAID[0] + 12.0, y, 268.0, 34.0], (0.0, 14.0), 620 + 80 * n as u32, move |art| {
            art.block([0.0, 0.0, 268.0, 34.0], 12.0, pale(17))?;
            art.block([12.0, 8.0, 18.0, 18.0], 9.0, pale(40))?;
            art.left(&art.ink.fine, step, 42.0, 17.0, WHITE)
        }).into());
        all.push(painted([SAID[0] + 24.0, y + 8.0, 18.0, 18.0], (0.0, 0.0), STEPS[n + 1], |art| {
            art.block([0.0, 0.0, 18.0, 18.0], 9.0, GOOD)?;
            art.mid(&art.ink.little, "\u{E73E}", 9.0, 9.0, WHITE)
        }).into());
    }
    // (With no animations it has been sent.)
    all.push(painted([WINDOW[0] + 72.0, WINDOW[1] + 62.0, 256.0, 88.0], (0.0, 18.0), STEPS[3] + 100, move |art| {
        art.card([0.0, 0.0, 256.0, 88.0], 18.0)?;
        art.mid(&art.ink.bold, say("Send it to Ana?", "¿Se lo envío a Ana?"), 128.0, 25.0, WHITE)?;
        for (x, ground, ink, what) in [(14.0, pale(30), WHITE, say("Not now", "Ahora no")), (132.0, accent::now(), accent::ink(accent::now(), accent::WORDS), say("Send", "Enviar"))] {
            art.block([x, 44.0, 110.0, 32.0], 11.0, ground)?;
            art.mid(&art.ink.small, what, x + 55.0, 60.0, ink)?;
        }
        Ok(())
    }).until(SENDS).into());
    all
}

/// A conversation, over the bar that hears it.
fn talk() -> Vec<Thing> {
    const PILL: Box4 = [258.0, 260.0, 300.0, 44.0];
    /// How often the waves are others, and how many there are.
    const BEAT: u32 = 230;
    const BEATS: u32 = 26;
    let say = crate::say::<&'static str>;
    let mut all: Vec<Thing> = vec![painted(PILL, (0.0, 24.0), 60, |art| {
        art.card([0.0, 0.0, PILL[2], PILL[3]], 22.0)?;
        art.block([6.0, 6.0, 32.0, 32.0], 16.0, accent::now())?;
        art.mid(&art.ink.sign, "\u{E720}", 22.0, 22.0, accent::ink(accent::now(), accent::WORDS))?;
        art.mid(&art.ink.little, CROSS, 278.0, 22.0, DIM)
    }).into()];
    let told = [
        (true, 134.0, 700, say("Hey Lumbi, how is my afternoon?", "Oye Lumbi, ¿cómo tengo la tarde?")),
        (false, 174.0, 2500, say("Two meetings, and free from five.", "Dos reuniones, y libre desde las cinco.")),
        (true, 214.0, 4000, say("Thanks. Put some music on.", "Gracias. Pon algo de música.")),
    ];
    all.extend(told.into_iter().map(|(mine, y, wait, what)| {
        painted([if mine { 316.0 } else { 90.0 }, y, 410.0, 34.0], (if mine { 24.0 } else { -24.0 }, 0.0), wait, move |art| art.says(&art.ink.line, what, 410.0, 34.0, mine)).into()
    }));
    all.extend((0..BEATS).map(|beat| {
        let waves = painted([PILL[0] + 52.0, PILL[1] + 6.0, 206.0, 32.0], (0.0, 0.0), 300 + BEAT * beat, move |art| {
            (0..23).try_for_each(|n| {
                // (Higher in the middle, and none like the one beside it.)
                let (n, beat) = (n as f32, beat as f32);
                let high = 4.0 + 25.0 * (n * 0.137).sin().max(0.0) * (0.35 + 0.65 * (n * 1.9 + beat * 2.3).sin().abs());
                art.block([2.0 + 9.0 * n, 16.0 - high / 2.0, 4.0, high], 2.0, pale(210))
            })
        });
        if beat + 1 < BEATS { waves.until(300 + BEAT * (beat + 1)) } else { waves }.into()
    }));
    all
}

/// The folders at the left, and an entry that is changed where it is seen, and saved.
fn passwords() -> Vec<Thing> {
    const LIST: Box4 = [70.0, 36.0, 224.0, 250.0];
    const CARD: Box4 = [316.0, 86.0, 430.0, 200.0];
    const EDITS: u32 = 1300;
    const MAKES: u32 = 2400;
    const SAVES: u32 = 4000;
    const SAVE: Box4 = [CARD[0] + 304.0, CARD[1] + 151.0, 112.0, 34.0];
    let say = crate::say::<&'static str>;
    let row = |n: usize| CARD[1] + 56.0 + 46.0 * n as f32;
    let fields = [(say("User", "Usuario"), "jane@example.com", 402.0), (say("Password", "Contraseña"), "", 402.0), (say("Website", "Sitio web"), "acme.example", 280.0)];
    let mut all: Vec<Thing> = vec![
        painted(LIST, (0.0, 30.0), 60, move |art| {
            art.card([0.0, 0.0, LIST[2], LIST[3]], 24.0)?;
            art.left(&art.ink.bold, say("Passwords", "Contraseñas"), 20.0, 27.0, WHITE)?;
            art.mid(&art.ink.sign, PLUS, 198.0, 27.0, WHITE)?;
            for (n, (sign, name)) in [("\u{E734}", say("Favourites", "Favoritos")), ("\u{E8B7}", say("Work", "Trabajo")), ("\u{E8B7}", say("Personal", "Personal"))].into_iter().enumerate() {
                let y = 52.0 + 36.0 * n as f32;
                art.block([12.0, y, 200.0, 32.0], 11.0, if n == 1 { pale(34) } else { pale(12) })?;
                art.mid(&art.ink.sign, sign, 32.0, y + 16.0, if n == 0 { rgb(0xFFD067) } else { DIM })?;
                art.left(&art.ink.fine, name, 52.0, y + 16.0, WHITE)?;
            }
            for (n, (letter, tint, long)) in [("A", 0xC05028, 62.0), ("B", 0x7E54D0, 86.0)].into_iter().enumerate() {
                let mid = 182.0 + 38.0 * n as f32;
                art.round(&art.ink.small, letter, (32.0, mid, 26.0), tint)?;
                art.block([54.0, mid - 8.0, long, 5.0], 2.5, pale(190))?;
                art.block([54.0, mid + 3.0, long + 28.0, 4.0], 2.0, pale(80))?;
            }
            Ok(())
        }).into(),
        painted(CARD, (0.0, 26.0), 300, |art| {
            art.card([0.0, 0.0, CARD[2], CARD[3]], 22.0)?;
            art.round(&art.ink.bold, "A", (32.0, 30.0, 32.0), 0xC05028)?;
            art.left(&art.ink.bold, "ACME", 58.0, 30.0, WHITE)?;
            art.mid(&art.ink.sign, PENCIL, 400.0, 30.0, WHITE)
        }).into(),
        painted([CARD[0] + 385.0, CARD[1] + 15.0, 30.0, 30.0], (0.0, 0.0), EDITS - 60, |art| {
            art.block([0.0, 0.0, 30.0, 30.0], 15.0, accent::now())?;
            art.mid(&art.ink.sign, PENCIL, 15.0, 15.0, accent::ink(accent::now(), accent::WORDS))
        }).into(),
    ];
    for (n, (label, value, wide)) in fields.into_iter().enumerate() {
        let (at, wait) = ([CARD[0] + 14.0, row(n), wide, 42.0], EDITS + 80 * n as u32);
        // What is only read becomes something to write in.
        all.push(Thing::Grown { from: [at[0], at[1] + 38.0, at[2], 4.0], to: at, round: 12.0, tint: pale(26), wait, slow: false });
        all.push(painted(at, (0.0, 14.0), 380 + 60 * n as u32, move |art| {
            art.left(&art.ink.fine, label, 14.0, 12.0, DIM)?;
            art.left(&art.ink.bold, value, 14.0, 29.0, WHITE)
        }).into());
    }
    let secret = [CARD[0] + 14.0, row(1) + 18.0, 300.0, 22.0];
    all.extend([
        painted(secret, (0.0, 0.0), 440, |art| art.left(&art.ink.bold, "••••••••", 14.0, 11.0, WHITE)).until(MAKES).into(),
        painted(secret, (0.0, 8.0), MAKES + 60, |art| {
            let mut x = 14.0;
            for (what, tint) in [("k", 0xFFFFFF), ("7", 0xFFD68C), ("#", 0xFFA4A4), ("R", 0x8EC8FF), ("w", 0xFFFFFF), ("–", 0xFFA4A4), ("T", 0x8EC8FF), ("q", 0xFFFFFF), ("2", 0xFFD68C), ("m", 0xFFFFFF), ("!", 0xFFA4A4), ("4", 0xFFD68C)] {
                art.left(&art.ink.bold, what, x, 11.0, rgb(tint))?;
                x += art.ink.bold.measure(what)?.0 / art.k + 0.6;
            }
            Ok(())
        }).into(),
        painted([CARD[0] + 380.0, row(1) + 8.0, 26.0, 26.0], (0.0, 0.0), EDITS + 160, |art| art.mid(&art.ink.sign, "\u{E72C}", 13.0, 13.0, WHITE)).into(),
        painted(SAVE, (0.0, 14.0), EDITS + 240, move |art| {
            art.block([0.0, 0.0, 112.0, 34.0], 12.0, accent::now())?;
            art.mid(&art.ink.small, say("Save", "Guardar"), 56.0, 17.0, accent::ink(accent::now(), accent::WORDS))
        }).into(),
        painted(SAVE, (0.0, 0.0), SAVES, move |art| {
            art.block([0.0, 0.0, 112.0, 34.0], 12.0, GOOD)?;
            art.mid(&art.ink.small, say("Saved", "Guardado"), 56.0, 17.0, WHITE)
        }).into(),
        pointer((700.0, 120.0), (CARD[0] + 393.0, row(1) + 22.0), (EDITS + 300, MAKES - 560, MAKES + 500)),
        pointer((CARD[0] + 393.0, row(1) + 22.0), (SAVE[0] + 66.0, SAVE[1] + 18.0), (MAKES + 480, SAVES - 560, SAVES + 700)),
        painted([208.0, 294.0, 400.0, 20.0], (0.0, 0.0), 400, move |art| {
            art.mid(&art.ink.fine, say("lumbak is not affiliated with Bitwarden.", "lumbak no está afiliado a Bitwarden."), 200.0, 10.0, pale(140))
        }).into(),
    ]);
    all
}

/// Vista's desktop: its bar comes up with its round button, the windows out of their buttons, and the Start menu out of its own.
fn vista() -> Vec<Thing> {
    const BAR: Box4 = [46.0, 264.0, 724.0, 34.0];
    const MENU: Box4 = [46.0, 40.0, 262.0, 220.0];
    const OPENS: u32 = 1900;
    let say = crate::say::<&'static str>;
    let names = [(PHOTOS, say("Trip to Lisbon", "Viaje a Lisboa")), (NOTES, say("Meeting notes", "Notas de la reunión")), (SUMS, say("Budget", "Presupuesto"))];
    let button = |n: usize| 186.0 + 160.0 * n as f32;
    let mut all: Vec<Thing> = vec![
        painted([0.0, 0.0, 816.0, 322.0], (-40.0, 0.0), 0, |art| {
            art.path("M1 7C5 3 9 6 13 4.2C17 2.4 20 4 23 1.6V3.2C20 6 17 4.6 13 6.6C9 8.6 5 6 1 8.4Z", (0.0, 0.0), 816.0, Color { A: 46, ..rgb(0xC9F29A) })?;
            art.path("M1 5C5 2.6 9 4.6 13 3C17 1.4 20 2.6 23 1V1.7C20 3.6 17 2.8 13 4.4C9 6 5 4.2 1 6.2Z", (0.0, 0.0), 816.0, Color { A: 40, ..rgb(0x7DE3FF) })
        }).into(),
        painted(BAR, (0.0, 40.0), 60, |art| {
            art.shade([0.0, 0.0, BAR[2], BAR[3]], 4.0, 0x55626B, 0x07090B)?;
            art.shade([1.0, 1.0, BAR[2] - 2.0, 15.0], 3.0, 0x3C474F, 0x1D2429)?;
            art.shade([1.0, 16.0, BAR[2] - 2.0, 17.0], 3.0, 0x07090B, 0x161B1F)?;
            for (n, app) in [FILES, WORLD, MUSIC].into_iter().enumerate() {
                art.app(app, (74.0 + 24.0 * n as f32, 17.0), 17.0)?;
            }
            art.mid(&art.ink.fine, "9:41", 694.0, 17.0, WHITE)
        }).into(),
    ];
    // Each window with its frame of glass, and its button with its title.
    for (n, (x, y, w)) in [(328.0, 34.0, 200.0), (560.0, 48.0, 170.0), (440.0, 130.0, 190.0)].into_iter().enumerate() {
        let wait = 500 + 260 * n as u32;
        all.push(painted([x - 6.0, y - 6.0, w + 12.0, 116.0], (0.0, 0.0), wait, move |art| {
            art.block([0.0, 0.0, w + 12.0, 116.0], 8.0, Color { A: 150, ..rgb(0xBFE3EE) })?;
            art.block([1.0, 1.0, w + 10.0, 114.0], 7.0, Color { A: 190, ..rgb(0x3F6E7E) })
        }).flies((button(n), BAR[1], 0.2), wait, 420).into());
        all.push(painted([x, y, w, 104.0], (0.0, 0.0), wait, move |art| window(art, n, w, 104.0)).flies((button(n) + 1.2, BAR[1] + 1.2, 0.2), wait, 420).into());
    }
    for (n, (app, name)) in names.into_iter().enumerate() {
        all.push(painted([button(n), BAR[1] + 3.0, 154.0, 28.0], (0.0, 30.0), 400 + 260 * n as u32, move |art| {
            art.shade([0.0, 0.0, 154.0, 28.0], 3.0, 0x6B7A84, 0x2B343A)?;
            art.shade([1.0, 1.0, 152.0, 26.0], 2.0, 0x3E4A52, 0x12171B)?;
            art.app(app, (15.0, 14.0), 17.0)?;
            art.left(&art.ink.fine, name, 30.0, 14.0, WHITE)
        }).into());
    }
    all.extend([
        Thing::Grown { from: [MENU[0], MENU[1] + MENU[3] - 8.0, MENU[2], 8.0], to: MENU, round: 8.0, tint: Color { A: 238, R: 22, G: 29, B: 34 }, wait: OPENS, slow: false },
        painted(MENU, (0.0, 14.0), OPENS + 160, move |art| {
            art.block([7.0, 7.0, 146.0, 176.0], 4.0, rgb(0xF7FAFC))?;
            for (n, (app, long)) in [(WORLD, 70.0), (MAIL, 52.0), (PHOTOS, 84.0), (MUSIC, 60.0), (GAMES, 74.0)].into_iter().enumerate() {
                let mid = 27.0 + 33.0 * n as f32;
                art.app(app, (26.0, mid), 22.0)?;
                art.block([46.0, mid - 3.0, long, 6.0], 3.0, rgb(0x6A7784))?;
            }
            art.block([7.0, 189.0, 146.0, 24.0], 4.0, rgb(0xF7FAFC))?;
            art.mid(&art.ink.little, "\u{E721}", 140.0, 201.0, rgb(0x44505C))?;
            art.shade([190.0, 10.0, 36.0, 36.0], 5.0, 0xFFC27A, 0xE0617A)?;
            let words = [say("Documents", "Documentos"), say("Pictures", "Imágenes"), say("Music", "Música"), say("Computer", "Equipo")];
            words.into_iter().enumerate().try_for_each(|(n, what)| art.left(&art.ink.small, what, 163.0, 68.0 + 30.0 * n as f32, WHITE))
        }).into(),
        painted([48.0, 250.0, 58.0, 58.0], (0.0, 40.0), 160, |art| crate::bar::aero::orb(art.dc, (29.0 * art.k, 29.0 * art.k, 25.0 * art.k), true, false, false)).into(),
        // (Lit while its menu is there.)
        painted([48.0, 250.0, 58.0, 58.0], (0.0, 0.0), OPENS - 60, |art| crate::bar::aero::orb(art.dc, (29.0 * art.k, 29.0 * art.k, 25.0 * art.k), true, true, false)).into(),
        pointer((330.0, 200.0), (76.0, 278.0), (OPENS - 900, OPENS - 600, OPENS + 900)),
    ]);
    all
}

/// The player goes from one app to the next, by its dots; and with each its light is another.
fn player() -> Vec<Thing> {
    const CARD: Box4 = [178.0, 84.0, 460.0, 200.0];
    /// When each comes; the last one stays.
    const TURNS: [u32; 3] = [260, 2300, 4200];
    const DOTS: (f32, f32) = (CARD[0] + 212.0, CARD[1] + 180.0);
    type Song = (App, &'static str, &'static str, f32, [u32; 3]);
    const SONGS: [Song; 3] = [
        (MUSIC, "Night Train", "Jane Doe", 0.42, [0xFF8A5B, 0x7A2F78, 0xFF6B4A]),
        (WORLD, "Lisbon by Tram", "John Doe", 0.7, [0x59D0C0, 0x1D4B7C, 0x36C7C0]),
        ((0x8C6BF2, "\u{E720}"), "Sunday Talks", "ACME Radio", 0.24, [0xFFD07A, 0x5A3FB0, 0x9A78FF]),
    ];
    let mut all: Vec<Thing> = vec![painted(CARD, (0.0, 30.0), 60, |art| art.card([0.0, 0.0, CARD[2], CARD[3]], 26.0)).into()];
    for (n, (app, song, who, part, [top, foot, light])) in SONGS.into_iter().enumerate() {
        let (wait, till) = (TURNS[n], TURNS.get(n + 1).copied());
        let stays = |it: Painted| -> Thing { Thing::from(match till { Some(till) => it.until(till), None => it }) };
        all.push(stays(painted([CARD[0] + 2.0, CARD[1] + 2.0, CARD[2] - 4.0, CARD[3] - 4.0], (0.0, 0.0), wait, move |art| {
            let ink = |a| Color { A: a, ..rgb(light) };
            ball(art.dc, art.at([0.0, 0.0, CARD[2] - 4.0, CARD[3] - 4.0], 24.0), (0.5, 0.5), &[(0.0, ink(96)), (0.5, ink(46)), (1.0, ink(0))])
        })));
        // The cover: a sun over some hills, in its colours.
        all.push(stays(painted([CARD[0] + 22.0, CARD[1] + 22.0, 134.0, 134.0], (60.0, 0.0), wait, move |art| {
            art.shade([0.0, 0.0, 134.0, 134.0], 18.0, top, foot)?;
            art.block([[34.0, 78.0, 48.0][n], [30.0, 22.0, 44.0][n], 38.0, 38.0], 19.0, pale(200))?;
            art.path(["M0 13C5 9 9 14 13 11.5C17 9 20 12 24 10V17H0Z", "M0 15L6 9L10 13L15 7L24 15V17H0Z", "M0 12C4 15 8 10 12 12.5C16 15 20 11 24 13V17H0Z"][n], (0.0, 0.0), 134.0, Color { A: 150, ..rgb(foot) })?;
            art.app(app, (112.0, 112.0), 30.0)
        })));
        all.push(stays(painted([CARD[0] + 178.0, CARD[1] + 26.0, 260.0, 92.0], (40.0, 0.0), wait + 50, move |art| {
            art.left(&art.ink.huge, song, 0.0, 16.0, WHITE)?;
            art.left(&art.ink.line, who, 0.0, 44.0, DIM)?;
            art.block([0.0, 76.0, 258.0, 5.0], 2.5, pale(44))
        })));
        let bar = [CARD[0] + 178.0, CARD[1] + 102.0, 258.0 * part, 5.0];
        all.push(stays(painted(bar, (0.0, 0.0), wait + 120, move |art| art.block([0.0, 0.0, bar[2], 5.0], 2.5, WHITE))));
        all.push(stays(painted([DOTS.0 + 14.0 * n as f32, DOTS.1, 8.0, 8.0], (0.0, 0.0), wait, |art| art.block([0.0, 0.0, 8.0, 8.0], 4.0, WHITE))));
    }
    all.extend([
        painted([CARD[0] + 178.0, CARD[1] + 122.0, 258.0, 36.0], (0.0, 12.0), 320, |art| {
            art.mid(&art.ink.sign, "\u{E892}", 82.0, 18.0, WHITE)?;
            art.block([111.0, 0.0, 36.0, 36.0], 18.0, pale(44))?;
            art.mid(&art.ink.sign, "\u{E769}", 129.0, 18.0, WHITE)?;
            art.mid(&art.ink.sign, "\u{E893}", 176.0, 18.0, WHITE)
        }).into(),
        painted([DOTS.0, DOTS.1, 36.0, 8.0], (0.0, 0.0), 320, |art| (0..3).try_for_each(|n| art.block([14.0 * n as f32, 0.0, 8.0, 8.0], 4.0, pale(70)))).into(),
        pointer((520.0, 300.0), (DOTS.0 + 17.0, DOTS.1 + 3.0), (TURNS[1] - 900, TURNS[1] - 580, TURNS[2] - 560)),
        pointer((DOTS.0 + 17.0, DOTS.1 + 3.0), (DOTS.0 + 31.0, DOTS.1 + 3.0), (TURNS[2] - 580, TURNS[2] - 540, TURNS[2] + 900)),
    ]);
    all
}

/// A greeting in each of the languages, and the light goes from one to the next.
fn languages() -> Vec<Thing> {
    const ROWS: [&[&str]; 4] = [
        &["Bon dia", "Hello", "Bonjour", "Guten Tag"],
        &["Привет", "こんにちは", "Hola", "안녕하세요", "Ciao"],
        &["Hallo", "Cześć", "你好", "Olá"],
        &["Вітаю", "Merhaba", "您好", "Ahoj"],
    ];
    const HIGH: f32 = 36.0;
    /// How long the light is on each, and when it begins.
    const LIT: (u32, u32) = (300, 1300);
    let wide = |what: &str| what.chars().map(|c| if c as u32 > 0x2E80 { 15.0 } else { 9.0 }).sum::<f32>() + 40.0;
    let mut all: Vec<Thing> = Vec::new();
    let mut lights: Vec<Thing> = Vec::new();
    let mut n = 0u32;
    for (row, words) in ROWS.into_iter().enumerate() {
        let whole = words.iter().map(|what| wide(what)).sum::<f32>() + 12.0 * (words.len() - 1) as f32;
        let mut x = ((STAGE.1 - whole) / 2.0).round();
        for what in words {
            let at = [x, 128.0 + 46.0 * row as f32, wide(what), HIGH];
            let chip = move |ground: Color, ink: Color| move |art: &Art| -> Result<()> {
                art.block([0.0, 0.0, at[2], HIGH], HIGH / 2.0, ground)?;
                art.mid(&art.ink.bold, what, at[2] / 2.0, HIGH / 2.0, ink)
            };
            all.push(painted(at, ((408.0 - x - at[2] / 2.0) * 0.5, -30.0), 120 + 60 * n, chip(pale(36), WHITE)).into());
            let on = LIT.1 + LIT.0 * n;
            lights.push(painted(at, (0.0, 0.0), on, chip(accent::now(), accent::ink(accent::now(), accent::WORDS))).until(on + LIT.0).into());
            (x, n) = (x + at[2] + 12.0, n + 1);
        }
    }
    all.extend(lights);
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
