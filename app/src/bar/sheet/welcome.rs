//! The welcome tour: a small window in the middle of the main screen the first time lumbak runs, of the settings' material
//! and made of their pieces. Five steps, each a thing to choose or to know; what is chosen is done at once, as from the
//! settings, so leaving in the middle undoes nothing. Once closed, however it was, it is written down as seen
//! (`State::welcomed`), and the settings' System page has it again.
//!
//! The character goes along: it welcomes, hops onto whatever is chosen, goes from one thing to know to the next, and is glad
//! at the end. It is a [`Puppet`] of the compositor's, and moves by itself.
use super::*;
use lumbak_compose::{PAINTS, Puppet, Foothold};
use lumbak_core::accent::{Accent, PRESETS};
use lumbak_core::gesture::{self, Gesture};
use lumbak_core::settings::{Glass, Look};
use std::time::{Duration, Instant};

const SIZE: (f32, f32) = (720.0, 548.0);
/// From the window's edges to what is in it, and where that starts under a step's name.
const EDGE: f32 = 40.0;
const FIRST: f32 = 104.0;
/// The buttons' strip along the bottom.
const FOOT: f32 = 76.0;
/// The picture of a thing to know.
const PICTURE: f32 = 150.0;
/// How far a step travels as it comes and goes.
const WAY: f32 = 28.0;

const WAKE: &str = include_str!("../../../../assets/brand/transparent/wake.svg");
const HOPS: &str = include_str!("../../../../assets/brand/transparent/notify.svg");
const SMILE: &str = include_str!("../../../../assets/brand/transparent/success.svg");
const IDLE: &str = include_str!("../../../../assets/brand/transparent/idle.svg");
const CLICK: &str = include_str!("../../../../assets/brand/transparent/click.svg");

