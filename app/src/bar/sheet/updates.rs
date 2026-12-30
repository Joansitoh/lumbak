//! The updater's card, the first of the System page: how it is (`crate::update::told`), its button, and what changes in the version that
//! waits. Nothing in it changes in a cut, and nothing else in the page is touched as it does: it is always as high. The words and the sign
//! are painted when they are others; its colour, the button's box and how much of a file has come are the compositor's.
//!
//! The button's right end stays where it is whatever it says: it grows to its left, from under the pointer.
use super::*;
use crate::program::update::{Stage, Told};
use lumbak_compose::{Level, Ring};

const HIGH: f32 = 84.0;
const PAD: f32 = 18.0;
/// The circle of its sign, and the line around it that fills.
const CIRCLE: f32 = 44.0;
const LINE: f32 = 3.0;
/// A button, what it leaves at each side of its words, and what is between two.
const KEY: f32 = 32.0;
const AIR: f32 = 16.0;
const BETWEEN: f32 = 8.0;
/// Its title: over the rows' names, under the page's.
const TITLE: f32 = 15.0;
/// The accent over the whole card while a version waits, and in the line around it.
const TINT: u8 = 64;
const EDGE_OF: u8 = 150;

/// It laid out: where it is in the page, and the rest from its corner.
pub(super) struct Laid {
    pub at: Shape,
    told: Told,
    key: Shape,
    notes: Shape,
}

fn notes_said() -> &'static str {
    crate::say("What's new", "Novedades")
}

/// Whether a version waits, or is being put in place: the card is of the accent.
fn is_lit(stage: Stage) -> bool {
    matches!(stage, Stage::Ready | Stage::Placing)
}

fn spins(stage: Stage) -> bool {
    matches!(stage, Stage::Looking | Stage::Placing)
}

fn sign(stage: Stage) -> &'static str {
    match stage {
        Stage::Rest | Stage::Looking | Stage::Placing => "\u{E895}",
        Stage::Loading(_) => "\u{E896}",
        Stage::Newest => "\u{E73E}",
        Stage::Ready => "\u{E74A}",
        Stage::Wrong => "\u{E7BA}",
    }
}

impl Plan<'_> {
    /// The card, from `y` down. Where it ends.
    pub(super) fn update_card(&mut self, x: f32, y: f32, w: f32) -> Result<f32> {
        let told = crate::program::update::told();
        let (at, high) = (Shape { x, y, w, h: self.px(HIGH), r: self.px(16.0) }, self.px(KEY));
        let button = |plan: &Self, what: &str, right: f32| -> Result<Shape> {
            let wide = plan.wide(Pen::Face, what)?.ceil() + 2.0 * plan.px(AIR);
            Ok(Shape { x: right - wide, y: ((at.h - high) / 2.0).round(), w: wide, h: high, r: high / 2.0 })
        };
        let key = button(self, &told.button, w - self.px(PAD))?;
        let notes = button(self, notes_said(), key.x - self.px(BETWEEN))?;
        let in_page = |of: Shape| Shape { x: of.x + x, y: of.y + y, ..of };
        if told.awake {
            self.spots.push((in_page(key), Act::Update));
        }
        if told.stage == Stage::Ready {
            self.spots.push((in_page(notes), Act::Notes));
        }
        self.name(crate::say("Updates", "Actualizaciones"), "", y, y + at.h);
        self.update = Some(Laid { at, told, key, notes });
        Ok(y + at.h)
    }
}

/// The card, as it shows.
pub(super) struct Card {
    laid: Laid,
    scale: f32,
    /// Under all of it, and what holds it.
    ground: Plate,
    tint: Plate,
    /// Behind the sign, and the same of the accent.
    around: Plate,
    full: Plate,
    sign: Surface,
    /// How much of a file has come, around the sign.
    level: Level,
    ring: Ring,
    ringed: f32,
    title: Text,
    words: Surface,
    key: Plate,
    key_lit: Plate,
    label: Surface,
    notes: Plate,
    notes_label: Surface,
    /// What is written on the accent is written with this.
    ink: Color,
}

fn ink() -> Color {
    accent::ink(accent::now(), accent::WORDS)
}

/// The first pixel of the words, and how far they can go.
fn room(laid: &Laid, scale: f32) -> (f32, f32) {
    let px = |v: f32| (v * scale).round();
    let from = px(PAD + CIRCLE + 14.0);
    let end = if laid.told.stage == Stage::Ready { laid.notes.x } else { laid.key.x };
    (from, end - px(14.0) - from)
}

