//! The welcome tour: a small window in the middle of the main screen the first time lumbak runs, of the settings' material
//! and made of their pieces. Five steps, each a thing to choose or to know; what is chosen is done at once, as from the
//! settings, so leaving in the middle undoes nothing. Once closed, however it was, it is written down as seen
//! (`State::welcomed`), and the settings' System page has it again.
//!
//! The same little bar carries the character all the way through. Its part of the window stays clear even mid-jump. And done
//! with the tour, it leaps from that bar to the real one ([`Welcome::finish`]).
use super::*;
use super::tour::{self, Frame, Lookout, Mood};
use lumbak_compose::{Berth, Foothold, Mote, PAINTS, Puppet, Swing, ball};
use lumbak_core::accent::{Accent, PRESETS};
use lumbak_core::edge::Edge;
use lumbak_core::settings::{Glass, Look};
use lumbak_core::tint::{Dye, mix};
use std::time::{Duration, Instant};

const SIZE: (f32, f32) = (720.0, 656.0);
/// From the window's edges to what is in it, and where that starts under a step's name.
const EDGE: f32 = 40.0;
const FIRST: f32 = 242.0;
/// The buttons' strip along the bottom.
const FOOT: f32 = 76.0;
/// The picture of a thing to know.
const PICTURE: f32 = 150.0;
const SMALL: f32 = 116.0;
const BIG: f32 = 206.0;
const STAY: u32 = 1880;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Hello,
    Look,
    Colour,
    Know,
    Ready,
}

impl Step {
    const ALL: [Step; 5] = [Step::Hello, Step::Look, Step::Colour, Step::Know, Step::Ready];

    fn beside(self, back: bool) -> Option<Step> {
        let n = if back { (self as usize).checked_sub(1)? } else { self as usize + 1 };
        Self::ALL.get(n).copied()
    }

    /// What its lit button does.
    fn main(self) -> Ask {
        self.beside(false).map_or(Ask::Leave, Ask::To)
    }
}

/// What a button of the tour asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask {
    To(Step),
    Leave,
    Settings,
}

/// What a key does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Does {
    Nothing,
    Ask(Ask),
    /// What the light is on.
    Press,
    /// The light goes to the next thing to click, or back to the one before.
    Light(bool),
}

/// `lit`: the keys have the light on something. `shift`: that key is down.
fn key(step: Step, key: usize, lit: bool, shift: bool) -> Does {
    let turn = |back| step.beside(back).map_or(Does::Nothing, |to| Does::Ask(Ask::To(to)));
    match key {
        ESC | CLOSE => Does::Ask(Ask::Leave),
        0x25 => turn(true),
        0x27 => turn(false),
        0x0D | 0x20 if lit => Does::Press,
        0x0D => Does::Ask(step.main()),
        0x09 => Does::Light(shift),
        0x26 => Does::Light(true),
        0x28 => Does::Light(false),
        _ => Does::Nothing,
    }
}

fn title() -> &'static str {
    crate::say("Welcome to lumbak", "Te damos la bienvenida a lumbak")
}

/// A step's name, and the line under it.
fn told(step: Step) -> (&'static str, &'static str) {
    let say = crate::say::<&'static str>;
    match step {
        Step::Hello => (say("Hi, I'm lumbak", "Hola, soy lumbak"), say("Your new taskbar. A few quick choices and it is yours.", "Tu nueva barra de tareas. Eliges un par de cosas y es tuya.")),
        Step::Look => (say("Your bar", "Tu barra"), say("Pick a style. The bar changes as you do.", "Elige un estilo. La barra cambia al momento.")),
        Step::Colour => (say("Your color", "Tu color"), say("Any other color is in Settings, under Appearance.", "Cualquier otro color está en Ajustes, en Apariencia.")),
        Step::Know => (say("Good to know", "Conviene saberlo"), say("Three things, and you know your way around.", "Tres cosas y ya te manejas.")),
        Step::Ready => (say("All set", "Todo listo"), say("Everything here can be changed later, in Settings.", "Todo esto se puede cambiar luego en Ajustes.")),
    }
}

/// The three things to know, each with what it is about. Windows' looks have no main pill and aren't put in order.
fn lessons(flat: bool) -> [(&'static str, &'static str); 3] {
    let say = crate::say::<&'static str>;
    [
        if flat {
            (say("Everything opens from the bar", "Todo se abre desde la barra"), say("Click the sound, the clock or the notifications for their panels.", "Haz clic en el sonido, el reloj o los avisos y sale su panel."))
        } else {
            (say("The main pill", "La píldora principal"), say("It tells what is going on: a song, a notification. Click it for more.", "Cuenta lo que pasa: una canción, un aviso. Haz clic para ver más."))
        },
        (say("Right click for the options", "Clic derecho para las opciones"), say("On the bar, its settings. On an app, what you can do with it.", "En la barra, sus ajustes. En una app, lo que puedes hacer con ella.")),
        if flat {
            (say("Your apps, in your order", "Tus apps, en tu orden"), say("Drag them along the bar. A right click pins one there.", "Arrástralas por la barra. Con clic derecho se anclan."))
        } else {
            (say("Put it in your order", "Ponla en tu orden"), say("Drag the apps, and any other part of the bar too.", "Arrastra las apps, y también cualquier otra parte de la barra."))
        },
    ]
}