/// How big the character is beside what there is to choose, and how long it stays at each thing to know, ms.
const SMALL: f32 = 84.0;
const STAY: u32 = 2600;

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
    /// To see it (the settings' button).
    Open,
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
            (say("Put it in your order", "Ponla en tu orden"), say("Drag the apps. For the rest, right click and Arrange the bar.", "Arrastra las apps. Para el resto, clic derecho y Organizar la barra."))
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
            self.word(Pen::Title, name, x, self.px(42.0), inner)?;
            self.word(Pen::Dim, line, x, self.px(74.0), inner)?;
        }
        match step {
            Step::Hello => {}
            Step::Look => _ = self.looks(x, top, inner, chosen)?,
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
                    self.note(say("What the bar is made of. Liquid uses the graphics card.", "De qué está hecha la barra. Líquido usa la gráfica."), x, end, inner)?;
                }
            }
            Step::Know => {
                let (pad, pic, gap) = (self.px(8.0), (self.px(PICTURE), self.px(CARD.0)), self.px(9.0));
                let high = pic.1 + 2.0 * pad;
                for (n, (name, about)) in lessons(chosen.look.flat()).into_iter().enumerate() {
                    let at = Shape { x, y: top + n as f32 * (high + gap), w: inner, h: high, r: self.px(14.0) };
                    self.fill(at, RAISED);
                    self.lesson(n, chosen.look, Shape { x: at.x + pad, y: at.y + pad, w: pic.0, h: pic.1, r: 0.0 });
                    let (from, mid) = (at.x + pad + pic.0 + self.px(18.0), at.y + high / 2.0);
                    let room = at.x + at.w - pad - from;
                    self.word(Pen::Face, name, from, mid - self.px(10.0), room)?;
                    self.word(Pen::Dim, about, from, mid + self.px(11.0), room)?;
                }
            }
            Step::Ready => {
                let wide = self.px(460.0).min(inner);
                self.rows(((w - wide) / 2.0).round(), self.px(330.0), wide, &[(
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
        block(0.0, 0.0, at.w, at.h, px(5.0), Color { A: 255, R: 44, G: 54, B: 84 });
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
        let (flat, islands) = (look.flat(), look == Look::Islands);
        let (lit, light, line) = (accent::now(), Color { A: 215, ..WHITE }, Color { A: 110, ..WHITE });
        // (`picture` has its pills in the middle and its other bars from side to side.)
        let (pills, over, r) = (((at.w - px(134.0)) / 2.0).round(), at.h - px(if islands { 20.0 } else { 18.0 }), px(if flat { 1.0 } else { 6.0 }));
        match n {
            0 => {
                let (w, h) = (px(58.0), px(42.0));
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
        Step::Hello => Some((236.0, 300.0)),
        Step::Ready => Some((190.0, 236.0)),
        _ => None,
    }
}

/// The user has Windows move things. (With that off the character is there, and still.)
pub(super) fn moves() -> bool {
    let mut on = windows::core::BOOL(1);
    _ = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&raw mut on).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    on.as_bool()
}

/// Where the character stands in that step, one place after another: on the look or the color in use, under the glass
/// (`glass`: that was chosen last), or by the name of each thing to know. `spots`: what there is to click in the step.
fn places(step: Step, spots: &[(Shape, Act)], chosen: &Settings, glass: bool, (scale, w): (f32, f32)) -> Vec<Foothold> {
    let px = |v: f32| (v * scale).round();
    if let Some((side, name)) = stands(step) {
        return vec![Foothold { mid: w / 2.0, foot: (name - 0.224 * side) * scale, side: side * scale }];
    }
    let small = |mid, foot| Foothold { mid, foot, side: SMALL * scale };
    if step == Step::Know {
        return (0..3).map(|n| small(w - px(EDGE + 54.0), px(FIRST) + n as f32 * (px(CARD.0) + 2.0 * px(8.0) + px(9.0)) + px(50.0))).collect();
    }
    // (The glass has its choices after the accents, and each has one that is as things are.)
    let glass = glass && step == Step::Colour && !chosen.look.flat();
    let is = |spot: &&(Shape, Act)| matches!(&spot.1, Act::Become(to) if to == chosen);
    let on = if glass { spots.iter().rfind(is) } else { spots.iter().find(is) }.or(spots.first()).map_or(Shape { x: 0.0, y: 0.0, w, h: 0.0, r: 0.0 }, |spot| spot.0);
    vec![if glass {
        Foothold { mid: on.x + on.w / 2.0, foot: on.y + on.h + px(122.0), side: 130.0 * scale }
    } else if step == Step::Colour {
        small(on.x + on.w / 2.0, px(FIRST))
    } else {
        small(on.x + on.w - px(46.0), on.y)
    }]
}

fn gestures(all: &[&'static str]) -> Vec<Gesture<'static>> {
    all.iter().filter_map(|svg| gesture::read(svg)).collect()
}

/// What it does as it comes to that step, once it has landed, and then goes on doing.
fn arrives(step: Step) -> Vec<Gesture<'static>> {
    let mut all = vec![Gesture::rest(Puppet::HOP)];
    match step {
        Step::Hello => all.extend(gestures(&[HOPS])),
        Step::Look | Step::Colour => all.extend(gestures(&[CLICK])),
        Step::Know => {
            for _ in 0..2 {
                let click = gestures(&[CLICK]);
                let rest = STAY.saturating_sub(click.iter().map(|g| g.ms).sum());
                all.extend(click);
                all.push(Gesture::rest(rest + Puppet::HOP));
            }
            all.extend(gestures(&[CLICK]));
        }
        Step::Ready => all.extend(gestures(&[SMILE])),
    }
    all.extend(gestures(&[IDLE]));
    all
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
    leaves: [Leaf; PARTS],
}

impl Body {
    fn new(painter: &Painter, window: &Window, step: Step, chosen: &Settings) -> Result<Body> {
        let (size, on) = (window.fit(SIZE.0, SIZE.1), window.scale());
        let scale = on * (size.0 / (SIZE.0 * on)).min(size.1 / (SIZE.1 * on)).min(1.0);
        let texts = pens(painter, scale, 24.0)?;
        let leaf = |n| Body::leaf(painter, window, n, step, chosen, &texts, scale, size);
        let leaves = [leaf(0)?, leaf(1)?, leaf(2)?];
        Ok(Body { on, scale, size, texts, leaves })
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

    #[expect(clippy::too_many_arguments)]
    fn leaf(painter: &Painter, window: &Window, n: usize, step: Step, chosen: &Settings, texts: &[Text; 7], scale: f32, size: (f32, f32)) -> Result<Leaf> {
        let at = Body::at(n, scale, size);
        let leaf = Leaf::new(painter, Body::plan(n, step, chosen, texts, scale, size)?, at.w, at.h)?;
        leaf.back.place(at.x, at.y)?;
        window.hold(leaf.back.visual())?;
        Ok(leaf)
    }

    /// What can be clicked at that point: the part, and which of its spots.
    fn under(&self, x: f32, y: f32) -> Option<(usize, usize)> {
        (0..PARTS).rev().find_map(|n| {
            let at = Body::at(n, self.scale, self.size);
            self.leaves[n].spots.iter().position(|(spot, _)| inside(spot, x - at.x, y - at.y)).map(|i| (n, i))
        })
    }
}

/// Where the keys take the light from `lit`: to the next thing to click in all of `leaves`, or `back` to the one before.
pub(super) fn turn(leaves: &[Leaf], lit: Option<(usize, usize)>, back: bool) -> (usize, usize) {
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
        let mut tour = Welcome { step, held: None, pointer: None, hot: None, keyed: false, away: false, puppet: None, places: Vec::new(), glass: false, body, gone: Vec::new(), window };
        tour.stand(painter, chosen, &[WAKE, HOPS, IDLE])?;
        Ok(tour)
    }

    /// It goes, as Windows has windows go. (To be kept until it has gone, as `Sheet::leave`.)
    pub fn leave(&self) {
        unsafe { _ = ShowWindow(self.window.hwnd(), SW_HIDE) };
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
        self.stand(painter, chosen, &[IDLE])
    }

    fn places(&self, chosen: &Settings) -> Vec<Foothold> {
        places(self.step, &self.body.leaves[STEP].spots, chosen, self.glass, (self.body.scale, self.body.size.0))
    }

    /// The character, new, where it belongs; or none, while it can't be seen.
    fn stand(&mut self, painter: &Painter, chosen: &Settings, does: &[&'static str]) -> Result<()> {
        self.places = self.places(chosen);
        self.puppet = None;
        if !self.away {
            let side = (stands(Step::Hello).map_or(SMALL, |hello| hello.0) * self.body.scale).round();
            let does = if moves() { gestures(does) } else { Vec::new() };
            let puppet = Puppet::new(painter, side, Color { A: 255, ..PANE }, self.places[0], &does)?;
            self.window.hold(puppet.visual())?;
            self.puppet = Some(puppet);
        }
        Ok(())
    }

    /// It goes where it belongs now, if that is elsewhere, and does what it does there.
    fn go(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        let to = self.places(chosen);
        if to == self.places || self.puppet.is_none() {
            return Ok(());
        }
        if !moves() {
            return self.stand(painter, chosen, &[]);
        }
        self.places = to;
        self.does(painter, &arrives(self.step))?;
        self.puppet.as_ref().map_or(Ok(()), |puppet| puppet.hop(&self.places, STAY))
    }

    fn does(&mut self, painter: &Painter, all: &[Gesture]) -> Result<()> {
        if let Some(puppet) = &mut self.puppet
            && moves()
        {
            let old = puppet.play(painter, all)?;
            self.bin(old);
        }
        Ok(())
    }

    /// The character is there only while it can be seen. Asked at every turn of the loop.
    pub fn watch(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        let away = unsafe { IsIconic(self.window.hwnd()) }.as_bool();
        if std::mem::replace(&mut self.away, away) != away {
            self.stand(painter, chosen, &[IDLE])?;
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
            let Body { scale, size, texts, leaves, .. } = &mut self.body;
            let plan = Body::plan(n, self.step, chosen, texts, *scale, *size)?;
            let gone = leaves[n].tell(painter, plan, Body::at(n, *scale, *size).h, false)?;
            if !gone.is_empty() {
                self.bin(gone);
            }
        }
        self.go(painter, chosen)?;
        self.light()
    }

    /// Another step: it comes from its side, and the one there leaves by the other.
    fn turn(&mut self, painter: &Painter, chosen: &Settings, to: Step) -> Result<()> {
        let way = (WAY * self.body.scale).round() * if to as usize > self.step as usize { 1.0 } else { -1.0 };
        (self.step, self.glass) = (to, false);
        let Body { scale, size, texts, .. } = &self.body;
        let new = Body::leaf(painter, &self.window, STEP, to, chosen, texts, *scale, *size)?;
        new.back.enter(way, 0.0)?;
        let old = std::mem::replace(&mut self.body.leaves[STEP], new);
        old.back.exit(-way, 0.0)?;
        self.bin(old);
        if let Some(puppet) = &self.puppet {
            puppet.rise()?;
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
            leaf.light.go(on, self.body.scale, false)?;
        }
        Ok(())
    }

    fn point(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        (self.pointer, self.keyed) = (at, false);
        self.hot = at.and_then(|(x, y)| self.body.under(x, y));
        self.light()
    }

    fn ask(&mut self, painter: &Painter, chosen: &Settings, ask: Ask) -> Result<Said> {
        match ask {
            Ask::To(step) => self.turn(painter, chosen, step)?,
            Ask::Leave => return Ok(Said::Close),
            Ask::Settings => return Ok(Said::Settings),
            Ask::Open => {}
        }
        Ok(Said::Nothing)
    }

    /// A click on that, or Enter.
    fn press(&mut self, painter: &Painter, chosen: &Settings, (n, i): (usize, usize)) -> Result<Said> {
        // (Each choice holds all the settings there would be: as they are now, whatever was changed on the bar meanwhile.)
        self.tell(painter, chosen)?;
        match self.body.leaves[n].spots.get(i).map(|spot| spot.1.clone()) {
            Some(Act::Become(to)) if to != *chosen => {
                self.glass = to.islands_glass != chosen.islands_glass;
                if self.step == Step::Ready {
                    self.does(painter, &gestures(&[SMILE, IDLE]))?;
                }
                Ok(Said::Chosen(to, true))
            }
            Some(Act::Tour(ask)) => self.ask(painter, chosen, ask),
            _ => Ok(Said::Nothing),
        }
    }

    /// Something happened in the window. What the loop has to do about it.
    pub fn hear(&mut self, e: &Event, painter: &Painter, chosen: &Settings) -> Result<Said> {
        // (In a trial the clicks are posted: Windows holds no pointer for them.)
        let (h, trial) = (self.window.hwnd(), TRIAL.load(Relaxed));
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
                self.held = Some(self.hot.map_or(Held::Window(x, y), Held::Thing));
                if !trial {
                    unsafe { SetCapture(h) };
                }
                self.light()?;
            }
            Event::Click(_, x, y) => {
                let held = self.held;
                unsafe { _ = ReleaseCapture() };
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
                    Does::Ask(ask) => return self.ask(painter, chosen, ask),
                    Does::Press => return lit.map_or(Ok(Said::Nothing), |hot| self.press(painter, chosen, hot)),
                    Does::Light(back) => {
                        (self.hot, self.keyed) = (Some(turn(&self.body.leaves, lit, back)), true);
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
        let does = |act: &Act| match (hand, act) {
            (Hand::On, Act::Tour(ask)) => *ask == self.step.main(),
            (Hand::Pick(is), Act::Become(to)) => is(to, chosen),
            _ => false,
        };
        let part = if matches!(hand, Hand::On) { STRIP } else { STEP };
        let Some((spot, _)) = self.body.leaves[part].spots.iter().find(|(_, act)| does(act)) else { return eprintln!("  that isn't there to click") };
        let at = Body::at(part, self.body.scale, self.body.size);
        let (h, x, y) = (self.window.hwnd(), at.x + spot.x + spot.w / 2.0, at.y + spot.y + spot.h / 2.0);
        crate::EVENTS.with_borrow_mut(|q| q.extend([Event::Press(h, x, y), Event::Click(h, x, y)]));
    }
}

/// What the made-up hand clicks: the lit button, or the choice that makes the settings so (it is told those there are too).
enum Hand {
    On,
    Pick(fn(&Settings, &Settings) -> bool),
}

/// How long it waits before each, ms.
const PLAY: [(u64, &str, Hand); 14] = [
    (3400, "Start", Hand::On),
    (1500, "Base", Hand::Pick(|to, _| to.look == Look::Base)),
    (1600, "Windows 10", Hand::Pick(|to, _| to.look == Look::Windows10)),
    (1600, "Islands", Hand::Pick(|to, _| to.look == Look::Islands)),
    (1500, "Next: the color", Hand::On),
    (1100, "coral", Hand::Pick(|to, _| to.accent == Accent::Fixed(PRESETS[4]))),
    (1100, "liquid", Hand::Pick(|to, _| to.islands_glass == Glass::Liquid)),
    (1300, "blurred", Hand::Pick(|to, _| to.islands_glass == Glass::Blur)),
    (1000, "Next: what to know", Hand::On),
    // (The character goes by the three of them.)
    (7000, "Next: ready", Hand::On),
    (1100, "start with Windows, the other way", Hand::Pick(|to, is| to.start_with_windows != is.start_with_windows)),
    (900, "and back", Hand::Pick(|to, is| to.start_with_windows != is.start_with_windows)),
    (1500, "Done", Hand::On),
    (500, "it is gone", Hand::On),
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
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_compose::shot_of;

    const LOOKS: [Look; 5] = [Look::Islands, Look::Base, Look::Windows10, Look::Windows81, Look::Windows7];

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

    /// Each step in each look and language: every word has its room and is within its part, and so is all there is to click.
    #[test]
    fn every_step_is_laid_out_and_no_text_is_cut() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = pens(&painter, 1.0, 24.0)?;
        for ((language, ..), look, step) in Language::ALL.into_iter().flat_map(|l| LOOKS.into_iter().flat_map(move |look| Step::ALL.map(|step| (l, look, step)))) {
            crate::lang::choose(language);
            let chosen = Settings { look, ..Settings::default() };
            for n in 0..PARTS {
                let (plan, at) = (Body::plan(n, step, &chosen, &texts, 1.0, SIZE)?, Body::at(n, 1.0, SIZE));
                let mut words = Vec::new();
                for (pen, what, x, y, room) in &plan.words {
                    let (wide, high) = texts[*pen as usize].measure(what)?;
                    assert!(wide <= *room && *x >= 0.0 && x + wide <= at.w && *y >= 0.0 && y + high <= at.h, "{step:?} {look:?}: {what}");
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

    /// What there is to choose is the settings': the five looks, the accents but the one picked by hand, the glass only where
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
        keep(&tour, "welcome-0-hello-hop", 1380)?;
        keep(&tour, "welcome-0-hello", 1800)?;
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
                // It went from the first color to that one, and then under the glass; and stays there for what isn't of the step.
                assert_eq!(tour.places[0].mid - first.mid, spot(&tour, 2).x - spot(&tour, 0).x);
                keep(&tour, "welcome-2-colour-hopped", 900)?;
                tour.hear(&Event::Key(h, 0x25), &painter, &chosen)?;
                tour.hear(&Event::Key(h, 0x27), &painter, &chosen)?;
                let last = tour.body.leaves[STEP].spots.len() - 1;
                let Said::Chosen(to, true) = tour.press(&painter, &chosen, (STEP, last))? else { panic!("nothing chosen") };
                chosen = to;
                tour.tell(&painter, &chosen)?;
                let under = tour.places[0];
                assert!(under.foot > spot(&tour, last).y + spot(&tour, last).h && under.side > first.side);
                chosen.clock_seconds ^= true;
                tour.tell(&painter, &chosen)?;
                assert_eq!(tour.places, [under]);
            }
            if step == Step::Look {
                keep(&tour, "welcome-1-in-the-air", 180)?;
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
        for look in [Look::Base, Look::Windows10, Look::Windows81, Look::Windows7] {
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