impl Card {
    pub(super) fn new(painter: &Painter, laid: Laid, texts: &[Text; 7], scale: f32, under: &Surface) -> Result<Card> {
        let px = |v: f32| (v * scale).round();
        let (at, stage) = (laid.at, laid.told.stage);
        let ground = Plate::new(painter, at, RAISED)?;
        under.visual().Children()?.InsertAtBottom(ground.visual())?;
        let inside = ground.visual().Children()?;
        let circle = Shape { x: px(PAD), y: ((at.h - px(CIRCLE)) / 2.0).round(), w: px(CIRCLE), h: px(CIRCLE), r: px(CIRCLE) / 2.0 };
        let seen = |on: bool| if on { 1.0 } else { 0.0 };
        let plate = |at: Shape, tint: Tint, opacity: f32| -> Result<Plate> {
            let plate = Plate::new(painter, at, tint)?.hidden()?;
            plate.show(opacity, 1)?;
            inside.InsertAtTop(plate.visual())?;
            Ok(plate)
        };
        let lit = is_lit(stage);
        let tint = plate(Shape { x: 0.0, y: 0.0, ..at }, accent::faint(TINT), seen(lit))?;
        tint.edge_of(painter, scale.round().max(1.0), accent::faint(EDGE_OF))?;
        let around = plate(circle, Color { A: 26, ..WHITE }.into(), 1.0)?;
        let full = plate(circle, accent::LIVE, seen(lit))?;
        let level = Level::new(painter)?;
        let ring = Ring::new(painter, &level, circle.w, px(LINE), accent::LIVE, Color { A: 26, ..WHITE }.into())?;
        ring.place(circle.x, circle.y)?;
        ring.visual().SetOpacity(0.0)?;
        inside.InsertAtTop(ring.visual())?;
        let title = Text::new(painter, px(TITLE), 600, WHITE)?;
        let key = plate(laid.key, RAISED.into(), 1.0)?;
        let key_lit = plate(laid.key, accent::LIVE, seen(stage == Stage::Ready))?;
        let notes = plate(laid.notes, Color { A: 30, ..WHITE }.into(), seen(stage == Stage::Ready))?;
        let nothing = || Surface::new(painter, 1, 1);
        let mut card = Card { scale, ground, tint, around, full, sign: nothing()?, level, ring, ringed: 0.0, title, words: nothing()?, key, key_lit, label: nothing()?, notes, notes_label: nothing()?, ink: ink(), laid };
        (card.sign, card.words, card.label, card.notes_label) = (card.signed(painter)?, card.worded(painter, texts)?, card.labelled(painter, texts)?, card.noted(painter, texts)?);
        for (there, opacity) in [(&card.sign, 1.0), (&card.words, 1.0), (&card.label, 1.0), (&card.notes_label, seen(stage == Stage::Ready))] {
            there.visual().SetOpacity(opacity)?;
            inside.InsertAtTop(there.visual())?;
        }
        if spins(stage) {
            card.sign.spin(true)?;
        }
        card.fills(true)?;
        Ok(card)
    }

    /// Its sign, in the middle of its circle.
    fn signed(&self, painter: &Painter) -> Result<Surface> {
        let (stage, at) = (self.laid.told.stage, self.around.to());
        // (Smaller than the circle, and as wide as high: it turns around its middle.)
        let side = (30.0 * self.scale).round();
        let pen = Text::glyphs(painter, (19.0 * self.scale).round(), if is_lit(stage) { self.ink } else { WHITE })?;
        let (w, h) = pen.measure(sign(stage))?;
        let there = Surface::new(painter, side as u32, side as u32)?;
        there.paint(|dc| pen.draw(dc, sign(stage), ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX))?;
        there.place(at.x + ((at.w - side) / 2.0).round(), at.y + ((at.h - side) / 2.0).round())?;
        Ok(there)
    }

    /// Its title and its line.
    fn worded(&self, painter: &Painter, texts: &[Text; 7]) -> Result<Surface> {
        let ((from, room), told, high) = (room(&self.laid, self.scale), &self.laid.told, self.laid.at.h);
        let there = Surface::new(painter, room.max(1.0) as u32, high as u32)?;
        let dim = &texts[Pen::Dim as usize];
        let ((_, th), (_, lh), gap) = (self.title.measure(&told.title)?, dim.measure(&told.line)?, (4.0 * self.scale).round());
        let top = ((high - th - gap - lh) / 2.0).round();
        there.paint(|dc| {
            self.title.draw(dc, &told.title, 0.0, top, room)?;
            dim.draw(dc, &told.line, 0.0, (top + th + gap).round(), room)
        })?;
        there.place(from, 0.0)?;
        Ok(there)
    }