impl Plan<'_> {
    /// What that step holds, `w` px across.
    fn step(&mut self, step: Step, chosen: &Settings, w: f32) -> Result<()> {
        let say = crate::say::<&'static str>;
        let (name, line) = told(step);
        let (x, top) = (self.px(EDGE), self.px(FIRST));
        let inner = w - 2.0 * x;
        // At its ends the character is over what it says; between them, what there is to choose is under it.
        if let Some((_, y)) = stands(step) {
            for (pen, what, y) in [(Pen::Title, name, y), (Pen::Dim, line, y + 34.0)] {
                let wide = self.wide(pen, what)?;
                self.word(pen, what, ((w - wide) / 2.0).round(), self.px(y), inner)?;
            }
        } else {
            self.word(Pen::Title, name, x, self.px(180.0), inner)?;
            self.word(Pen::Dim, line, x, self.px(212.0), inner)?;
        }
        match step {
            Step::Hello => {}
            // (It has no more height than for two lines.)
            Step::Look => _ = self.looks(x, top, inner, (4, false), chosen)?,
            Step::Colour => {
                // (All but the last, picked by hand: that takes the settings' own card.)
                let mut offered = icons::accents(chosen, false);
                offered.pop();
                let end = self.rows(x, top, inner, &[(
                    say("Accent color", "Color de acento"),
                    say("On whatever is on or chosen.", "En todo lo que está encendido o elegido."),
                    Control::Swatches(&offered),
                    true,
                )])?;
                if chosen.look.flat() {
                    self.note(say("This style has a glass of its own: that is all there is to choose.", "Este estilo tiene su propio cristal: no hay más que elegir."), x, end, inner)?;
                } else {
                    let glass = |glass, name| (glass, name, Settings { islands_glass: glass, ..chosen.clone() }, chosen.islands_glass == glass);
                    let end = self.cards((x, end + self.px(14.0), inner), &[glass(Glass::Blur, say("Blurred", "Borroso")), glass(Glass::Liquid, say("Liquid", "Líquido"))], Plan::glass, true)?;
                    self.note(say("What the bar is made of.", "De qué está hecha la barra."), x, end, inner)?;
                }
            }
            Step::Know => {
                let (pad, pic, gap) = (self.px(8.0), (self.px(PICTURE), self.px(CARD.0)), self.px(9.0));
                let high = pic.1 + 2.0 * pad;
                for (n, (name, about)) in lessons(chosen.look.flat()).into_iter().enumerate() {
                    let at = Shape { x, y: top + n as f32 * (high + gap), w: inner, h: high, r: self.px(14.0) };
                    self.fill(at, RAISED);
                    self.desk(1.0, Shape { x: at.x + pad, y: at.y + pad, w: pic.0, h: pic.1, r: 0.0 }, |plan, at| plan.lesson(n, chosen.look, at));
                    let (from, mid) = (at.x + pad + pic.0 + self.px(18.0), at.y + high / 2.0);
                    let room = at.x + at.w - pad - from;
                    self.word(Pen::Face, name, from, mid - self.px(10.0), room)?;
                    self.word(Pen::Dim, about, from, mid + self.px(11.0), room)?;
                }
            }
            Step::Ready => {
                let wide = self.px(460.0).min(inner);
                self.rows(((w - wide) / 2.0).round(), self.px(372.0), wide, &[(
                    say("Start with Windows", "Iniciar con Windows"),
                    say("The bar is there when you sign in.", "La barra está ahí al iniciar sesión."),
                    Control::Switch(chosen.start_with_windows, Some(Settings { start_with_windows: !chosen.start_with_windows, ..chosen.clone() })),
                    true,
                )])?;
            }
        }
        Ok(())
    }

    /// The strip under it: back (or away, from the first), which step it is, and on.
    fn foot(&mut self, step: Step, w: f32) -> Result<()> {
        let say = crate::say::<&'static str>;
        let (edge, high, mid) = (self.px(EDGE), self.px(34.0), self.px(FOOT / 2.0 - 4.0));
        let place = |x: f32, w: f32| Shape { x, y: mid - high / 2.0, w, h: high, r: high / 2.0 };
        let (quiet, to) = step.beside(true).map_or((say("Skip", "Saltar"), Ask::Leave), |to| (say("Back", "Atrás"), Ask::To(to)));
        let (wide, pad) = (self.wide(Pen::Dim, quiet)?, self.px(16.0));
        self.word(Pen::Dim, quiet, edge, mid, f32::MAX)?;
        self.spots.push((place(edge - pad, wide + 2.0 * pad), Act::Tour(to)));

        let on = match step {
            Step::Hello => say("Start", "Empezar"),
            Step::Ready => say("Done", "Listo"),
            _ => say("Next", "Siguiente"),
        };
        let word = self.wide(Pen::Face, on)?;
        let wide = (word + self.px(44.0)).max(self.px(104.0));
        let lit = place(w - edge - wide, wide);
        self.moving.push(Moving { at: lit, opacity: 1.0, knob: false });
        self.word(Pen::Face, on, lit.x + ((wide - word) / 2.0).round(), mid, f32::MAX)?;
        self.spots.push((lit, Act::Tour(step.main())));
        if step == Step::Ready {
            let what = say("Open settings", "Abrir ajustes");
            let wide = self.wide(Pen::Face, what)? + self.px(36.0);
            let at = place(lit.x - self.px(10.0) - wide, wide);
            self.fill(at, RAISED);
            self.word(Pen::Face, what, at.x + self.px(18.0), mid, f32::MAX)?;
            self.spots.push((at, Act::Tour(Ask::Settings)));
        }

        // The dots, and the longer one that goes from one to the next.
        let (dot, apart) = (self.px(6.0), self.px(18.0));
        let from = ((w - apart * (Step::ALL.len() - 1) as f32) / 2.0).round();
        for n in 0..Step::ALL.len() {
            self.fill(Shape { x: from + apart * n as f32 - dot / 2.0, y: mid - dot / 2.0, w: dot, h: dot, r: dot / 2.0 }, Color { A: 60, ..WHITE });
        }
        self.moving.push(Moving { at: Shape { x: from + apart * step as usize as f32 - dot * 1.5, y: mid - dot / 2.0, w: 3.0 * dot, h: dot, r: dot / 2.0 }, opacity: 1.0, knob: false });
        Ok(())
    }

    /// Lines of a window with a pill over them: blurred, nothing of them is told; liquid, they bend under its edge.
    fn glass(&mut self, glass: Glass, at: Shape) {
        let s = self.scale;
        let px = |v: f32| (v * s).round();
        let mut block = |x: f32, y: f32, w: f32, h: f32, r: f32, tint: Color| self.fills.push((Shape { x: at.x + x, y: at.y + y, w, h, r }, tint));
        let (mid, w, h) = ((at.w / 2.0).round(), px(136.0), px(30.0));
        let (x, y) = (mid - w / 2.0, ((at.h - h) / 2.0).round());
        let stripes = [(-84.0, 14.0), (-52.0, 8.0), (-26.0, 18.0), (12.0, 10.0), (40.0, 16.0), (76.0, 8.0)];
        let stripe = |n: usize| if n.is_multiple_of(2) { Color { A: 150, ..WHITE } } else { accent::now() };
        for (n, (from, wide)) in stripes.into_iter().enumerate() {
            block(mid + px(from), px(12.0), px(wide), at.h - px(24.0), px(2.0), stripe(n));
        }
        if glass == Glass::Blur {
            block(x, y, w, h, h / 2.0, Color { A: 236, R: 62, G: 72, B: 100 });
            return;
        }
        // Its rim is light, and inside it what is behind is there, closer together.
        let rim = px(1.5).max(1.0);
        block(x, y, w, h, h / 2.0, Color { A: 230, ..WHITE });
        block(x + rim, y + rim, w - 2.0 * rim, h - 2.0 * rim, h / 2.0 - rim, Color { A: 255, R: 34, G: 42, B: 68 });
        for (n, (from, wide)) in stripes.into_iter().enumerate() {
            block(mid + px(from * 0.62), y + px(5.0), px(wide * 0.62), h - px(10.0), px(2.0), stripe(n));
        }
    }

    /// The bar as `look` has it, and on it thing `n` to know: a panel over what it comes out of, a right click with its
    /// menu, or a part that is being dragged.
    fn lesson(&mut self, n: usize, look: Look, at: Shape) {
        self.picture(look, at);
        let s = self.scale;
        let px = |v: f32| (v * s).round();
        let mut block = |x: f32, y: f32, w: f32, h: f32, r: f32, tint: Color| self.fills.push((Shape { x: at.x + x, y: at.y + y, w, h, r }, tint));
        let (flat, islands, mac) = (look.flat(), look == Look::Islands, look == Look::Macos);
        let (lit, light, line) = (accent::now(), Color { A: 215, ..WHITE }, Color { A: 110, ..WHITE });
        // (`picture` has its pills in the middle and its other bars from side to side.)
        let (pills, over, r) = (((at.w - px(134.0)) / 2.0).round(), at.h - px(if islands { 20.0 } else { 18.0 }), px(if flat { 1.0 } else { 6.0 }));
        match n {
            0 => {
                let (w, h) = (px(58.0), px(42.0));
                // (Under the menu bar.)
                let over = if mac { px(10.0) + h } else { over };
                let x = if flat { at.w - w - px(4.0) } else if islands { pills } else { px(5.0) };
                block(x, over - h, w, h, r, DARK);
                block(x + px(7.0), over - h + px(8.0), px(12.0), px(12.0), px(3.0), lit);
                block(x + px(24.0), over - h + px(9.0), px(26.0), px(3.0), px(1.5), light);
                block(x + px(24.0), over - h + px(15.0), px(18.0), px(3.0), px(1.5), line);
                block(x + px(7.0), over - h + px(27.0), w - px(14.0), px(3.0), px(1.5), line);
                block(x + px(7.0), over - h + px(33.0), px(30.0), px(3.0), px(1.5), line);
                // What it comes out of.
                if islands {
                    block(x, at.h - px(16.0), px(26.0), px(11.0), px(5.5), lit);
                    block(x + px(6.0), at.h - px(12.0), px(14.0), px(3.0), px(1.5), light);
                } else if mac {
                    block(px(5.0), px(2.0), px(20.0), px(3.0), px(1.5), lit);
                } else {
                    block(if flat { at.w - px(22.0) } else { px(8.0) }, at.h - px(8.0), px(16.0), px(3.0), px(1.5), lit);
                }
            }
            1 => {
                let (w, h) = (px(48.0), px(40.0));
                let x = if flat { px(20.0) } else { (at.w / 2.0).round() - px(26.0) };
                block(x, over - h, w, h, r, DARK);
                block(x + px(4.0), over - h + px(4.0), w - px(8.0), px(10.0), r.min(px(3.0)), Color { A: 150, ..lit });
                for n in 0..3 {
                    block(x + px(8.0), over - h + px(7.5 + 11.0 * n as f32), px([26.0, 30.0, 20.0][n]), px(3.0), px(1.5), if n == 0 { light } else { line });
                }
                // The mouse, its right button down.
                let (x, y) = (x + w + px(9.0), over - px(32.0));
                block(x, y, px(18.0), px(26.0), px(9.0), light);
                block(x + px(9.0), y, px(9.0), px(12.0), px(4.0), lit);
                block(x + px(8.0), y, px(1.0).max(1.0), px(12.0), 0.0, Color { A: 255, R: 44, G: 54, B: 84 });
            }
            _ if flat => {
                // An app, up from its row.
                block(px(46.0), over - px(14.0), px(11.0), px(11.0), px(1.0), lit);
                block(px(50.0), over - px(1.0), px(3.0), px(3.0), px(1.5), line);
            }
            _ if mac => {
                // A widget, down from the menu bar.
                block(at.w - px(40.0), px(12.0), px(26.0), px(14.0), px(7.0), lit);
                block(at.w - px(34.0), px(17.5), px(14.0), px(3.0), px(1.5), light);
            }
            _ => {
                // A pill, up from its place.
                let (x, y) = if islands { (pills + px(86.0), at.h - px(16.0)) } else { (at.w - px(26.0), at.h - px(12.0)) };
                if islands {
                    block(x, y, px(20.0), px(11.0), px(5.5), Color { A: 255, R: 44, G: 54, B: 84 });
                }
                block(x, y, px(20.0), px(11.0), px(5.5), Color { A: 46, ..WHITE });
                block(x - px(13.0), y - px(24.0), px(26.0), px(14.0), px(7.0), lit);
                block(x - px(7.0), y - px(18.5), px(14.0), px(3.0), px(1.5), light);
            }
        }
    }
}

/// How big the character is in that step and where its name goes under it. None: it is a small one, beside what there is.
fn stands(step: Step) -> Option<(f32, f32)> {
    match step {
        Step::Hello => Some((BIG, 250.0)),
        Step::Ready => Some((BIG, 258.0)),
        _ => None,
    }
}

