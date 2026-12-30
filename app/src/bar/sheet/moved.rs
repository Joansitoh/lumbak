//! What somebody who comes from the old lumbak sees first: their old bar, as it was, becomes the new one. A window that is
//! a small screen, a few seconds of film, and it rests.
//!
//! The old bar is a likeness made here from a few of its settings ([`Old`]): nothing of the user's screen is ever looked
//! at. The same icons leave their edge, bunch up under the character and fan out when it jumps. The old glass itself
//! winds up under the apps. Between beats only the compositor runs.
//!
//! Once it rests it asks whether to bring the old settings or start fresh; closed without an answer, it is for another day.
//! From the settings it is seen again, and asks nothing.
use super::tour::{self, Frame, Lookout, Mood};
use super::welcome::{Held, turn};
use super::*;
use lumbak_compose::{Berth, Foothold, Mote, PAINTS, Puppet, Swing, ball};
use lumbak_core::edge::Edge;
use std::time::Instant;

mod row;
mod stage;
mod trial;
use row::{APPS, Point, Row, around, heap, middle, row, strip};
use stage::Stage;
pub use trial::{Hand, hand, made_up, pretend};

/// The window: a screen's shape.
const SIZE: (f32, f32) = (960.0, 560.0);
/// The least there is at the sides of a bar.
const AIR: f32 = 48.0;
/// The middle of the gathered icons, and where the new bar rests.
const HEART: f32 = 262.0;
const REST: f32 = 178.0;
/// How high the gathered old glass is, and how high when it is stepped on.
const HEAP: f32 = 148.0;
const PRESSED: f32 = 116.0;
/// Where the part of the window with the words begins, and the middle of what is in it.
const UNDER: f32 = 228.0;
const WORDS: f32 = 369.0;
/// As many lines as the list has, at most: with more, the last says how many.
const LINES: usize = 6;
/// More apps than these are not shown.
const MOST: usize = 10;
/// How wide the new bar's pills are but the apps': the main one, the status and the clock.
const WIDE: [f32; 3] = [130.0, 92.0, 78.0];
/// How much bigger than on a screen the new bar is, if there is room: its icons are then as big as the old one's.
const BIG: f32 = 28.0 / ICON;
/// How wide the character is.
const FIGURE: f32 = 132.0;

/// What the old bar looked like: as much of its settings as its likeness takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Old {
    pub edge: Edge,
    /// It floated, a pill in the middle; or was against its edge, from side to side and square.
    pub floating: bool,
    /// Logical px.
    pub icon: f32,
    pub corners: f32,
    pub accent: icon_look::Rgb,
    pub pins: usize,
}

/// As it came.
impl Default for Old {
    fn default() -> Self {
        Old { edge: Edge::Bottom, floating: true, icon: 28.0, corners: 22.0, accent: [79, 157, 255], pins: 7 }
    }
}

impl Old {
    /// What can be drawn, whatever a file said.
    fn sane(self) -> Old {
        let within = |v: f32, least: f32, most: f32| if v.is_finite() { v.clamp(least, most) } else { least };
        Old { icon: within(self.icon, 16.0, 64.0), corners: within(self.corners, 0.0, 64.0), pins: self.pins.clamp(1, MOST), ..self }
    }
}

/// What a button asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask {
    /// The old settings, brought here.
    Bring,
    /// None of them.
    Fresh,
    /// Nothing: it is closed.
    Leave,
}