    fn labelled(&self, painter: &Painter, texts: &[Text; 7]) -> Result<Surface> {
        let told = &self.laid.told;
        let pen = &texts[if told.awake { Pen::Face } else { Pen::Faint } as usize];
        let pen = if told.stage == Stage::Ready { pen.tinted(self.ink) } else { pen.clone() };
        written(painter, &pen, &told.button, self.laid.key)
    }

    fn noted(&self, painter: &Painter, texts: &[Text; 7]) -> Result<Surface> {
        written(painter, &texts[Pen::Face as usize], notes_said(), self.laid.notes)
    }

    /// The line around the sign is as full as the file has come; with no telling how much that is, or nothing coming, it isn't there.
    fn fills(&mut self, at_once: bool) -> Result<()> {
        let part = if let Stage::Loading(part) = self.laid.told.stage { part } else { None };
        if let Some(part) = part {
            let part = f32::from(part) / 100.0;
            // (It begins empty, wherever the last one ended.)
            if at_once || self.ringed == 0.0 { self.level.put(part)? } else { self.level.go(part)? }
        }
        let seen = if part.is_some() { 1.0 } else { 0.0 };
        if std::mem::replace(&mut self.ringed, seen) != seen {
            self.ring.fade(seen)?;
        }
        Ok(())
    }

    /// It is so from now on, and gets there. What leaves.
    pub(super) fn tell(&mut self, painter: &Painter, laid: Laid, texts: &[Text; 7]) -> Result<Vec<Box<dyn Any>>> {
        let (inked, mut gone) = (std::mem::replace(&mut self.ink, ink()) != self.ink, Vec::<Box<dyn Any>>::new());
        let was = std::mem::replace(&mut self.laid, laid);
        let (now, then) = (self.laid.told.stage, was.told.stage);
        if self.laid.told == was.told && self.laid.at == was.at && !inked {
            return Ok(gone);
        }
        let inside = self.ground.visual().Children()?;
        let mut takes = |old: &mut Surface, new: Surface| -> Result<()> {
            inside.InsertAtTop(new.visual())?;
            let old = std::mem::replace(old, new);
            old.leave()?;
            gone.push(Box::new(old));
            Ok(())
        };
        // (While a file comes only the line around the sign moves.)
        if sign(now) != sign(then) || is_lit(now) != is_lit(then) || inked && is_lit(now) {
            let new = self.signed(painter)?;
            takes(&mut self.sign, new)?;
            self.sign.pop()?;
            if spins(now) {
                self.sign.spin(true)?;
            }
        } else if spins(now) != spins(then) {
            self.sign.spin(spins(now))?;
        }
        if (&self.laid.told.title, &self.laid.told.line) != (&was.told.title, &was.told.line) || room(&self.laid, self.scale) != room(&was, self.scale) {
            let new = self.worded(painter, texts)?;
            takes(&mut self.words, new)?;
            self.words.enter_after(90, 0.0, (6.0 * self.scale).round())?;
        }
        let (ready, was_ready) = (now == Stage::Ready, then == Stage::Ready);
        if (&self.laid.told.button, self.laid.told.awake) != (&was.told.button, was.told.awake) || ready != was_ready || inked {
            let new = self.labelled(painter, texts)?;
            takes(&mut self.label, new)?;
            self.label.enter_after(60, 0.0, 0.0)?;
        }
        if self.laid.notes != was.notes && ready {
            let new = self.noted(painter, texts)?;
            takes(&mut self.notes_label, new)?;
            self.notes_label.visual().SetOpacity(0.0)?;
        }
        for plate in [&self.key, &self.key_lit] {
            plate.go(self.laid.key)?;
        }
        if ready && !was_ready {
            self.notes.put(self.laid.notes)?;
        }
        if ready != was_ready {
            let seen = if ready { 1.0 } else { 0.0 };
            self.key_lit.show(seen, 260)?;
            self.notes.show(seen, 260)?;
            if ready { self.notes_label.enter_after(200, (10.0 * self.scale).round(), 0.0)? } else { self.notes_label.leave()? }
        }
        if is_lit(now) != is_lit(then) {
            let seen = if is_lit(now) { 1.0 } else { 0.0 };
            // (One that has just come is not to be missed: the whole card lights up, twice.)
            if ready { self.tint.pulse(2, 1.0)? } else { self.tint.show(seen, 260)? }
            self.full.show(seen, 260)?;
        }
        self.fills(false)?;
        Ok(gone)
    }
}