/// (With that off the character is there, and still.)
pub use lumbak_compose::moves;

/// All landings and the whole path between them fit above the first line of text.
fn places(step: Step, spots: &[(Shape, Act)], chosen: &Settings, glass: bool, (scale, w): (f32, f32)) -> Vec<Foothold> {
    if let Some((side, _)) = stands(step) {
        return vec![Foothold { mid: w / 2.0, foot: 146.0 * scale, side: side * scale }];
    }
    let small = |mid: f32| Foothold { mid: mid.clamp(124.0 * scale, w - 124.0 * scale), foot: 101.0 * scale, side: SMALL * scale };
    if step == Step::Know {
        return [-186.0, 0.0, 186.0].map(|x| small(w / 2.0 + x * scale)).to_vec();
    }
    let glass = glass && step == Step::Colour && !chosen.look.flat();
    let is = |spot: &&(Shape, Act)| matches!(&spot.1, Act::Become(to) if to == chosen);
    let at = if glass { spots.iter().rfind(is) } else { spots.iter().find(is) };
    let mid = at.map_or(w / 2.0, |(at, _)| at.x + at.w / 2.0);
    // Each swatch gets a distinct landing even near the close button.
    vec![small(if !glass && step == Step::Colour { w / 2.0 + (mid - w / 2.0) * 0.78 } else { mid })]
}

/// Where the leap to the real bar lands, whole on a screen `wide` px across, and where it goes in: the middle of what is at
/// `on`.
fn landing(on: Shape, scale: f32, edge: Edge, wide: f32) -> [Foothold; 2] {
    let (mid, middle, side) = (on.x + on.w / 2.0, on.y + on.h / 2.0, 76.0 * scale);
    let into = Foothold { mid, foot: middle, side: 0.01 };
    // (There is only something to stand on where the bar is at the bottom.)
    let foot = if edge == Edge::Bottom { on.y } else { middle + 12.0 * scale };
    [Foothold { mid: mid.clamp(side * 0.5, wide - side * 0.5), foot, side }, into]
}

fn reaction(step: Step, glass: bool) -> Mood {
    match step {
        Step::Hello => Mood::Wake,
        Step::Ready => Mood::Delight,
        Step::Colour if glass => Mood::Play,
        Step::Colour => Mood::Delight,
        Step::Know | Step::Look => Mood::Nod,
    }
}

/// Four islands, five apps and the status marks. The same shapes join into a single bar and split again.
struct Model {
    shapes: Vec<(Plate, Color)>,
    glow: Mote,
    accent: Color,
    lit: bool,
    ring: Plate,
}

fn miniature(step: Step, chosen: &Settings, scale: f32, w: f32) -> Vec<(Shape, Color)> {
    let (flat, split) = (chosen.look.flat(), chosen.look == Look::Islands);
    let large = stands(step).is_some();
    let k = if large { 0.76 } else { 1.0 };
    let width = if flat { 596.0 } else { 544.0 } * k;
    let left = (w / scale - width) / 2.0;
    let y = if large { 158.0 } else { 111.0 };
    let h = if large { 32.0 } else { 26.0 };
    let gap = if split { 7.0 } else { 0.0 };
    let glass = !flat && chosen.islands_glass == Glass::Liquid;
    let dye = chosen.dye(accent::rgb());
    let [r, g, b, cover] = dye.on([TINT.R, TINT.G, TINT.B, TINT.A]);
    let ground = match chosen.look {
        Look::Windows10 => Color { A: 245, R: 12, G: 12, B: 14 },
        Look::Windows81 => Color { A: 255, R: 43, G: 108, B: 158 },
        Look::Windows7 => Color { A: 160, R: 89, G: 141, B: 190 },
        Look::WindowsVista => Color { A: 235, R: 26, G: 32, B: 38 },
        _ if glass && dye == Dye::default() => Color { A: 48, ..WHITE },
        _ if glass => Color { A: cover, R: r, G: g, B: b },
        // (What is behind it, blurred, under the bar's own tint.)
        _ => Color { A: 244, ..accent::colour(mix([64, 71, 94], [r, g, b], f32::from(cover) / 255.0)) },
    };
    let mut shapes = Vec::new();
    let mut set = |x: f32, down: f32, wide: f32, high: f32, radius: f32, tint| {
        let px = |v: f32| (v * scale).round();
        shapes.push((Shape { x: px(left + x), y: px(y + down + (h - high) / 2.0), w: px(left + x + wide) - px(left + x), h: px(high), r: px(radius) }, tint));
    };
    let light = Color { A: 202, ..WHITE };
    // (macOS': a menu bar and a Dock. Of the four parts two are not to be seen, behind the Dock.)
    if chosen.look == Look::Macos {
        let (bar, dock, down) = (6.0 - 0.5 * h, 24.0 * 5.0 + 10.0, 18.0); // (the character stands on the first)
        let from = (width - dock) / 2.0;
        set(0.0, bar, width, 12.0, 3.0, ground);
        set(from, down, dock, 26.0, 8.0, ground);
        for _ in 0..2 {
            set(width / 2.0, down, 1.0, 1.0, 0.0, Color { A: 0, ..WHITE });
        }
        set(8.0, bar, 40.0, 4.0, 2.0, accent::now());
        for n in 0..5 {
            set(from + 9.0 + 24.0 * n as f32, down, 16.0, 16.0, 4.5, if n == 1 { accent::now() } else { light });
        }
        for n in 0..3 {
            set(width - 84.0 + 12.0 * n as f32, bar, 4.0, 4.0, 2.0, light);
        }
        set(width - 42.0, bar, 32.0, 4.0, 2.0, light);
        return shapes;
    }
    let mut place = |x: f32, wide: f32, high: f32, radius: f32, tint| set(x, 0.0, wide, high, radius, tint);
    let mut x = 0.0;
    for fraction in [0.23, 0.42, 0.18, 0.17] {
        let wide = (width - 3.0 * gap) * fraction;
        place(x, wide, h, if split { h / 2.0 } else { 0.0 }, ground);
        x += wide + gap;
    }
    place(14.0, if flat { 12.0 } else { 0.23 * width - 32.0 }, if flat { 12.0 } else { 5.0 }, if flat { 1.0 } else { 2.5 }, accent::now());
    let start = if flat { 48.0 } else { width * 0.44 - 53.0 };
    for n in 0..5 {
        place(start + 24.0 * n as f32, 12.0, 12.0, if flat { 1.0 } else { 4.0 }, if n == 1 { accent::now() } else { light });
    }
    for n in 0..3 {
        place(width * 0.74 - 14.0 + 13.0 * n as f32, 5.0, 5.0, 2.5, light);
    }
    place(width * 0.91 - 16.0, 32.0, 5.0, 2.5, light);
    shapes
}

impl Model {
    fn glow_at(body: &Body, mid: f32, large: bool) -> Berth {
        let scale = body.scale;
        let (y, w, h) = if large { (132.0, 670.0, 388.0) } else { (94.0, 490.0, 236.0) };
        Berth { mid: (mid, y * scale), size: (w * scale, h * scale) }
    }

    fn glow(painter: &Painter, body: &Body, at: Berth) -> Result<Mote> {
        let halo = Mote::new(painter, (192.0, 192.0), at, |dc| {
            let ink = |a| Color { A: a, ..accent::now() };
            ball(dc, Shape { w: 192.0, h: 192.0, ..Shape::default() }, (0.5, 0.5), &[(0.0, ink(78)), (0.48, ink(28)), (1.0, ink(0))])
        })?;
        body.stage.visual().Children()?.InsertAtBottom(halo.visual())?;
        if body.moves {
            halo.visual().SetOpacity(0.0)?;
            halo.show(1.0, 260)?;
        }
        Ok(halo)
    }

    fn new(painter: &Painter, step: Step, chosen: &Settings, body: &Body) -> Result<Self> {
        let mut shapes = Vec::new();
        for (at, tint) in miniature(step, chosen, body.scale, body.size.0) {
            let from = if body.moves { Shape { x: body.size.0 / 2.0, w: 1.0, ..at } } else { at };
            let plate = Plate::new(painter, from, tint)?;
            body.stage.visual().Children()?.InsertAtTop(plate.visual())?;
            plate.go(at)?;
            shapes.push((plate, tint));
        }
        let ring = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 1.0, h: 1.0, r: 0.0 }, Color { A: 0, ..WHITE })?;
        ring.edge_of(painter, 2.0 * body.scale, accent::LIVE)?;
        let ring = ring.hidden()?;
        body.stage.visual().Children()?.InsertAtTop(ring.visual())?;
        let glow = Self::glow(painter, body, Self::glow_at(body, body.size.0 / 2.0, stands(step).is_some()))?;
        Ok(Self { shapes, ring, glow, accent: accent::now(), lit: false })
    }

    fn set(&mut self, step: Step, chosen: &Settings, body: &Body, target: Option<Shape>) -> Result<()> {
        for ((plate, was), (at, tint)) in self.shapes.iter_mut().zip(miniature(step, chosen, body.scale, body.size.0)) {
            if at != plate.to() {
                if body.moves { plate.go(at)? } else { plate.put(at)? }
            }
            if *was != tint {
                if body.moves { plate.tint(tint)? } else { plate.tint_now(tint)? }
                *was = tint;
            }
        }
        if let Some(at) = target && at != self.ring.to() {
            if !body.moves || !self.lit { self.ring.put(at)? } else { self.ring.go(at)? }
        }
        if self.lit != target.is_some() {
            self.lit = target.is_some();
            let seen = if self.lit { 1.0 } else { 0.0 };
            if body.moves { self.ring.fade_after(if self.lit { 220 } else { 0 }, seen)? } else { self.ring.visual().SetOpacity(seen)? }
        }
        Ok(())
    }
}

