//! The scenes of what is new: likenesses of the bar's own things, painted here and brought in by the compositor one after
//! another. All in them is made up. Measures are at 100 %, from the scene's corner.
use super::*;
use lumbak_compose::{Swing, ball, shaded, washed};

type Box4 = [f32; 4];

/// The ways of writing in the scenes and under them.
pub(super) struct Ink {
    pub big: Text,
    pub line: Text,
    pub bold: Text,
    pub small: Text,
    huge: Text,
    sign: Text,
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
            huge: Text::new(painter, px(28.0), 600, WHITE)?,
            sign: Text::glyphs(painter, px(16.0), WHITE)?,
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
const CARD: Color = Color { A: 226, R: 20, G: 23, B: 34 };
const DIM: Color = pale(150);

/// The hand that paints one thing, from its own corner.
struct Art<'a> {
    dc: &'a Context,
    k: f32,
    ink: &'a Ink,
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
        self.block([x + 1.0, y + 1.0, w - 2.0, h - 2.0], r - 1.0, Color { A: 255, ..CARD })
    }

    /// Words from `x`, their middle at `y`.
    fn left(&self, pen: &Text, what: &str, x: f32, y: f32, tint: Color) -> Result<()> {
        let h = pen.measure(what)?.1;
        pen.tinted(tint).draw(self.dc, what, (x * self.k).round(), (y * self.k - h / 2.0).round(), f32::MAX)
    }

    /// Words, or a sign, with their middle there.
    fn mid(&self, pen: &Text, what: &str, x: f32, y: f32, tint: Color) -> Result<()> {
        let w = pen.measure(what)?.0;
        self.left(pen, what, x - w / self.k / 2.0, y, tint)
    }
}

type Paint = Box<dyn Fn(&Art) -> Result<()>>;

enum Thing {
    /// Painted once, it comes `wait` ms in, from that far.
    Painted { at: Box4, from: (f32, f32), wait: u32, draw: Paint },
    /// A plate that goes from one shape to another, so round at most; slowly, or as a glass that grows.
    Grown { from: Box4, to: Box4, round: f32, tint: Color, wait: u32, slow: bool },
}

fn painted(at: Box4, from: (f32, f32), wait: u32, draw: impl Fn(&Art) -> Result<()> + 'static) -> Thing {
    Thing::Painted { at, from, wait, draw: Box::new(draw) }
}

/// Where Lumbi stands in it.
pub(super) fn stands(hot: Hot, scale: f32) -> Foothold {
    let (mid, foot, side) = match hot {
        Hot::Lumbi => (210.0, 222.0, 236.0),
        Hot::Quick => (491.0, 57.0, 74.0),
        Hot::Start => (560.0, 45.0, 62.0),
        Hot::Player => (560.0, 56.0, 74.0),
        Hot::Notices => (300.0, 84.0, 84.0),
        Hot::Glass => (408.0, 219.0, 88.0),
        Hot::Carousel => (408.0, 59.0, 76.0),
    };
    Foothold { mid: mid * scale, foot: foot * scale, side: side * scale }
}