/// Those words in the middle of `at`.
fn written(painter: &Painter, pen: &Text, what: &str, at: Shape) -> Result<Surface> {
    let (w, h) = pen.measure(what)?;
    let there = Surface::new(painter, w.ceil() as u32 + 1, h.ceil() as u32)?;
    there.paint(|dc| pen.draw(dc, what, 0.0, 0.0, f32::MAX))?;
    there.place(at.x + ((at.w - w) / 2.0).round(), at.y + ((at.h - h) / 2.0).round())?;
    Ok(there)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::update::{Said, says};
    use lumbak_compose::Engine;

    const STAGES: [Said; 9] = [Said::Newest, Said::Looking, Said::Loading(None), Said::Loading(Some(60)), Said::Ready, Said::Placing, Said::Wrong, Said::Nightly, Said::Newest];

    /// Whatever the updater says has the room it takes, in each language.
    #[test]
    fn no_news_is_cut() -> Result<()> {
        let painter = Painter::new(&Engine::new()?)?;
        let (texts, title) = (pens(&painter, 1.0, 19.0)?, Text::new(&painter, TITLE, 600, WHITE)?);
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            for told in crate::program::update::all_told() {
                let key = texts[Pen::Face as usize].measure(&told.button)?.0.ceil() + 2.0 * AIR;
                let notes = if told.stage == Stage::Ready { texts[Pen::Face as usize].measure(notes_said())?.0.ceil() + 2.0 * AIR + BETWEEN } else { 0.0 };
                let room = SIZE.0 - SIDE - 2.0 * EDGE - PAD - key - notes - 14.0 - (PAD + CIRCLE + 14.0);
                for (pen, what) in [(&title, &told.title), (&texts[Pen::Dim as usize], &told.line)] {
                    let wide = pen.measure(what)?.0;
                    assert!(crate::lang::fits(what, wide, room), "{wide} px in {room}: {what}");
                }
            }
        }
        Ok(())
    }

    /// From one thing to the next only the card changes: the page isn't painted again. And the button's right end and its height stay where they
    /// are, so whoever pressed it still has it under the pointer.
    #[test]
    fn the_button_stays_under_the_pointer_and_the_page_as_it_was() -> Result<()> {
        let painter = Painter::new(&Engine::new()?)?;
        let texts = pens(&painter, 1.0, 19.0)?;
        let plan = || {
            let mut plan = Plan::new(&texts, 1.0);
            plan.page(Tab::System, &Settings::default(), 660.0).map(|end| (plan, end))
        };
        says(Said::Newest);
        let (first, end) = plan()?;
        let mut leaf = Leaf::new(&painter, first, 660.0, end)?;
        let was = leaf.update.as_ref().unwrap().laid.key;
        for said in STAGES {
            says(said);
            let (now, high) = plan()?;
            assert_eq!(high, end, "{said:?}");
            let gone = leaf.tell(&painter, now, end, false)?;
            assert!(gone.iter().all(|gone| !gone.is::<Leaf>()) && leaf.changed.iter().all(Option::is_none), "{said:?}");
            let key = leaf.update.as_ref().unwrap().key.to();
            assert_eq!((key.x + key.w, key.y, key.h), (was.x + was.w, was.y, was.h), "{said:?}");
            let clicks = |act: Act| leaf.spots.iter().any(|(_, of)| *of == act);
            assert_eq!([clicks(Act::Update), clicks(Act::Notes)], match said {
                Said::Ready | Said::Nightly => [true, true],
                Said::Newest | Said::Wrong => [true, false],
                _ => [false, false],
            }, "{said:?}");
            // Told the same again nothing leaves, nor comes.
            assert!(leaf.tell(&painter, plan()?.0, end, false)?.is_empty(), "{said:?}");
        }
        Ok(())
    }

    /// The page as each thing is said, to look at (`LUMBAK_SHOTS`): come to it from the one before, and opened on it.
    #[test]
    fn the_card_can_be_seen() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let page = entries().iter().position(|e| e.tab == Tab::System).unwrap();
        let yellow = Settings { accent: lumbak_core::accent::Accent::Fixed([255, 230, 0]), ..Settings::default() };
        let looks = crate::lang::measured().into_iter().map(|l| (l.0, "own", Settings::default())).chain([(Language::En, "light", yellow)]);
        for (language, look, chosen) in looks {
            crate::lang::choose(language);
            accent::tell(&painter, &chosen, true)?;
            for (n, said) in STAGES.into_iter().enumerate() {
                says(said);
                let doing = Doing::new();
                let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
                let body = Body::new(&painter, &window, (page, None, &doing), &chosen)?;
                lumbak_compose::shot_of(&window, 900)?.keep(&format!("updates-{language:?}-{look}-{n}")).map_err(windows::core::Error::from)?;
                drop(body);
            }
        }
        Ok(())
    }
}