/// The step, the strip under it, and the cross: by their number in `Body::leaves`.
const PARTS: usize = 3;
const STEP: usize = 0;
const STRIP: usize = 1;

struct Body {
    /// The monitor's, and what all is drawn at: less, on a screen it doesn't fit in.
    on: f32,
    scale: f32,
    size: (f32, f32),
    texts: [Text; 7],
    moves: bool,
    stage: Surface,
    shift: f32,
    leaves: [Frame; PARTS],
}

impl Body {
    /// The bar, character and words move as one, so even a reversal cannot take one over another.
    fn shift(step: Step, scale: f32) -> f32 {
        (scale * match step { Step::Hello => 118.0, Step::Ready => 52.0, _ => 0.0 }).round()
    }

    fn local(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (x, y - self.shift)
    }

    fn new(painter: &Painter, window: &Window, step: Step, chosen: &Settings) -> Result<Body> {
        let (size, on) = (window.fit(SIZE.0, SIZE.1), window.scale());
        let scale = on * (size.0 / (SIZE.0 * on)).min(size.1 / (SIZE.1 * on)).min(1.0);
        let texts = pens(painter, scale, 24.0)?;
        let moves = moves();
        let stage = Surface::new(painter, 1, 1)?;
        let shift = Self::shift(step, scale);
        stage.place(0.0, shift)?;
        window.hold(stage.visual())?;
        let leaf = |n| Body::leaf(painter, n, step, chosen, &texts, scale, size);
        let leaves = [leaf(0)?, leaf(1)?, leaf(2)?];
        stage.visual().Children()?.InsertAtTop(leaves[STEP].back.visual())?;
        window.hold(leaves[STRIP].back.visual())?;
        window.hold(leaves[2].back.visual())?;
        if moves {
            leaves[STEP].enter(scale, 40)?;
            leaves[STRIP].enter(scale, 110)?;
        }
        Ok(Body { on, scale, size, texts, moves, stage, shift, leaves })
    }

    /// Where that part is in the window.
    fn at(n: usize, scale: f32, (w, h): (f32, f32)) -> Shape {
        let px = |v: f32| (v * scale).round();
        match n {
            STEP => Shape { x: 0.0, y: 0.0, w, h: h - px(FOOT), r: 0.0 },
            STRIP => Shape { x: 0.0, y: h - px(FOOT), w, h: px(FOOT), r: 0.0 },
            _ => Shape { x: w - px(CORNER + TOP.0), y: px(CORNER), w: px(TOP.0), h: px(TOP.1), r: px(10.0) },
        }
    }

    fn plan<'a>(n: usize, step: Step, chosen: &Settings, texts: &'a [Text; 7], scale: f32, size: (f32, f32)) -> Result<Plan<'a>> {
        let mut plan = Plan::new(texts, scale);
        let at = Body::at(n, scale, size);
        match n {
            STEP => plan.step(step, chosen, at.w)?,
            STRIP => plan.foot(step, at.w)?,
            _ => {
                let sign = "\u{E711}";
                let wide = plan.wide(Pen::Glyph, sign)?;
                plan.word(Pen::Glyph, sign, ((at.w - wide) / 2.0).round(), at.h / 2.0, f32::MAX)?;
                plan.spots.push((Shape { x: 0.0, y: 0.0, ..at }, Act::Tour(Ask::Leave)));
            }
        }
        Ok(plan)
    }

    fn areas(n: usize, step: Step, plan: &Plan, at: Shape) -> Vec<Shape> {
        let whole = Shape { x: 0.0, y: 0.0, ..at };
        if n != STEP {
            return vec![whole];
        }
        let stripe = |y, h| Shape { y, h, ..whole };
        let px = |v| plan.px(v);
        let title = stands(step).map_or(180.0, |(_, y)| y);
        let mut areas = vec![stripe(px(title - 21.0), px(42.0)), stripe(px(title + 16.0), px(34.0))];
        match step {
            Step::Look => {
                for row in [&plan.spots[..3], &plan.spots[3..]] {
                    areas.push(stripe(row[0].0.y - px(25.0), px(25.0)));
                    areas.extend(row.iter().map(|(at, _)| *at));
                }
            }
            Step::Colour => {
                let end = px(FIRST) + px(ROW);
                areas.push(stripe(px(FIRST), px(ROW)));
                if let Some((card, _)) = plan.spots.last().filter(|(at, _)| at.h > px(ROW)) {
                    areas.push(stripe(card.y, card.h));
                    areas.push(stripe(card.y + card.h, px(44.0)));
                } else {
                    areas.push(stripe(end, px(44.0)));
                }
            }
            Step::Know | Step::Ready => areas.extend(plan.fills.iter().filter(|(shape, _)| shape.w > px(400.0)).map(|(shape, _)| *shape)),
            Step::Hello => {}
        }
        areas
    }

    fn leaf(painter: &Painter, n: usize, step: Step, chosen: &Settings, texts: &[Text; 7], scale: f32, size: (f32, f32)) -> Result<Frame> {
        let at = Body::at(n, scale, size);
        let plan = Body::plan(n, step, chosen, texts, scale, size)?;
        let areas = Body::areas(n, step, &plan, at);
        Frame::new(painter, plan, at, &areas)
    }

    /// What can be clicked at that point: the part, and which of its spots.
    fn under(&self, x: f32, y: f32) -> Option<(usize, usize)> {
        (0..PARTS).rev().find_map(|n| {
            let at = Body::at(n, self.scale, self.size);
            let y = if n == STEP { y - self.shift } else { y };
            self.leaves[n].spots.iter().position(|(spot, _)| inside(spot, x - at.x, y - at.y)).map(|i| (n, i))
        })
    }
}