impl Plan<'_> {
    /// What is said under the bar, `w` px across and `side` px from its sides: with `lines` (what would come along) the
    /// question, and without them that this is it.
    fn asks(&mut self, lines: Option<&[String]>, side: f32, w: f32) -> Result<()> {
        let say = crate::say::<&'static str>;
        let (mid, listed) = (self.px(WORDS - UNDER), lines.filter(|lines| !lines.is_empty()));
        let (line, buttons): (_, &[_]) = if lines.is_some() {
            (
                say("Bring your old settings along? If not, they are deleted.", "¿Traemos tus ajustes de antes? Si no, se borran."),
                &[(say("Bring my settings", "Traer mis ajustes"), Ask::Bring), (say("Start fresh", "Empezar de cero"), Ask::Fresh)],
            )
        } else {
            (say("Your old bar opened up, and became this one.", "Tu barra de antes se abrió, y es esta."), &[(say("Done", "Listo"), Ask::Leave)])
        };
        // (Beside the list it is all from the bar's own side; alone, in the middle.)
        let list = (w * 0.54).round();
        let room = if listed.is_some() { list - side - self.px(24.0) } else { w - 2.0 * side };
        let from = |wide: f32| if listed.is_some() { side } else { ((w - wide) / 2.0).round() };
        for (pen, what, y) in [(Pen::Title, say("This is the new lumbak", "Este es el nuevo lumbak"), -45.0), (Pen::Dim, line, -11.0)] {
            let wide = self.wide(pen, what)?;
            self.word(pen, what, from(wide), mid + self.px(y), room)?;
        }
        let (gap, high, y) = (self.px(10.0), self.px(36.0), mid + self.px(41.0));
        let wides = buttons.iter().map(|(what, _)| Ok((self.wide(Pen::Face, what)? + self.px(44.0)).max(self.px(104.0)))).collect::<Result<Vec<_>>>()?;
        let mut x = from(wides.iter().sum::<f32>() + gap * (wides.len() - 1) as f32);
        for (n, ((what, ask), wide)) in buttons.iter().zip(wides).enumerate() {
            let at = Shape { x, y: y - high / 2.0, w: wide, h: high, r: high / 2.0 };
            if n == 0 { self.moving.push(Moving { at, opacity: 1.0, knob: false }) } else { self.fill(at, RAISED) }
            let word = self.wide(Pen::Face, what)?;
            self.word(Pen::Face, what, x + ((wide - word) / 2.0).round(), y, f32::MAX)?;
            self.spots.push((at, Act::Scene(*ask)));
            x += wide + gap;
        }
        let Some(lines) = listed else { return Ok(()) };
        let shown = if lines.len() > LINES { LINES - 1 } else { lines.len() };
        let (each, pad) = (self.px(36.0), self.px(8.0));
        let rows = shown + (shown < lines.len()) as usize;
        let card = Shape { x: list, y: mid - (each * rows as f32 / 2.0).round() - pad, w: w - side - list, h: each * rows as f32 + 2.0 * pad, r: self.px(16.0) };
        self.fill(card, RAISED);
        let (sign, text) = (card.x + self.px(18.0), card.x + self.px(46.0));
        let room = card.x + card.w - self.px(16.0) - text;
        let row = |n: usize| card.y + pad + each * (n as f32 + 0.5);
        for (n, line) in lines[..shown].iter().enumerate() {
            self.word(Pen::Glyph, "\u{E73E}", sign, row(n), f32::MAX)?;
            self.word(Pen::Face, line, text, row(n), room)?;
        }
        if rows > shown {
            let more = say("and {many} more", "y {many} más").replace("{many}", &(lines.len() - shown).to_string());
            self.word(Pen::Dim, &more, text, row(shown), room)?;
        }
        Ok(())
    }
}

/// What there is to click: the offer, and the cross. By their number in `Stage::leaves`.
const PARTS: usize = 2;
const OFFER: usize = 0;

/// Where that part is in the window.
fn part_at(n: usize, scale: f32, (w, h): (f32, f32)) -> Shape {
    let px = |v: f32| (v * scale).round();
    match n {
        OFFER => Shape { x: 0.0, y: px(UNDER), w, h: h - px(UNDER), r: 0.0 },
        _ => Shape { x: w - px(CORNER + TOP.0), y: px(CORNER), w: px(TOP.0), h: px(TOP.1), r: px(10.0) },
    }
}