/// The ground's colours, at its top and its foot, and the light on it: where its middle is, and its colour.
fn ground(hot: Hot) -> (u32, u32, (f32, f32), u32) {
    match hot {
        Hot::Lumbi => (0x0E3A4A, 0x14182E, (210.0, 170.0), 0x35D0D8),
        Hot::Quick => (0x173A63, 0x101A30, (340.0, 165.0), 0x4F9DFF),
        Hot::Start => (0x2A2760, 0x151631, (408.0, 170.0), 0x6E7BFF),
        Hot::Player => (0x5A2048, 0x1B1230, (300.0, 165.0), 0xFF7A59),
        Hot::Notices => (0x11433A, 0x111B2C, (420.0, 160.0), 0x37D39A),
        Hot::Glass => (0x2B2D52, 0x12142A, (408.0, 165.0), 0xF3A6FF),
        Hot::Carousel => (0x1B3566, 0x11162B, (408.0, 160.0), 0x5AB0FF),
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
                ball(dc, Shape { x: px(x - half.1), y: px(y - half.0), w: px(2.0 * half.1), h: px(2.0 * half.0), r: 0.0 }, (0.5, 0.5), &[(0.0, ink(92)), (0.45, ink(40)), (1.0, ink(0))])
            })?;
            there
        };
        let back = Surface::new(painter, 1, 1)?;
        let (inside, moves) = (back.visual().Children()?, moves());
        let (mut all, mut plates) = (Vec::new(), Vec::new());
        for thing in things(hot) {
            match thing {
                Thing::Painted { at: [x, y, w, h], from, wait, draw } => {
                    let there = Surface::new(painter, px(w) as u32, px(h) as u32)?;
                    there.paint(|dc| draw(&Art { dc, k: scale, ink }))?;
                    there.place(px(x), px(y))?;
                    inside.InsertAtTop(there.visual())?;
                    if moves {
                        there.enter_after(wait, px(from.0), px(from.1))?;
                    }
                    all.push(there);
                }
                Thing::Grown { from, to, round, tint, wait, slow } => {
                    let shape = |[x, y, w, h]: Box4| Shape { x: px(x), y: px(y), w: px(w), h: px(h), r: px(round.min(h / 2.0).min(w / 2.0)) };
                    let plate = Plate::new(painter, shape(if moves { from } else { to }), tint)?;
                    inside.InsertAtTop(plate.visual())?;
                    if moves {
                        let swing = if slow { Swing::slow(0.55) } else { Swing::grows() };
                        plate.go_as(shape(to), swing.after(wait as f32 / 1000.0))?;
                    }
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
        Hot::Quick => quick(),
        Hot::Start => start(),
        Hot::Player => player(),
        Hot::Notices => notices(),
        Hot::Glass => glass(),
        Hot::Carousel => carousel(),
    }
}

/// It is told something, and does it a step at a time.
fn lumbi() -> Vec<Thing> {
    let steps = [
        ("\u{E8A7}", crate::say("Spotify is open", "Spotify está abierto")),
        ("\u{E767}", crate::say("Volume at 30 %", "Volumen al 30 %")),
        ("\u{E916}", crate::say("Timer: 25 minutes", "Temporizador: 25 minutos")),
    ];
    let mut all = vec![painted([396.0, 44.0, 372.0, 54.0], (18.0, 14.0), 260, |art| {
        art.block([0.0, 0.0, 372.0, 54.0], 22.0, accent::now())?;
        let ink = accent::ink(accent::now(), accent::WORDS);
        art.mid(&art.ink.sign, "\u{E720}", 28.0, 27.0, ink)?;
        art.left(&art.ink.bold, crate::say("“Open Spotify, turn it down and time 25 min”", "«Abre Spotify, bájalo y ponme 25 min»"), 48.0, 27.0, ink)
    })];
    all.extend(steps.into_iter().enumerate().map(|(n, (sign, what))| {
        painted([428.0, 116.0 + 56.0 * n as f32, 300.0, 48.0], (-24.0, 0.0), 850 + 420 * n as u32, move |art| {
            art.card([0.0, 0.0, 300.0, 48.0], 16.0)?;
            art.mid(&art.ink.sign, sign, 28.0, 24.0, DIM)?;
            art.left(&art.ink.bold, what, 50.0, 24.0, WHITE)?;
            art.block([264.0, 14.0, 20.0, 20.0], 10.0, rgb(0x37D39A))?;
            art.mid(&art.ink.small, "✓", 274.0, 24.0, rgb(0x0B2A20))
        })
    }));
    all
}

/// The panel with its buttons; what is written in the calendar, and where it goes; a list half done; and the panel dressed in a night.
fn quick() -> Vec<Thing> {
    const TILES: [&str; 6] = ["\u{E701}", "\u{E702}", "\u{E70B}", "\u{E787}", "\u{E715}", "\u{E8EF}"];
    // Its buttons and its sliders, on what is there already: a panel so wide, in that colour.
    let keys = |art: &Art, wide: f32, on: Color, ink: Color| -> Result<()> {
        let w = (wide - 32.0 - 16.0) / 3.0;
        for (n, sign) in TILES.into_iter().enumerate() {
            let (x, y, lit) = (16.0 + (w + 8.0) * (n % 3) as f32, 18.0 + 60.0 * (n / 3) as f32, matches!(n, 0 | 3));
            art.block([x, y, w, 52.0], 14.0, if lit { on } else { pale(30) })?;
            art.mid(&art.ink.sign, sign, x + w / 2.0, y + 26.0, if lit { ink } else { WHITE })?;
        }
        for (n, (sign, part)) in [("\u{E706}", 0.72), ("\u{E767}", 0.45)].into_iter().enumerate() {
            let (y, long) = (160.0 + 34.0 * n as f32, wide - 66.0);
            art.mid(&art.ink.sign, sign, 26.0, y, DIM)?;
            art.block([48.0, y - 3.0, long, 6.0], 3.0, pale(44))?;
            art.block([48.0, y - 3.0, long * part, 6.0], 3.0, on)?;
            art.block([48.0 + long * part - 8.0, y - 8.0, 16.0, 16.0], 8.0, WHITE)?;
        }
        Ok(())
    };
    let say = crate::say::<&'static str>;
    let list = [(say("Tent", "Tienda"), true), (say("Torch", "Linterna"), true), (say("Good boots", "Buenas botas"), false)];
    vec![
        painted([84.0, 56.0, 262.0, 226.0], (0.0, 30.0), 60, move |art| {
            art.card([0.0, 0.0, 262.0, 226.0], 24.0)?;
            keys(art, 262.0, accent::now(), accent::ink(accent::now(), accent::WORDS))
        }),
        painted([362.0, 56.0, 258.0, 106.0], (0.0, 24.0), 300, move |art| {
            art.card([0.0, 0.0, 258.0, 106.0], 20.0)?;
            art.block([14.0, 14.0, 230.0, 36.0], 12.0, pale(30))?;
            art.left(&art.ink.bold, say("Dentist tomorrow 15:00", "Dentista mañana 15:00"), 28.0, 32.0, WHITE)
        }),
        painted([376.0, 114.0, 230.0, 36.0], (0.0, -30.0), 900, move |art| {
            art.block([0.0, 6.0, 4.0, 24.0], 2.0, accent::now())?;
            art.left(&art.ink.bold, say("Dentist", "Dentista"), 14.0, 18.0, WHITE)?;
            art.mid(&art.ink.small, say("Tomorrow, 15:00", "Mañana, 15:00"), 176.0, 18.0, DIM)
        }),
        painted([362.0, 174.0, 258.0, 108.0], (0.0, 24.0), 420, move |art| {
            art.card([0.0, 0.0, 258.0, 108.0], 20.0)?;
            for (n, (what, done)) in list.into_iter().enumerate() {
                let y = 24.0 + 26.0 * n as f32;
                art.block([18.0, y - 8.0, 16.0, 16.0], 5.0, if done { accent::now() } else { pale(50) })?;
                if done {
                    art.mid(&art.ink.small, "✓", 26.0, y, accent::ink(accent::now(), accent::WORDS))?;
                }
                art.left(&art.ink.bold, what, 44.0, y, if done { DIM } else { WHITE })?;
            }
            art.block([18.0, 94.0, 222.0, 4.0], 2.0, pale(40))
        }),
        Thing::Grown { from: [380.0, 268.0, 4.0, 4.0], to: [380.0, 268.0, 148.0, 4.0], round: 2.0, tint: accent::now(), wait: 900, slow: true },
        painted([636.0, 56.0, 98.0, 226.0], (30.0, 0.0), 560, |art| {
            art.block([0.0, 0.0, 98.0, 226.0], 22.0, pale(60))?;
            art.shade([1.0, 1.0, 96.0, 224.0], 21.0, 0x1B1F4B, 0x6A4C9C)?;
            for (x, y, r) in [(20.0, 26.0, 2.0), (44.0, 16.0, 1.5), (82.0, 62.0, 2.0), (30.0, 74.0, 1.5), (54.0, 46.0, 1.5)] {
                art.block([x - r, y - r, 2.0 * r, 2.0 * r], r, pale(210))?;
            }
            art.block([62.0, 18.0, 22.0, 22.0], 11.0, rgb(0xFFE3A3))?;
            for (n, sign) in TILES.into_iter().take(4).enumerate() {
                let (x, y) = (12.0 + 39.0 * (n % 2) as f32, 100.0 + 39.0 * (n / 2) as f32);
                art.block([x, y, 34.0, 34.0], 17.0, if n == 0 { rgb(0xFFE3A3) } else { pale(46) })?;
                art.mid(&art.ink.sign, sign, x + 17.0, y + 17.0, if n == 0 { rgb(0x2A2350) } else { WHITE })?;
            }
            art.block([14.0, 196.0, 70.0, 6.0], 3.0, pale(50))?;
            art.block([14.0, 196.0, 44.0, 6.0], 3.0, rgb(0xFFE3A3))
        }),
    ]
}

/// The menu of blocks, which come to their places.
fn start() -> Vec<Thing> {
    const APPS: [(u32, &str); 8] = [
        (0x4F9DFF, "\u{E774}"), (0xFFB454, "\u{E8B7}"), (0x37D39A, "\u{E8BD}"), (0xFF6B81, "\u{E8D6}"),
        (0x9B7BFF, "\u{E943}"), (0x35D0D8, "\u{E715}"), (0xF37BD0, "\u{E722}"), (0x8CA0B8, "\u{E713}"),
    ];
    let block = |at: Box4, from, wait, draw: fn(&Art, f32, f32) -> Result<()>| {
        painted(at, from, wait, move |art| {
            art.block([0.0, 0.0, at[2], at[3]], 14.0, pale(26))?;
            draw(art, at[2], at[3])
        })
    };
    vec![
        painted([148.0, 44.0, 520.0, 262.0], (0.0, 26.0), 60, |art| art.card([0.0, 0.0, 520.0, 262.0], 22.0)),
        block([164.0, 60.0, 270.0, 122.0], (-30.0, 0.0), 260, |art, w, _| {
            for (n, (tint, sign)) in APPS.into_iter().enumerate() {
                let (x, y) = (w / 8.0 + (n % 4) as f32 * w / 4.0, 34.0 + (n / 4) as f32 * 54.0);
                art.shade([x - 19.0, y - 19.0, 38.0, 38.0], 11.0, tint, tint)?;
                art.mid(&art.ink.sign, sign, x, y, WHITE)?;
            }
            Ok(())
        }),
        block([444.0, 60.0, 208.0, 122.0], (30.0, 0.0), 360, |art, w, _| {
            let across = w / 7.0;
            for n in 0..28 {
                let (x, y) = (across * ((n % 7) as f32 + 0.5), 22.0 + (n / 7) as f32 * 26.0);
                let today = n == 16;
                if today {
                    art.block([x - 11.0, y - 11.0, 22.0, 22.0], 11.0, accent::now())?;
                }
                art.mid(&art.ink.small, &(n + 1).to_string(), x, y, if today { accent::ink(accent::now(), accent::WORDS) } else { pale(if n % 7 > 4 { 110 } else { 190 }) })?;
            }
            Ok(())
        }),
        block([164.0, 192.0, 208.0, 98.0], (0.0, 26.0), 460, |art, w, _| {
            art.shade([12.0, 14.0, 70.0, 70.0], 12.0, 0xFF9A62, 0xC2348B)?;
            art.mid(&art.ink.large, "\u{E8D6}", 47.0, 49.0, pale(230))?;
            art.block([96.0, 24.0, 88.0, 7.0], 3.5, pale(220))?;
            art.block([96.0, 39.0, 58.0, 6.0], 3.0, pale(100))?;
            for (n, sign) in ["\u{E892}", "\u{E769}", "\u{E893}"].into_iter().enumerate() {
                art.mid(&art.ink.sign, sign, 106.0 + 32.0 * n as f32, 69.0, WHITE)?;
            }
            debug_assert!(w > 180.0);
            Ok(())
        }),
        block([382.0, 192.0, 124.0, 98.0], (0.0, 26.0), 560, |art, w, _| {
            art.mid(&art.ink.huge, "24:58", w / 2.0, 42.0, WHITE)?;
            art.mid(&art.ink.small, crate::say("Focus", "Concentración"), w / 2.0, 74.0, DIM)
        }),
        block([516.0, 192.0, 136.0, 98.0], (0.0, 26.0), 660, |art, w, _| {
            for (n, (part, tint)) in [(0.62, 0x4F9DFF), (0.38, 0x37D39A), (0.81, 0xFFB454)].into_iter().enumerate() {
                let y = 22.0 + 25.0 * n as f32;
                art.block([14.0, y, w - 28.0, 8.0], 4.0, pale(36))?;
                art.block([14.0, y, (w - 28.0) * part, 8.0], 4.0, rgb(tint))?;
            }
            Ok(())
        }),
    ]
}

/// The big player, and the song's words as they are sung.
fn player() -> Vec<Thing> {
    let say = crate::say::<&'static str>;
    let verses = [
        say("The morning takes its time", "La mañana va sin prisa"),
        say("and the kettle hums along", "y la cafetera canta"),
        say("we leave the window open", "dejo abierta la ventana"),
        say("so the street can learn the song", "que la calle se levanta"),
        say("one more time, one more time", "otra vez, otra vez"),
    ];
    let mut all = vec![
        painted([138.0, 54.0, 540.0, 232.0], (0.0, 30.0), 60, |art| {
            art.card([0.0, 0.0, 540.0, 232.0], 26.0)?;
            art.shade([24.0, 24.0, 104.0, 104.0], 16.0, 0xFF9A62, 0xC2348B)?;
            art.mid(&art.ink.large, "\u{E8D6}", 76.0, 76.0, pale(235))?;
            art.left(&art.ink.bold, crate::say("Open window", "Ventana abierta"), 24.0, 146.0, WHITE)?;
            art.left(&art.ink.small, crate::say("The Kettles", "Las Cafeteras"), 24.0, 166.0, DIM)?;
            art.block([24.0, 186.0, 200.0, 4.0], 2.0, pale(50))?;
            for (n, sign) in ["\u{E892}", "\u{E769}", "\u{E893}"].into_iter().enumerate() {
                art.mid(&art.ink.sign, sign, 88.0 + 36.0 * n as f32, 210.0, WHITE)?;
            }
            // (Pinned: that is its key.)
            art.block([494.0, 14.0, 32.0, 32.0], 16.0, accent::now())?;
            art.mid(&art.ink.sign, "\u{E718}", 510.0, 30.0, accent::ink(accent::now(), accent::WORDS))
        }),
        Thing::Grown { from: [162.0, 240.0, 40.0, 4.0], to: [162.0, 240.0, 150.0, 4.0], round: 2.0, tint: WHITE, wait: 500, slow: true },
        painted([170.0, 246.0, 36.0, 36.0], (0.0, 16.0), 900, |art| art.mid(&art.ink.sign, "\u{EB52}", 18.0, 18.0, rgb(0xFF4D6D))),
    ];
    all.extend(verses.into_iter().enumerate().map(|(n, verse)| {
        painted([398.0, 78.0 + 38.0 * n as f32, 270.0, 34.0], (0.0, 22.0), 420 + 260 * n as u32, move |art| {
            let sung = n == 2;
            art.left(&art.ink.bold, verse, 0.0, 17.0, if sung { WHITE } else { pale([60, 110, 255, 110, 60][n]) })
        })
    }));
    all
}

/// One grows out of the pill and is answered there; others wait behind it, and a code is there to copy.
fn notices() -> Vec<Thing> {
    let pill = [318.0, 270.0, 180.0, 36.0];
    let card = |by: f32| [218.0 + 14.0 * by, 82.0 + 9.0 * by, 380.0 - 28.0 * by, 140.0];
    vec![
        Thing::Grown { from: pill, to: card(2.0), round: 24.0, tint: Color { A: 90, ..CARD }, wait: 620, slow: false },
        Thing::Grown { from: pill, to: card(1.0), round: 24.0, tint: Color { A: 160, ..CARD }, wait: 540, slow: false },
        Thing::Grown { from: pill, to: card(0.0), round: 24.0, tint: Color { A: 255, ..CARD }, wait: 440, slow: false },
        painted(pill, (0.0, 10.0), 0, |art| {
            art.card([0.0, 0.0, 180.0, 36.0], 18.0)?;
            art.left(&art.ink.small, crate::say("Good morning", "Buenos días"), 18.0, 18.0, WHITE)?;
            for (n, tint) in [0x37D39A, 0x6E7BFF].into_iter().enumerate() {
                art.block([116.0 + 13.0 * n as f32, 8.0, 20.0, 20.0], 10.0, CARD)?;
                art.block([117.0 + 13.0 * n as f32, 9.0, 18.0, 18.0], 9.0, rgb(tint))?;
            }
            art.block([152.0, 10.0, 16.0, 16.0], 8.0, accent::now())?;
            art.mid(&art.ink.small, "3", 160.0, 18.0, accent::ink(accent::now(), accent::WORDS))
        }),
        painted([218.0, 82.0, 380.0, 140.0], (0.0, 20.0), 760, |art| {
            art.shade([20.0, 20.0, 44.0, 44.0], 22.0, 0x5CE0B0, 0x1E9E77)?;
            art.mid(&art.ink.bold, "A", 42.0, 42.0, WHITE)?;
            art.left(&art.ink.bold, "Ana", 78.0, 32.0, WHITE)?;
            art.left(&art.ink.line, crate::say("Still on for dinner tonight?", "¿Sigue en pie la cena de hoy?"), 78.0, 53.0, pale(200))?;
            art.block([344.0, 16.0, 22.0, 22.0], 11.0, pale(40))?;
            art.mid(&art.ink.small, "✕", 355.0, 27.0, pale(200))
        }),
        painted([238.0, 166.0, 252.0, 38.0], (0.0, 16.0), 1050, |art| {
            art.block([0.0, 0.0, 252.0, 38.0], 14.0, pale(30))?;
            art.left(&art.ink.line, crate::say("Of course! At nine", "¡Claro! A las nueve"), 14.0, 19.0, WHITE)
        }),
        painted([500.0, 166.0, 78.0, 38.0], (0.0, 16.0), 1150, |art| {
            art.block([0.0, 0.0, 78.0, 38.0], 14.0, accent::now())?;
            art.mid(&art.ink.sign, "\u{E724}", 39.0, 19.0, accent::ink(accent::now(), accent::WORDS))
        }),
        painted([630.0, 98.0, 158.0, 104.0], (30.0, 0.0), 1500, |art| {
            art.card([0.0, 0.0, 158.0, 104.0], 20.0)?;
            art.mid(&art.ink.huge, "482 913", 79.0, 38.0, WHITE)?;
            art.block([24.0, 66.0, 110.0, 26.0], 13.0, pale(34))?;
            art.mid(&art.ink.small, crate::say("Copy", "Copiar"), 79.0, 79.0, WHITE)
        }),
    ]
}

/// The bar over windows of every colour: they are seen through it, dim, and its edge glows with each.
fn glass() -> Vec<Thing> {
    const TINTS: [u32; 5] = [0xFF6B81, 0xFFB454, 0x37D39A, 0x4F9DFF, 0x9B7BFF];
    const BAR: Box4 = [78.0, 218.0, 660.0, 52.0];
    let mut all: Vec<Thing> = TINTS.into_iter().enumerate().map(|(n, tint)| {
        let y = [104.0, 70.0, 122.0, 62.0, 96.0][n];
        painted([98.0 + 128.0 * n as f32, y, 116.0, 286.0 - y], (0.0, 40.0), 60 + 90 * n as u32, move |art| {
            let h = 286.0 - y;
            art.block([0.0, 0.0, 116.0, h], 14.0, rgb(tint))?;
            art.block([14.0, 14.0, 40.0, 6.0], 3.0, pale(220))?;
            (0..3).try_for_each(|i| art.block([14.0, 34.0 + 14.0 * i as f32, [82.0, 64.0, 74.0][i], 5.0], 2.5, pale(110)))
        })
    }).collect();
    // The colours across the bar, each under its window: so much of them, and so much white or black.
    let across = |part: f32, with: f32| -> Vec<(f32, Color)> {
        let mix = |v: u8| (f32::from(v) * part + 255.0 * with) as u8;
        TINTS.into_iter().enumerate().map(|(n, tint)| ((78.0 + 128.0 * n as f32) / BAR[2], rgb(tint))).map(|(at, c)| (at, Color { A: 255, R: mix(c.R), G: mix(c.G), B: mix(c.B) })).collect()
    };
    let (rim, through) = (across(0.7, 0.3), across(0.36, 0.04));
    all.push(painted(BAR, (0.0, 30.0), 620, move |art| {
        let [_, _, w, h] = BAR;
        washed(art.dc, art.at([0.0, 0.0, w, h], h / 2.0), &rim)?;
        washed(art.dc, art.at([2.0, 2.0, w - 4.0, h - 4.0], h / 2.0 - 2.0), &through)?;
        art.block([24.0, 16.0, 20.0, 20.0], 6.0, WHITE)?;
        art.block([58.0, 23.0, 74.0, 6.0], 3.0, pale(210))?;
        (0..6).try_for_each(|i| art.block([230.0 + 34.0 * i as f32, 14.0, 24.0, 24.0], 7.0, pale(if i == 1 { 255 } else { 150 })))?;
        for (i, sign) in ["\u{E701}", "\u{E767}", "\u{E83F}"].into_iter().enumerate() {
            art.mid(&art.ink.sign, sign, 518.0 + 26.0 * i as f32, 26.0, WHITE)?;
        }
        art.mid(&art.ink.small, "9:41", 616.0, 26.0, WHITE)
    }));
    all
}

/// The windows in depth, which open out from the middle.
fn carousel() -> Vec<Thing> {
    let window = |at: Box4, from: f32, wait: u32, tints: (u32, u32), dark: u8| {
        painted(at, (from, 0.0), wait, move |art| {
            let [_, _, w, h] = at;
            let r = h / 16.0;
            art.shade([0.0, 0.0, w, h], r, tints.0, tints.1)?;
            let bar = h * 0.12;
            art.block([0.0, 0.0, w, bar + r], r, Color { A: 90, R: 0, G: 0, B: 0 })?;
            for n in 0..3 {
                art.block([w - bar * (0.8 + 0.7 * n as f32), bar * 0.42, bar * 0.36, bar * 0.36], bar * 0.18, pale(190))?;
            }
            art.block([w * 0.06, h * 0.26, w * 0.24, h * 0.64], r * 0.7, pale(40))?;
            for (n, long) in [0.52, 0.6, 0.38, 0.56, 0.3].into_iter().enumerate() {
                art.block([w * 0.36, h * (0.28 + 0.12 * n as f32), w * long, h * 0.05], h * 0.025, pale(if n == 0 { 220 } else { 110 }))?;
            }
            // (Further away, darker.)
            art.block([0.0, 0.0, w, h], r, Color { A: dark, R: 10, G: 14, B: 28 })
        })
    };
    vec![
        window([58.0, 100.0, 168.0, 112.0], 200.0, 140, (0xFFB454, 0xB5522E), 130),
        window([590.0, 100.0, 168.0, 112.0], -200.0, 140, (0x9B7BFF, 0x4A2E9E), 130),
        window([148.0, 80.0, 228.0, 152.0], 120.0, 220, (0x37D39A, 0x12604A), 70),
        window([440.0, 80.0, 228.0, 152.0], -120.0, 220, (0xFF6B81, 0x9C2347), 70),
        window([258.0, 58.0, 300.0, 196.0], 0.0, 60, (0x4F9DFF, 0x1F4AA8), 0),
        painted([318.0, 268.0, 180.0, 36.0], (0.0, 16.0), 520, |art| {
            art.card([0.0, 0.0, 180.0, 36.0], 18.0)?;
            art.shade([14.0, 9.0, 18.0, 18.0], 5.0, 0x4F9DFF, 0x4F9DFF)?;
            art.left(&art.ink.small, crate::say("Holiday photos", "Fotos de las vacaciones"), 40.0, 18.0, WHITE)
        }),
    ]
}