/// Where the keys take the light from `lit`: to the next thing to click in all of `leaves`, or `back` to the one before.
pub(super) fn turn(leaves: &[Frame], lit: Option<(usize, usize)>, back: bool) -> (usize, usize) {
    let all: Vec<_> = leaves.iter().enumerate().flat_map(|(n, leaf)| (0..leaf.spots.len()).map(move |i| (n, i))).collect();
    // (From nowhere, the first; or the last, going back.)
    let from = lit.and_then(|hot| all.iter().position(|p| *p == hot));
    all[match (from, back) {
        (None, false) => 0,
        (None, true) => all.len() - 1,
        (Some(n), _) => (n + if back { all.len() - 1 } else { 1 }) % all.len(),
    }]
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Held {
    /// The window, by a point of it where there is nothing to click.
    Window(f32, f32),
    Thing((usize, usize)),
}

/// The tour, while it is open. Dropped, nothing of it is left.
pub struct Welcome {
    step: Step,
    held: Option<Held>,
    pointer: Option<(f32, f32)>,
    /// What the light is on, and whether the keys put it there.
    hot: Option<(usize, usize)>,
    keyed: bool,
    /// It is minimised, and the character is not there.
    away: bool,
    puppet: Option<Puppet>,
    model: Model,
    arrived: Instant,
    done: bool,
    /// How many clicks there have been on it.
    pats: usize,
    lookout: Lookout,
    /// Where it stands, or goes by.
    places: Vec<Foothold>,
    /// The glass was the last thing chosen, and not the color.
    glass: bool,
    body: Body,
    gone: Vec<Box<dyn Any>>,
    window: Window,
}

impl Welcome {
    /// `open` is the tour from now on, from its first step in the middle of `monitor` if it wasn't there; and it comes to
    /// the front.
    pub fn open(open: &mut Option<Welcome>, engine: &Engine, painter: &Painter, chosen: &Settings, monitor: RECT) -> Result<()> {
        if open.is_none() {
            *open = Some(Welcome::new(engine, painter, chosen, monitor)?);
        }
        open.iter().for_each(|open| front(open.window.hwnd()));
        Ok(())
    }

    /// Not shown yet.
    fn new(engine: &Engine, painter: &Painter, chosen: &Settings, monitor: RECT) -> Result<Welcome> {
        let (window, step) = (Window::new(engine, Some(heard), title(), monitor, PANE)?, Step::Hello);
        let body = Body::new(painter, &window, step, chosen)?;
        let model = Model::new(painter, step, chosen, &body)?;
        let mut tour = Welcome { step, model, done: false, pats: 0, lookout: Lookout::default(), arrived: Instant::now(), held: None, pointer: None, hot: None, keyed: false, away: false, puppet: None, places: Vec::new(), glass: false, body, gone: Vec::new(), window };
        tour.places = tour.places(chosen);
        // It comes up out of the little bar, still half asleep.
        let place = tour.places[0];
        tour.appear(painter, if tour.body.moves { Foothold { side: 1.0, ..place } } else { place })?;
        if let Some(puppet) = &tour.puppet && tour.body.moves {
            puppet.hop(&[place], 0)?;
            Mood::Wake.say(puppet, 0)?;
        }
        Ok(tour)
    }

    /// It fades away. (To be kept until it has gone, as `Sheet::leave`.)
    pub fn leave(&self) {
        self.window.leave();
    }

    pub fn is(&self, h: HWND) -> bool {
        self.window.hwnd() == h
    }

    /// All of it painted anew: another scale, another language, or the painting device was lost.
    pub fn renew(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        unsafe { _ = SetWindowTextW(self.window.hwnd(), &windows::core::HSTRING::from(title())) };
        (self.held, self.hot, self.keyed) = (None, None, false);
        self.gone.clear();
        self.body = Body::new(painter, &self.window, self.step, chosen)?;
        self.model = Model::new(painter, self.step, chosen, &self.body)?;
        self.update_model(chosen)?;
        self.stand(painter, chosen)
    }

    fn places(&self, chosen: &Settings) -> Vec<Foothold> {
        places(self.step, &self.body.leaves[STEP].spots, chosen, self.glass, (self.body.scale, self.body.size.0))
    }

    /// The character, new, where it belongs; or none, while it can't be seen.
    fn stand(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        self.places = self.places(chosen);
        self.puppet = None;
        if self.away { Ok(()) } else { self.appear(painter, self.places[0]) }
    }

    fn appear(&mut self, painter: &Painter, at: Foothold) -> Result<()> {
        let puppet = tour::character(painter, BIG * self.body.scale, at, self.body.moves)?;
        self.body.stage.visual().Children()?.InsertAtTop(puppet.visual())?;
        if self.body.moves {
            puppet.watch(self.pointer.map(|at| self.body.local(at)))?;
        }
        self.puppet = Some(puppet);
        Ok(())
    }

    fn update_model(&mut self, chosen: &Settings) -> Result<()> {
        let spots = &self.body.leaves[STEP].spots;
        let is = |spot: &&(Shape, Act)| matches!(&spot.1, Act::Become(to) if to == chosen);
        let selected = match self.step {
            Step::Look => spots.iter().find(is),
            Step::Colour if self.glass && !chosen.look.flat() => spots.iter().rfind(is),
            Step::Colour => spots.iter().find(|spot| spot.0.h < ROW * self.body.scale && is(spot)),
            _ => None,
        };
        self.model.set(self.step, chosen, &self.body, selected.map(|s| s.0))
    }

    fn go(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        self.update_model(chosen)?;
        let to = self.places(chosen);
        // (Where it goes by several, the light is under all of them.)
        let mid = to.iter().map(|at| at.mid).sum::<f32>() / to.len() as f32;
        let at = Model::glow_at(&self.body, mid, stands(self.step).is_some());
        if self.model.accent != accent::now() || !self.body.moves && self.model.glow.to() != at {
            let new = Model::glow(painter, &self.body, at)?;
            let old = std::mem::replace(&mut self.model.glow, new);
            self.model.accent = accent::now();
            if self.body.moves {
                old.show(0.0, 240)?;
                self.bin(old);
            }
        } else if self.model.glow.to() != at {
            self.model.glow.go(at, Swing::slow(0.074))?;
        }
        let Some(puppet) = &self.puppet else { return Ok(()) };
        if to == self.places {
            return Ok(());
        }
        if !self.body.moves {
            return self.stand(painter, chosen);
        }
        self.arrived = Instant::now();
        self.places = to;
        puppet.hop(&self.places, STAY)?;
        reaction(self.step, self.glass).say(puppet, 300)?;
        if self.step == Step::Know {
            for (i, (_, card)) in self.body.leaves[STEP].pieces.iter().skip(2).enumerate() {
                card.back.bounce(340 + i as u32 * (Puppet::HOP + STAY))?;
            }
        }
        Ok(())
    }

    fn landing(&self) -> Foothold {
        let ms = self.arrived.elapsed().as_millis() as usize;
        self.places[(ms / (Puppet::HOP + STAY) as usize).min(self.places.len() - 1)]
    }

    /// Closed with Done, the character leaves the window for the real bar: it leaps over, lands on it, goes in, and the
    /// apps feel it one after another. It is on the bars' own window, which lets every click through, for less than a second.
    /// Escape, Skip and the cross simply close.
    pub fn finish(&mut self, painter: &Painter, bar: &mut Bar) -> Result<()> {
        if !self.done || !self.body.moves {
            return Ok(());
        }
        let Some(puppet) = self.puppet.take() else { return Ok(()) };
        // The very same one, and where it was: only what it counts from changes.
        let (corner, screen) = (self.window.at(), &bar.screen);
        let (x, y) = ((corner.left - screen.rect.left) as f32, (corner.top - screen.rect.top) as f32 + self.body.shift);
        let over = Surface::new(painter, 1, 1)?;
        over.place(x, y)?;
        puppet.uproot()?;
        over.visual().Children()?.InsertAtTop(puppet.visual())?;
        screen.over(over.visual())?;
        let [on, into] = landing(bar.landing(), screen.scale, screen.edge, screen.size().0).map(|at| Foothold { mid: at.mid - x, foot: at.foot - y, ..at });
        // (Going up, or aside, a high one would leave the screen.)
        puppet.leap(self.landing().mid, if screen.edge == Edge::Bottom { 0.62 } else { 0.1 }, on, into)?;
        // (A long bar's wave stops after twelve.)
        for (i, tile) in bar.tiles.iter().take(12).enumerate() {
            tile.bounce(Puppet::LANDS + 20 + i as u32 * 32)?;
        }
        bar.welcome((puppet, over), Duration::from_millis(u64::from(Puppet::LEAP)));
        Ok(())
    }

    /// The character is there only while it can be seen, and looks at the pointer wherever it is. Asked at every turn of the
    /// loop.
    pub fn watch(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        let away = unsafe { IsIconic(self.window.hwnd()) }.as_bool();
        if std::mem::replace(&mut self.away, away) != away {
            self.stand(painter, chosen)?;
        }
        self.lookout.keep(self.body.moves && !away && self.pointer.is_none());
        if let (Some(at), Some(puppet)) = (self.lookout.sees(&self.window), &self.puppet) {
            puppet.watch(Some(self.body.local(at)))?;
        }
        Ok(())
    }

    /// Drop what has gone. The loop calls it when `TIDY` fires.
    pub fn tidy(&mut self) {
        self.gone.clear();
    }

    fn bin(&mut self, thing: impl Any) {
        self.gone.push(Box::new(thing));
        tidy_soon();
    }

    /// The settings are these now: what shows a choice goes to its place, and what is painted with it comes through itself.
    pub fn tell(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        for n in 0..PARTS {
            let Body { scale, size, texts, leaves, moves, stage, .. } = &mut self.body;
            let plan = Body::plan(n, self.step, chosen, texts, *scale, *size)?;
            let at = Body::at(n, *scale, *size);
            let areas = Body::areas(n, self.step, &plan, at);
            if !leaves[n].pieces.iter().map(|(area, _)| area).eq(&areas) {
                let new = Frame::new(painter, plan, at, &areas)?;
                stage.visual().Children()?.InsertBelow(new.back.visual(), self.model.ring.visual())?;
                let old = std::mem::replace(&mut leaves[n], new);
                if *moves {
                    leaves[n].enter(*scale, 40)?;
                    old.back.leave()?;
                    self.bin(old);
                }
                continue;
            }
            let gone = leaves[n].tell(painter, plan, *moves)?;
            if !gone.is_empty() {
                self.bin(gone);
            }
        }
        self.go(painter, chosen)?;
        self.light()
    }

    /// Another step: it comes from its side, and the one there leaves by the other.
    fn turn(&mut self, painter: &Painter, chosen: &Settings, to: Step) -> Result<()> {
        let way = (36.0 * self.body.scale).round() * if to as usize > self.step as usize { 1.0 } else { -1.0 };
        (self.step, self.glass) = (to, false);
        let Body { scale, size, texts, .. } = &self.body;
        let new = Body::leaf(painter, STEP, to, chosen, texts, *scale, *size)?;
        self.body.stage.visual().Children()?.InsertBelow(new.back.visual(), self.model.ring.visual())?;
        let shift = Body::shift(to, *scale);
        if self.body.shift != shift {
            self.body.shift = shift;
            if self.body.moves {
                self.body.stage.slide(0.0, shift)?;
                if let Some(puppet) = &self.puppet {
                    puppet.watch(self.pointer.map(|at| self.body.local(at)))?;
                }
            } else {
                self.body.stage.place(0.0, shift)?;
            }
        }
        let old = std::mem::replace(&mut self.body.leaves[STEP], new);
        if self.body.moves {
            self.body.leaves[STEP].enter(self.body.scale, 32)?;
            old.back.exit(-way, 0.0)?;
            self.bin(old);
        }
        // The light stays on the strip's button for the keys, and goes under the pointer for the pointer.
        if !self.keyed {
            self.hot = self.pointer.and_then(|(x, y)| self.body.under(x, y));
        } else if self.hot.is_some_and(|hot| hot.0 == STEP) {
            (self.hot, self.keyed) = (None, false);
        }
        self.tell(painter, chosen)
    }

    /// The light goes where it belongs now, and out of the parts where it isn't.
    fn light(&mut self) -> Result<()> {
        // (A step with less to click than the one before.)
        self.hot = self.hot.filter(|(n, i)| *i < self.body.leaves[*n].spots.len());
        let pressed = self.hot.is_some_and(|hot| self.held == Some(Held::Thing(hot)));
        for (n, leaf) in self.body.leaves.iter_mut().enumerate() {
            let on = self.hot.filter(|hot| hot.0 == n).map(|hot| (leaf.spots[hot.1].0, pressed));
            leaf.light(on, self.body.scale, self.body.moves)?;
        }
        Ok(())
    }

    fn point(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        (self.pointer, self.keyed) = (at, false);
        self.hot = at.and_then(|(x, y)| self.body.under(x, y));
        if self.body.moves && let Some(puppet) = &self.puppet {
            puppet.watch(at.map(|at| self.body.local(at)))?;
        }
        self.light()
    }

    fn ask(&mut self, painter: &Painter, chosen: &Settings, ask: Ask) -> Result<Said> {
        match ask {
            Ask::To(step) => self.turn(painter, chosen, step)?,
            Ask::Leave => return Ok(Said::Close),
            Ask::Settings => return Ok(Said::Settings),
        }
        Ok(Said::Nothing)
    }

    /// A click on that, or Enter.
    fn press(&mut self, painter: &Painter, chosen: &Settings, (n, i): (usize, usize)) -> Result<Said> {
        // (Each choice holds all the settings there would be: as they are now, whatever was changed on the bar meanwhile.)
        self.tell(painter, chosen)?;
        match self.body.leaves[n].spots.get(i).map(|spot| spot.1.clone()) {
            Some(Act::Become(to)) => {
                let frame = &self.body.leaves[n];
                let at = frame.spots[i].0;
                self.glass = self.step == Step::Colour && at.h > ROW * self.body.scale;
                if self.body.moves {
                    if let Some((_, part)) = frame.pieces.iter().find(|(area, _)| inside(area, at.x, at.y)) {
                        part.back.bounce(0)?;
                    }
                    if let Some(puppet) = &self.puppet {
                        reaction(self.step, self.glass).say(puppet, 0)?;
                    }
                }
                if to == *chosen {
                    self.go(painter, chosen)?;
                    return Ok(Said::Nothing);
                }
                Ok(Said::Chosen(to, true))
            }
            Some(Act::Tour(ask)) => {
                self.done = n == STRIP && self.step == Step::Ready && ask == Ask::Leave;
                self.ask(painter, chosen, ask)
            }
            _ => Ok(Said::Nothing),
        }
    }

    /// Something happened in the window. What the loop has to do about it.
    pub fn hear(&mut self, e: &Event, painter: &Painter, chosen: &Settings) -> Result<Said> {
        // (In a trial the clicks are posted: Windows holds no pointer for them.)
        let (h, trial) = (self.window.hwnd(), cfg!(test) || TRIAL.load(Relaxed));
        match *e {
            Event::Move(..) if self.held.is_some() && !trial && unsafe { GetCapture() } != h => self.let_go(painter, chosen)?,
            Event::Move(_, x, y) => {
                if let Some(Held::Window(from_x, from_y)) = self.held {
                    let at = self.window.at();
                    self.window.put(at.left + (x - from_x) as i32, at.top + (y - from_y) as i32);
                } else {
                    self.point(Some((x, y)))?;
                }
            }
            Event::Out(_) if !trial => self.point(None)?,
            Event::Press(_, x, y) => {
                self.point(Some((x, y)))?;
                if self.hot.is_none() && self.body.moves && tour::near(self.landing(), x, y - self.body.shift) && let Some(puppet) = &self.puppet {
                    Mood::patted(self.pats).say(puppet, 0)?;
                    self.pats += 1;
                }
                self.held = Some(self.hot.map_or(Held::Window(x, y), Held::Thing));
                if !trial {
                    unsafe { SetCapture(h) };
                }
                self.light()?;
            }
            Event::Click(_, x, y) => {
                let held = self.held;
                if !trial {
                    unsafe { _ = ReleaseCapture() };
                }
                self.let_go(painter, chosen)?;
                self.point(Some((x, y)))?;
                if let (Some(Held::Thing(down)), Some(up)) = (held, self.hot)
                    && down == up
                {
                    return self.press(painter, chosen, up);
                }
            }
            Event::Key(_, code) => {
                let lit = self.hot.filter(|_| self.keyed);
                match key(self.step, code, lit.is_some(), shifted()) {
                    Does::Nothing => {}
                    Does::Ask(ask) => {
                        self.done = self.step == Step::Ready && code == 0x0D;
                        return self.ask(painter, chosen, ask);
                    }
                    Does::Press => return lit.map_or(Ok(Said::Nothing), |hot| self.press(painter, chosen, hot)),
                    Does::Light(back) => {
                        (self.hot, self.keyed) = (Some(turn(&self.body.leaves, lit, back)), true);
                        if let Some((n, i)) = self.hot && let Some(puppet) = &self.puppet && self.body.moves {
                            let part = Body::at(n, self.body.scale, self.body.size);
                            let at = self.body.leaves[n].spots[i].0;
                            let y = part.y + at.y + at.h / 2.0 - if n == STEP { 0.0 } else { self.body.shift };
                            puppet.watch(Some((part.x + at.x + at.w / 2.0, y)))?;
                        }
                        self.light()?;
                    }
                }
            }
            Event::Display(_) if self.held.is_none() && self.window.scale() != self.body.on => self.renew(painter, chosen)?,
            _ => {}
        }
        Ok(Said::Nothing)
    }

    /// The button came up, or the pointer is somebody else's.
    fn let_go(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        // (Carried to a monitor of another scale, it takes its size there only now.)
        if matches!(self.held.take(), Some(Held::Window(..))) && self.window.scale() != self.body.on {
            return self.renew(painter, chosen);
        }
        self.light()
    }

    // ---- The made-up run

    /// Escape, by the key's own way.
    pub fn shut(&self) {
        crate::EVENTS.with_borrow_mut(|q| q.push(Event::Key(self.window.hwnd(), ESC)));
    }

    /// Click `n` of the made-up run, by the pointer's own way: down and up on the thing it is about.
    pub fn play(&self, n: usize, chosen: &Settings) {
        let Some((.., hand)) = PLAY.get(n) else { return };
        let h = self.window.hwnd();
        match hand {
            Hand::Move(x, y) => return crate::EVENTS.with_borrow_mut(|q| q.push(Event::Move(h, x * self.body.scale, y * self.body.scale))),
            Hand::Pat => {
                let at = self.landing();
                let (x, y) = (at.mid, self.body.shift + at.foot - at.side * 0.25);
                return crate::EVENTS.with_borrow_mut(|q| q.extend([Event::Press(h, x, y), Event::Click(h, x, y)]));
            }
            _ => {}
        }
        let does = |act: &Act| match (hand, act) {
            (Hand::On, Act::Tour(ask)) => *ask == self.step.main(),
            (Hand::Pick(is), Act::Become(to)) => is(to, chosen),
            _ => false,
        };
        let part = if matches!(hand, Hand::On) { STRIP } else { STEP };
        let Some((spot, _)) = self.body.leaves[part].spots.iter().find(|(_, act)| does(act)) else { return eprintln!("  that isn't there to click") };
        let mut at = Body::at(part, self.body.scale, self.body.size);
        if part == STEP {
            at.y += self.body.shift;
        }
        let (h, x, y) = (self.window.hwnd(), at.x + spot.x + spot.w / 2.0, at.y + spot.y + spot.h / 2.0);
        crate::EVENTS.with_borrow_mut(|q| q.extend([Event::Press(h, x, y), Event::Click(h, x, y)]));
    }
}

/// What the made-up hand clicks: the lit button, or the choice that makes the settings so (it is told those there are too).
enum Hand {
    Move(f32, f32),
    Pat,
    On,
    Pick(fn(&Settings, &Settings) -> bool),
}

/// How long it waits before each, ms.
const PLAY: &[(u64, &str, Hand)] = &[
    (1100, "look left", Hand::Move(68.0, 130.0)),
    (400, "then up", Hand::Move(320.0, 24.0)),
    (400, "then right", Hand::Move(630.0, 194.0)),
    (400, "a pat", Hand::Pat),
    (1300, "and another", Hand::Pat),
    (1200, "Start", Hand::On),
    (1500, "Base", Hand::Pick(|to, _| to.look == Look::Base)),
    (1600, "Windows 10", Hand::Pick(|to, _| to.look == Look::Windows10)),
    (1600, "Islands", Hand::Pick(|to, _| to.look == Look::Islands)),
    (1500, "Next: the color", Hand::On),
    (1100, "coral", Hand::Pick(|to, _| to.accent == Accent::Fixed(PRESETS[4]))),
    (1100, "liquid", Hand::Pick(|to, _| to.islands_glass == Glass::Liquid)),
    (1300, "blurred", Hand::Pick(|to, _| to.islands_glass == Glass::Blur)),
    (1000, "Next: what to know", Hand::On),
    // (The character goes by the three of them.)
    (6000, "Next: ready", Hand::On),
    (1100, "start with Windows, the other way", Hand::Pick(|to, is| to.start_with_windows != is.start_with_windows)),
    (900, "and back", Hand::Pick(|to, is| to.start_with_windows != is.start_with_windows)),
    (11_600, "left alone it dozed off: the pointer moves, and it wakes", Hand::Move(560.0, 470.0)),
    (1400, "Done: it leaps to the real bar", Hand::On),
];

/// `--fake-welcome`: it goes through the steps by itself, once open.
pub fn pretend() {
    std::thread::spawn(|| {
        let from = Instant::now();
        eprintln!("welcome at 0.0 s: hello");
        for (n, (wait, said, _)) in PLAY.iter().enumerate() {
            let painted = PAINTS.load(Relaxed);
            std::thread::sleep(Duration::from_millis(*wait));
            eprintln!("  painted {} since", PAINTS.load(Relaxed) - painted);
            eprintln!("welcome at {:.1} s: {said}", from.elapsed().as_secs_f32());
            crate::play_welcome(n);
        }
        std::thread::sleep(Duration::from_millis(1800));
        crate::play_welcome(usize::MAX);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_compose::shot_of;

    const LOOKS: [Look; 7] = [Look::Islands, Look::Base, Look::Macos, Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista];

    #[test]
    fn the_keys_go_through_the_steps_and_escape_leaves() {
        use Step::*;
        const LEFT: usize = 0x25;
        const RIGHT: usize = 0x27;
        const ENTER: usize = 0x0D;
        let to = |step| Does::Ask(Ask::To(step));
        for (n, step) in Step::ALL.into_iter().enumerate() {
            assert_eq!(step as usize, n);
            assert_eq!([key(step, ESC, false, false), key(step, CLOSE, true, false)], [Does::Ask(Ask::Leave); 2]);
            assert_eq!((key(step, 0x09, false, true), key(step, 0x28, true, false)), (Does::Light(true), Does::Light(false)));
        }
        assert_eq!([Hello, Look, Ready].map(|step| key(step, LEFT, false, false)), [Does::Nothing, to(Hello), to(Know)]);
        // (Right at the end is nothing: only Enter, or its button, is done with it.)
        assert_eq!([Hello, Know, Ready].map(|step| key(step, RIGHT, true, false)), [to(Look), to(Ready), Does::Nothing]);
        assert_eq!([Hello, Know, Ready].map(|step| key(step, ENTER, false, false)), [to(Look), to(Ready), Does::Ask(Ask::Leave)]);
        // What the keys lit is what Enter and Space press; with nothing lit a space is nothing.
        assert_eq!([key(Look, ENTER, true, false), key(Look, 0x20, true, false), key(Look, 0x20, false, false)], [Does::Press, Does::Press, Does::Nothing]);
    }

    #[test]
    fn each_choice_has_a_reply() {
        assert_eq!(Step::ALL.map(|s| reaction(s, false)), [Mood::Wake, Mood::Nod, Mood::Delight, Mood::Nod, Mood::Delight]);
        assert_eq!(reaction(Step::Colour, true), Mood::Play);
    }

    /// Done, and only that, sends the character over to the real bar: whatever its look and its edge it lands on something of
    /// it that is on the screen, it is seen there, and it is gone after. With `LUMBAK_SHOTS`, on its way.
    #[test]
    fn when_it_is_done_it_leaps_to_the_real_bar() -> Result<()> {
        use super::super::super::seen::Seen;
        use lumbak_compose::shot;
        let all = [(Look::Islands, Edge::Bottom), (Look::Base, Edge::Bottom), (Look::Windows10, Edge::Bottom), (Look::Islands, Edge::Top), (Look::Islands, Edge::Left), (Look::Base, Edge::Right)];
        for (look, position) in all {
            let chosen = Settings { look, position, ..Settings::default() };
            let mut t = Seen::with(chosen.clone(), 1.0)?;
            t.bar.say(&Face::Idle(lumbak_core::pill::Greeting::Morning), &mut Icons::new(), None)?;
            let (on, (w, h)) = (t.bar.landing(), t.bar.screen.size());
            assert!(on.w > 0.0 && on.h > 0.0 && on.x >= 0.0 && on.y >= 0.0 && on.x + on.w <= w && on.y + on.h <= h, "{look:?} {position:?}: {on:?}");
            let [stands, into] = landing(on, 1.0, position, w);
            let [left, _, right, _] = stands.takes();
            assert!(inside(&on, into.mid, into.foot) && left >= 0.0 && right <= w && stands.foot > stands.side * 0.4 && stands.foot <= h, "{look:?} {position:?}: {stands:?}");
            let open = |t: &Seen| -> Result<Welcome> {
                let mut tour = Welcome::new(&t.engine, &t.painter, &chosen, RECT { left: 0, top: 0, right: w as i32, bottom: h as i32 })?;
                tour.stand(&t.painter, &chosen)?;
                tour.done = true;
                Ok(tour)
            };
            let mut tour = open(&t)?;
            tour.done = false;
            // Left in any other way it is not there.
            tour.finish(&t.painter, &mut t.bar)?;
            assert!(tour.puppet.is_some() && t.bar.guest.is_none());
            tour.done = true;
            if !tour.body.moves {
                continue;
            }
            tour.finish(&t.painter, &mut t.bar)?;
            assert!(tour.puppet.is_none() && t.bar.guest.is_some());
            // (What leaves the bar meanwhile doesn't take it along.)
            t.bar.tidy();
            assert!(t.bar.guest.is_some());
            // (Each its own leap: a picture takes longer than a moment of it.)
            for ms in if std::env::var_os("LUMBAK_SHOTS").is_some() { &[60, 170, 300, 420, 500, 590, 700, 800][..] } else { &[] } {
                open(&t)?.finish(&t.painter, &mut t.bar)?;
                shot(&t.bar.screen, *ms)?.keep(&format!("leap-{look:?}-{position:?}-{ms}")).map_err(windows::core::Error::from)?;
            }
            std::thread::sleep(Duration::from_millis(u64::from(Puppet::LEAP)));
            t.bar.tidy();
            assert!(t.bar.guest.is_none());
        }
        Ok(())
    }

    /// The entire flight stays in a clear band, including the squash on landing. A change of direction
    /// starts inside the same band. Only the cross shares its height.
    #[test]
    fn the_character_has_the_whole_path_to_itself() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        for scale in [0.8, 1.0, 1.25, 1.5, 1.75, 2.0] {
            let size = (SIZE.0 * scale, SIZE.1 * scale);
            let texts = pens(&painter, scale, 24.0)?;
            let cross = Body::at(2, scale, size);
            for (language, ..) in crate::lang::measured() {
                crate::lang::choose(language);
                for look in LOOKS {
                    let chosen = Settings { look, ..Settings::default() };
                    for step in Step::ALL {
                        let plan = Body::plan(STEP, step, &chosen, &texts, scale, size)?;
                        let areas = Body::areas(STEP, step, &plan, Body::at(STEP, scale, size));
                        for (pen, word, x, y, room) in &plan.words {
                            let (w, h) = texts[*pen as usize].measure(word)?;
                            assert!(crate::lang::fits(word, w, *room) && *y > 153.0 * scale, "{scale} {look:?} {language:?} {word}");
                            let room = areas.iter().filter(|a| inside(a, *x, *y) && y + h <= a.y + a.h).map(|a| a.x + a.w - x).fold(0.0, f32::max);
                            assert!(room > 0.0 && crate::lang::fits(word, w, room), "{scale} {look:?} {language:?} {word} outside its piece");
                        }
                        assert!(plan.spots.iter().all(|(at, _)| at.y > 153.0 * scale));
                        for to in plan.spots.iter().filter_map(|(_, act)| if let Act::Become(to) = act { Some(to) } else { None }).chain([&chosen]) {
                            let spots = Body::plan(STEP, step, to, &texts, scale, size)?.spots;
                            for glass in [false, true] {
                                for stand in places(step, &spots, to, glass, (scale, size.0)) {
                                    let margin = stand.side * 0.46;
                                    assert!(stand.mid - margin >= 0.0 && stand.mid + margin < cross.x);
                                    assert!(stand.foot <= 146.0 * scale && stand.foot >= stand.side * 0.68);
                                }
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Each step in each look and language: every word has its room and is within its part, and so is all there is to click.
    #[test]
    fn every_step_is_laid_out_and_no_text_is_cut() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = pens(&painter, 1.0, 24.0)?;
        for ((language, ..), look, step) in crate::lang::measured().into_iter().flat_map(|l| LOOKS.into_iter().flat_map(move |look| Step::ALL.map(|step| (l, look, step)))) {
            crate::lang::choose(language);
            let chosen = Settings { look, ..Settings::default() };
            for n in 0..PARTS {
                let (plan, at) = (Body::plan(n, step, &chosen, &texts, 1.0, SIZE)?, Body::at(n, 1.0, SIZE));
                let mut words = Vec::new();
                for (pen, what, x, y, room) in &plan.words {
                    let (wide, high) = texts[*pen as usize].measure(what)?;
                    assert!(crate::lang::fits(what, wide, room.min(at.w - x)) && *x >= 0.0 && *y >= 0.0 && y + high <= at.h, "{step:?} {look:?}: {what}");
                    words.push(Shape { x: *x, y: *y, w: wide, h: high, r: 0.0 });
                }
                let apart = |a: &Shape, b: &Shape| a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                assert!(words.iter().enumerate().all(|(i, a)| words[..i].iter().all(|b| apart(a, b))), "{step:?} {look:?}: words over others");
                // Where the character stands no word is, whatever is chosen.
                for (to, glass) in plan.spots.iter().filter_map(|(_, act)| if let Act::Become(to) = act { Some(to) } else { None }).chain([&chosen]).flat_map(|to| [(to, false), (to, true)]) {
                    for stand in if n == STEP { places(step, &Body::plan(n, step, to, &texts, 1.0, SIZE)?.spots, to, glass, (1.0, at.w)) } else { vec![] } {
                        let [left, top, right, bottom] = stand.takes();
                        let takes = Shape { x: left, y: top, w: right - left, h: bottom - top, r: 0.0 };
                        assert!(left >= 0.0 && top >= 0.0 && right <= at.w && bottom <= at.h, "{step:?} {look:?}: {stand:?}");
                        assert!(words.iter().all(|word| apart(word, &takes)), "{step:?} {look:?} {language:?}: the character is over words, {stand:?}");
                    }
                }
                for shape in plan.fills.iter().map(|f| f.0).chain(plan.spots.iter().map(|s| s.0)) {
                    assert!(shape.x >= 0.0 && shape.y >= 0.0 && shape.x + shape.w <= at.w && shape.y + shape.h <= at.h, "{step:?} {look:?}: {shape:?}");
                }
            }
        }
        Ok(())
    }

    /// What there is to choose is the settings': the looks, the accents but the one picked by hand, the glass only where
    /// the look has it, and starting with Windows. Each a click that changes that and no more.
    #[test]
    fn a_step_offers_what_it_is_about() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = pens(&painter, 1.0, 24.0)?;
        let clicks = |step, look| -> Result<Vec<Settings>> {
            let plan = Body::plan(STEP, step, &Settings { look, ..Settings::default() }, &texts, 1.0, SIZE)?;
            Ok(plan.spots.into_iter().map(|(_, act)| if let Act::Become(to) = act { to } else { panic!("{step:?}") }).collect())
        };
        let first = Settings::default();
        assert_eq!(clicks(Step::Look, first.look)?, LOOKS.map(|look| Settings { look, ..first.clone() }));
        for look in LOOKS {
            let all = clicks(Step::Colour, look)?;
            let (accents, glass) = all.split_at(2 + PRESETS.len());
            assert!(accents.iter().enumerate().all(|(n, to)| accents[..n].iter().all(|other| other.accent != to.accent)));
            assert_eq!(glass.iter().map(|to| to.islands_glass).collect::<Vec<_>>(), if look.flat() { vec![] } else { vec![Glass::Blur, Glass::Liquid] });
        }
        assert_eq!(clicks(Step::Ready, first.look)?, [Settings { start_with_windows: !first.start_with_windows, ..first }]);
        assert!(clicks(Step::Hello, Look::Base)?.is_empty() && clicks(Step::Know, Look::Base)?.is_empty());
        Ok(())
    }

    /// The window itself, never shown: from its first step to its last by the keys, choosing on the way; the character goes
    /// along, to what is chosen. With `LUMBAK_SHOTS`, a picture of each step.
    #[test]
    fn it_goes_from_hello_to_done() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        painter.recolour(accent::follow(Accent::Own, true))?;
        let monitor = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        let mut chosen = Settings::default();
        let mut tour = Welcome::new(&engine, &painter, &chosen, monitor)?;
        let h = tour.window.hwnd();
        let keep = |tour: &Welcome, name: &str, ms| -> Result<()> {
            if std::env::var_os("LUMBAK_SHOTS").is_some() {
                shot_of(&tour.window, ms)?.keep(name).map_err(windows::core::Error::from)?;
            }
            Ok(())
        };
        for ms in [60, 160, 460] {
            keep(&tour, &format!("welcome-wake-{ms}"), ms)?;
        }
        let s = tour.body.scale;
        for (x, y, name) in [(56.0, 220.0, "left"), (680.0, 390.0, "right")] {
            tour.hear(&Event::Move(h, x * s, y * s), &painter, &chosen)?;
            keep(&tour, &format!("welcome-watch-{name}"), 330)?;
        }
        let at = tour.landing();
        let (x, y) = (at.mid, at.foot + tour.body.shift - at.side * 0.25);
        assert!(tour.body.under(x, y).is_none());
        for event in [Event::Press(h, x, y), Event::Click(h, x, y)] {
            assert!(matches!(tour.hear(&event, &painter, &chosen)?, Said::Nothing));
        }
        keep(&tour, "welcome-pat", 380)?;
        tour.point(None)?;
        for (n, step) in Step::ALL.into_iter().enumerate() {
            assert_eq!((tour.step, tour.puppet.is_some(), tour.places.len()), (step, true, if step == Step::Know { 3 } else { 1 }));
            let (first, spot) = (tour.places[0], |tour: &Welcome, n: usize| tour.body.leaves[STEP].spots[n].0);
            // Tab goes to the first thing to choose, and Enter chooses it.
            if step == Step::Colour {
                // (The third: not lumbak's own, nor Windows'.)
                for _ in 0..3 {
                    assert!(matches!(tour.hear(&Event::Key(h, 0x09), &painter, &chosen)?, Said::Nothing));
                }
                let Said::Chosen(to, true) = tour.hear(&Event::Key(h, 0x0D), &painter, &chosen)? else { panic!("nothing chosen") };
                assert_eq!(to.accent, Accent::Fixed(PRESETS[0]));
                chosen = to;
                painter.recolour(accent::follow(chosen.accent, true))?;
                tour.tell(&painter, &chosen)?;
                // A change elsewhere must leave it over the last choice.
                assert!(tour.places[0].mid > first.mid);
                keep(&tour, "welcome-2-colour-hopped", 900)?;
                tour.hear(&Event::Key(h, 0x25), &painter, &chosen)?;
                tour.hear(&Event::Key(h, 0x27), &painter, &chosen)?;
                let last = tour.body.leaves[STEP].spots.len() - 1;
                let Said::Chosen(to, true) = tour.press(&painter, &chosen, (STEP, last))? else { panic!("nothing chosen") };
                chosen = to;
                tour.tell(&painter, &chosen)?;
                let under = tour.places[0];
                assert!(under.foot < spot(&tour, last).y && under.mid > first.mid);
                chosen.clock_seconds ^= true;
                tour.tell(&painter, &chosen)?;
                assert_eq!(tour.places, [under]);
            }
            if step == Step::Look {
                keep(&tour, "welcome-1-in-the-air", 180)?;
                keep(&tour, "welcome-1-cards", 510)?;
            }
            if step == Step::Know {
                keep(&tour, "welcome-3-on-its-way", 3250)?;
                keep(&tour, "welcome-3-at-the-last", 3700)?;
            }
            if step == Step::Ready {
                keep(&tour, "welcome-4-smile", 760)?;
            }
            keep(&tour, &format!("welcome-{n}-{step:?}"), 900)?;
            let said = tour.hear(&Event::Key(h, if step == Step::Ready { 0x0D } else { 0x27 }), &painter, &chosen)?;
            assert_eq!(matches!(said, Said::Close), step == Step::Ready);
        }
        assert_eq!(chosen.accent, Accent::Fixed(PRESETS[0]));
        // What was changed elsewhere, with nobody telling the tour, stays through a choice made here.
        chosen.clock_seconds ^= true;
        tour.hear(&Event::Key(h, 0x09), &painter, &chosen)?;
        let Said::Chosen(to, true) = tour.hear(&Event::Key(h, 0x20), &painter, &chosen)? else { panic!("nothing chosen") };
        assert_eq!(to, Settings { start_with_windows: !chosen.start_with_windows, ..chosen.clone() });
        // Back it is the step there was, and the character with it.
        assert!(matches!(tour.hear(&Event::Key(h, 0x25), &painter, &chosen)?, Said::Nothing));
        assert_eq!((tour.step, tour.puppet.is_some(), tour.places.len()), (Step::Know, true, 3));
        for look in [Look::Base, Look::Macos, Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista] {
            chosen.look = look;
            tour.tell(&painter, &chosen)?;
            keep(&tour, &format!("welcome-know-{look:?}"), 500)?;
        }
        tour.hear(&Event::Key(h, 0x25), &painter, &chosen)?;
        keep(&tour, "welcome-colour-flat", 500)?;
        // Escape says to close, and says nothing of the settings.
        assert!(matches!(tour.hear(&Event::Key(h, ESC), &painter, &chosen)?, Said::Close));
        Ok(())
    }
}