fn plan<'a>(n: usize, lines: Option<&[String]>, side: f32, texts: &'a [Text; 7], scale: f32, size: (f32, f32)) -> Result<Plan<'a>> {
    let (mut plan, at) = (Plan::new(texts, scale), part_at(n, scale, size));
    if n == OFFER {
        plan.asks(lines, side, at.w)?;
    } else {
        let sign = "\u{E711}";
        let wide = plan.wide(Pen::Glyph, sign)?;
        plan.word(Pen::Glyph, sign, ((at.w - wide) / 2.0).round(), at.h / 2.0, f32::MAX)?;
        plan.spots.push((Shape { x: 0.0, y: 0.0, ..at }, Act::Scene(Ask::Leave)));
    }
    Ok(plan)
}

/// A moment of the film.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Beat {
    /// The old bar leaves its edge and gathers its icons in the middle.
    Gather,
    /// Lumbak wakes on the old glass.
    Wake,
    /// It crouches and squeezes the glass under it.
    Press,
    /// Its leap sends the icons out to the new bar.
    Give,
    /// All four pills rise together.
    Rest,
    Offer,
}

impl Beat {
    fn says(self) -> &'static str {
        match self {
            Beat::Gather => "the icons gather",
            Beat::Wake => "lumbak wakes",
            Beat::Press => "the glass gives under it",
            Beat::Give => "the icons fan out",
            Beat::Rest => "the bar rises",
            Beat::Offer => "the offer comes in",
        }
    }
}

/// One wake-up per change of direction, and none for the film once the offer is there.
const FILM: [(Beat, u32); 6] = [
    (Beat::Gather, 680), (Beat::Wake, 560), (Beat::Press, 660),
    (Beat::Give, 240), (Beat::Rest, 660), (Beat::Offer, 320),
];

fn title() -> &'static str {
    crate::say("The new lumbak", "El nuevo lumbak")
}

/// The window, while it is there. Dropped, nothing of it is left.
pub struct Scene {
    old: Old,
    /// What would come along, if that is asked.
    lines: Option<Vec<String>>,
    held: Option<Held>,
    /// What the light is on, and whether the keys put it there.
    hot: Option<(usize, usize)>,
    keyed: bool,
    /// The monitor's scale it is painted for.
    on: f32,
    stage: Stage,
    /// The beats still to come, and the timer of the first of them (0: it rests).
    film: &'static [(Beat, u32)],
    timer: usize,
    began: Instant,
    moves: bool,
    pointer: Option<Point>,
    lookout: Lookout,
    /// How many clicks there have been on the character.
    pats: usize,
    window: Window,
}

impl Scene {
    /// It begins, in the middle of `monitor`; or, if it is there, it comes to the front. With `lines`, a few words each,
    /// it asks at its end whether to bring what they say; without them it is only to be seen.
    pub fn open(open: &mut Option<Scene>, engine: &Engine, painter: &Painter, old: Old, lines: Option<Vec<String>>, monitor: RECT) -> Result<()> {
        if open.is_none() {
            *open = Some(Scene::new(engine, painter, old, lines, monitor, welcome::moves())?);
        }
        open.iter().for_each(|open| front(open.window.hwnd()));
        Ok(())
    }

    /// Not shown yet.
    fn new(engine: &Engine, painter: &Painter, old: Old, lines: Option<Vec<String>>, monitor: RECT, moves: bool) -> Result<Scene> {
        let (window, old) = (Window::new(engine, Some(heard), title(), monitor, PANE)?, old.sane());
        let stage = Stage::new(painter, &window, &old, lines.as_deref(), !moves)?;
        let mut scene = Scene { old, lines, held: None, hot: None, keyed: false, on: window.scale(), stage, film: if moves { &FILM } else { &[] }, timer: 0, began: Instant::now(), moves, pointer: None, lookout: Lookout::default(), pats: 0, window };
        scene.tell(if moves { "the old bar at its edge, whole" } else { "the offer" });
        scene.wait();
        Ok(scene)
    }

    pub fn leave(&mut self) {
        self.still();
        self.lookout.keep(false);
        self.window.leave();
    }

    pub fn is(&self, h: HWND) -> bool {
        self.window.hwnd() == h
    }

    /// In a trial, what is on screen from now on (and how much has been painted: from its start to its rest, nothing).
    fn tell(&self, what: &str) {
        if TRIAL.load(Relaxed) {
            eprintln!("moved at {} ms: {what} ({} paints so far)", self.began.elapsed().as_millis(), PAINTS.load(Relaxed));
        }
    }

    fn wait(&mut self) {
        self.timer = self.film.first().map_or(0, |(_, ms)| unsafe { SetTimer(None, 0, *ms, None) });
    }

    fn still(&mut self) {
        if self.timer != 0 {
            unsafe { _ = KillTimer(None, self.timer) };
            self.timer = 0;
        }
    }

    pub fn ticks(&self, timer: usize) -> bool {
        self.timer == timer && timer != 0
    }

    /// The character looks at the pointer wherever it is. Asked at every turn of the loop.
    pub fn watch(&mut self) -> Result<()> {
        let there = self.moves && self.stage.puppet.is_some() && self.pointer.is_none();
        self.lookout.keep(there && !unsafe { IsIconic(self.window.hwnd()) }.as_bool());
        if let (Some(at), Some(puppet)) = (self.lookout.sees(&self.window), &self.stage.puppet) {
            puppet.watch(Some(at))?;
        }
        Ok(())
    }

    /// The next beat.
    pub fn tick(&mut self, painter: &Painter) -> Result<()> {
        self.still();
        let Some(((beat, _), rest)) = self.film.split_first() else { return Ok(()) };
        self.film = rest;
        self.tell(beat.says());
        self.stage.beat(painter, *beat)?;
        if *beat == Beat::Wake && let Some(puppet) = &self.stage.puppet {
            puppet.watch(self.pointer)?;
        }
        self.wait();
        Ok(())
    }

    /// All of it painted anew, as it is at its end: another scale, another language, or the painting device was lost.
    pub fn renew(&mut self, painter: &Painter) -> Result<()> {
        unsafe { _ = SetWindowTextW(self.window.hwnd(), &windows::core::HSTRING::from(title())) };
        self.still();
        (self.film, self.held, self.hot, self.keyed) = (&[], None, None, false);
        self.on = self.window.scale();
        self.stage = Stage::new(painter, &self.window, &self.old, self.lines.as_deref(), true)?;
        if self.moves {
            let at = self.stage.stands();
            let puppet = tour::character(painter, at.side, at, true)?;
            puppet.watch(self.pointer)?;
            self.stage.puppet = Some(puppet);
            self.stage.show_puppet()?;
        }
        Ok(())
    }

    fn skip(&mut self, painter: &Painter) -> Result<()> {
        self.still();
        self.film = &[];
        self.stage.finish(painter)?;
        self.point(self.pointer)
    }

    fn light(&mut self) -> Result<()> {
        let pressed = self.hot.is_some_and(|hot| self.held == Some(Held::Thing(hot)));
        for (n, leaf) in self.stage.leaves.iter_mut().enumerate() {
            let on = self.hot.filter(|hot| hot.0 == n).map(|hot| (leaf.spots[hot.1].0, pressed));
            leaf.light(on, self.stage.scale, self.moves)?;
        }
        Ok(())
    }

    fn point(&mut self, at: Option<Point>) -> Result<()> {
        self.pointer = at;
        if self.moves && let Some(puppet) = &self.stage.puppet {
            puppet.watch(at)?;
        }
        (self.hot, self.keyed) = (at.and_then(|at| self.stage.under(at)), false);
        self.light()
    }

    /// A click on that, or Enter.
    fn press(&self, (n, i): (usize, usize)) -> Said {
        match self.stage.leaves[n].spots.get(i) {
            Some((_, Act::Scene(Ask::Leave))) => Said::Close,
            Some((_, Act::Scene(ask))) => Said::Scene(*ask),
            _ => Said::Nothing,
        }
    }

    /// A key or click that brings up the offer must never also answer it.
    pub fn hear(&mut self, e: &Event, painter: &Painter) -> Result<Said> {
        // (In a trial the clicks are posted: Windows holds no pointer for them.)
        let (h, trial) = (self.window.hwnd(), cfg!(test) || TRIAL.load(Relaxed));
        match *e {
            Event::Move(..) if self.held.is_some() && !trial && unsafe { GetCapture() } != h => self.let_go(painter)?,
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
                if self.moves && self.hot.is_none() && self.on_character(x, y) && let Some(puppet) = &self.stage.puppet {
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
                self.let_go(painter)?;
                self.point(Some((x, y)))?;
                if !self.stage.offered && let Some(Held::Window(a, b)) = held && (a - x).abs() + (b - y).abs() < 3.0 && !self.on_character(x, y) {
                    self.skip(painter)?;
                    return Ok(Said::Nothing);
                }
                if let (Some(Held::Thing(down)), Some(up)) = (held, self.hot)
                    && down == up
                {
                    return Ok(self.press(up));
                }
            }
            Event::Key(_, ESC | CLOSE) => return Ok(Said::Close),
            Event::Key(_, 0x0D | 0x20 | 0x09 | 0x25..=0x28) if !self.stage.offered => self.skip(painter)?,
            Event::Key(_, code) if self.stage.offered => {
                let lit = self.hot.filter(|_| self.keyed);
                match code {
                    // (With nothing lit, Enter is the lit button.)
                    0x0D => return Ok(self.press(lit.unwrap_or((OFFER, 0)))),
                    0x20 => return Ok(lit.map_or(Said::Nothing, |hot| self.press(hot))),
                    0x09 | 0x25..=0x28 => {
                        let back = matches!(code, 0x25 | 0x26) || code == 0x09 && shifted();
                        (self.hot, self.keyed) = (Some(turn(&self.stage.leaves, lit, back)), true);
                        if self.moves && let Some((n, i)) = self.hot && let Some(puppet) = &self.stage.puppet {
                            let at = part_at(n, self.stage.scale, self.stage.size);
                            let (x, y) = middle(self.stage.leaves[n].spots[i].0);
                            puppet.watch(Some((x + at.x, y + at.y)))?;
                            Mood::Nod.say(puppet, 0)?;
                        }
                        self.light()?;
                    }
                    _ => {}
                }
            }
            Event::Display(_) if self.held.is_none() && self.window.scale() != self.on => self.renew(painter)?,
            _ => {}
        }
        Ok(Said::Nothing)
    }

    fn on_character(&self, x: f32, y: f32) -> bool {
        let at = match self.film.first().map(|b| b.0) {
            Some(Beat::Press | Beat::Give) => Foothold { mid: self.stage.size.0 / 2.0, foot: self.stage.px(HEART - HEAP / 2.0), ..self.stage.stands() },
            Some(Beat::Rest) => Foothold { foot: self.stage.new.pills[0].y, ..self.stage.stands() },
            _ => self.stage.stands(),
        };
        self.stage.puppet.is_some() && tour::near(at, x, y)
    }

    /// The button came up, or the pointer is somebody else's.
    fn let_go(&mut self, painter: &Painter) -> Result<()> {
        // (Carried to a monitor of another scale, it takes its size there only now.)
        if matches!(self.held.take(), Some(Held::Window(..))) && self.window.scale() != self.on {
            return self.renew(painter);
        }
        self.light()
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        self.still();
    }
}

// ---- The made-up run

#[cfg(test)]
mod tests;
