//! Lumbi on the bar and in its panel: the mascot of the welcome tour, moved by the compositor, which plays how it is. In the
//! panel it has over it what it does and what it answers, a line at a time, and under them the box to type in and the keys.
//! What is nearest the bar has nothing in it, so that the click that opened the panel closes it from the same place.
use super::*;
use crate::lumbi::{Button as Key, Lumbi, PANEL};
use lumbak_compose::{Foothold, Puppet};
use lumbak_core::{gesture, lumbi::Phase};
pub(in crate::bar) mod rows;
use windows::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW};

const OF: Widget = Widget::Lumbi;
const IDLE: &str = include_str!("../../../../assets/brand/transparent/idle.svg");
const SLEEP: &str = include_str!("../../../../assets/brand/transparent/sleep.svg");
const EYES: Color = Color { A: 255, R: 31, G: 35, B: 43 };
/// What an open microphone is marked with.
const OPEN: Color = Color { A: 255, R: 224, G: 60, B: 60 };
const MICROPHONE: &str = "\u{E720}";
/// The box to type in and the keys; what is between two rows; and the most lines an answer has.
const TALL: f32 = 40.0;
const APART: f32 = 10.0;
const LINES: usize = 10;

pub struct Face {
    pin: Pin,
    actor: Puppet,
    /// There while the microphone is open.
    mic: Surface,
    hears: bool,
    phase: Phase,
    revision: usize,
    /// Where each key of the panel is, from its first line's corner.
    keys: Vec<(Shape, Key)>,
    /// What the key under the pointer is for.
    hint: Option<rows::Hint>,
}

/// The box to type in: what is written, and what is painted once.
pub(in crate::bar) struct Entry {
    line: Surface,
    caret: Plate,
    arrow: Surface,
    /// Its key to speak, and what lights it.
    speak: Option<(Surface, Surface)>,
}

/// The mascot in the head of the panel, and what it plays.
pub(in crate::bar) struct Actor(Puppet, Phase, Surface, bool);

/// The microphone is open: a mark over the corner of whatever is as wide as `side`.
fn mark(bar: &Bar, painter: &Painter, (x, y): (f32, f32)) -> Result<Surface> {
    let side = bar.px(16.0);
    let mark = Surface::new(painter, side as u32, side as u32)?;
    let glyph = Text::glyphs(painter, bar.px(9.0), WHITE)?;
    mark.place((x - side).round(), y.round())?;
    mark.paint(|dc| {
        fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: side / 2.0 }, OPEN)?;
        middle(dc, &glyph, MICROPHONE, (0.0, 0.0), side)
    })?;
    mark.visual().SetOpacity(0.0)?;
    Ok(mark)
}

fn middle(dc: &Context, glyph: &Text, sign: &str, (x, y): (f32, f32), side: f32) -> Result<()> {
    let (w, h) = glyph.measure(sign)?;
    glyph.draw(dc, sign, x + ((side - w) / 2.0).round(), y + ((side - h) / 2.0).round(), side)
}

/// Whether Windows lets things move by themselves.
fn moves() -> bool {
    let mut on = windows::core::BOOL(1);
    _ = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&raw mut on).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    on.as_bool()
}

/// What it does as the task goes. None: it is left to itself.
fn motion(phase: Phase) -> Option<gesture::Gesture<'static>> {
    if !moves() { return None }
    gesture::read(match phase {
        Phase::Done => include_str!("../../../../assets/brand/transparent/success.svg"),
        Phase::Stopped | Phase::Failed => include_str!("../../../../assets/brand/transparent/error.svg"),
        Phase::Thinking => include_str!("../../../../assets/brand/transparent/loading.svg"),
        Phase::Acting => include_str!("../../../../assets/brand/transparent/click.svg"),
        Phase::Listening => include_str!("../../../../assets/brand/transparent/wake.svg"),
        Phase::Paused => SLEEP,
        Phase::Asking => include_str!("../../../../assets/brand/transparent/notify.svg"),
        Phase::Idle => return None,
    })
}

fn status(phase: Phase) -> &'static str {
    let say = crate::say::<&'static str>;
    match phase {
        Phase::Idle => say("Ready", "Listo"),
        Phase::Thinking => say("Thinking…", "Pensando…"),
        Phase::Listening => say("Listening…", "Escuchando…"),
        Phase::Acting => say("Working…", "En ello…"),
        Phase::Asking => say("Waiting for your answer", "Esperando tu respuesta"),
        Phase::Done => say("Done", "Hecho"),
        Phase::Stopped => say("Stopped", "Parado"),
        Phase::Failed => say("Couldn't finish", "No ha salido"),
        Phase::Paused => say("Paused", "En pausa"),
    }
}

impl Bar {
    /// The widget as `state` is; without it, off the bar.
    pub fn lumbi(&mut self, state: &Lumbi, painter: &Painter, enabled: bool) -> Result<()> {
        if !enabled {
            if let Some(face) = self.lumbi.take() {
                leave(face.pin.visual())?;
                self.bin(face);
                self.idle(OF)?;
            }
            return Ok(())
        }
        let phase = state.task.phase();
        if self.lumbi.is_none() {
            let (side, across) = (self.px(32.0), self.px(self.high()));
            let (w, h) = self.pair((side, across));
            let pin = Pin::new(painter, (w, h))?;
            let at = Foothold { mid: w / 2.0, foot: h / 2.0 + side * 0.21, side };
            // (Still while it has nothing to do: what moves for ever has the screen drawn for ever.)
            let actor = Puppet::new(painter, side, EYES, at, None)?;
            pin.visual().Children()?.InsertAtTop(actor.visual())?;
            let mic = mark(self, painter, ((w + side) / 2.0, (h - side) / 2.0))?;
            pin.visual().Children()?.InsertAtTop(mic.visual())?;
            let shown = &mut self.widgets[OF as usize];
            pin.on(&shown.glass, across)?;
            pin.put(-side / 2.0)?;
            shown.shows = true;
            shown.own = Some((side, side));
            self.lumbi = Some(Face { pin, actor, mic, hears: false, phase, revision: 0, keys: Vec::new(), hint: None });
            self.lay()?;
        }
        if let Some(face) = &mut self.lumbi && face.hears != state.hears {
            face.hears = state.hears;
            face.mic.fade(if state.hears { 1.0 } else { 0.0 })?;
        }
        if let Some(face) = &mut self.lumbi && face.phase != phase {
            face.phase = phase;
            face.actor.play(motion(phase).as_ref())?;
        }
        if self.opened() == Some(PANEL) && self.lumbi.as_ref().is_some_and(|f| f.revision != state.revision) {
            self.lumbi_panel(state, painter)?;
        }
        self.lumbi_hint(state)
    }

    /// The pointer is on its panel.
    pub fn lumbi_pointed(&self) -> bool {
        let at = self.panel_at(PANEL);
        self.opened() == Some(PANEL) && self.pointer.is_some_and(|(x, y)| x >= at.x && x < at.x + at.w && y >= at.y && y < at.y + at.h)
    }

    pub(super) fn turn_lumbi(&self, open: bool) -> Result<()> {
        self.lumbi.as_ref().map_or(Ok(()), |f| if open { leave(f.pin.visual()) } else { arrive(f.pin.visual()) })
    }

    pub(in crate::bar) fn lumbi_at(&self, x: f32, y: f32) -> Option<Key> {
        if self.opened() != Some(PANEL) || (!self.apart() && self.on_row((x, y))) { return None }
        let at = self.panel_at(PANEL);
        let (x, y) = (x - at.x - self.px(EDGE), y - at.y - self.px(EDGE));
        self.lumbi.as_ref()?.keys.iter().rev().find_map(|(a, k)| (x >= a.x && x < a.x + a.w && y >= a.y && y < a.y + a.h).then_some(*k))
    }

    /// Its panel's lines, told again: only the ones that say something else are painted.
    pub fn lumbi_panel(&mut self, state: &Lumbi, painter: &Painter) -> Result<()> {
        let phase = state.task.phase();
        let (w, h, gap, text) = (self.inner(), self.px(TALL), self.px(APART), self.px(48.0));
        // (What the click that opened it is on: over it all at the top, and under it with the bar at the foot.)
        let bar = if self.apart() || self.stands() { 0.0 } else { self.px(self.high()) - self.px(EDGE) };
        let (top, foot) = if self.screen.edge == Edge::Top { (bar, 0.0) } else { (0.0, bar) };
        let mut board = self.begin_lines(OF);

        // Who it is, and beside it what it does: that alone is painted as it changes.
        let mut head = match board.take("head") {
            Some(row) => row,
            None => {
                let label = if state.demo { crate::say("Lumbi · Demo", "Lumbi · Prueba") } else { "Lumbi" };
                let mut row = self.words(OF, "head", (top + self.px(25.0), top + h, 0.0), |dc| self.title.draw(dc, label, text, top, w - text))?;
                let life = moves().then(|| gesture::read(IDLE).zip(gesture::read(SLEEP))).flatten();
                let actor = Puppet::new(painter, h, EYES, Foothold { mid: h / 2.0, foot: top + self.px(30.0), side: h }, life.as_ref().map(|(idle, sleep)| (idle, sleep)))?;
                actor.play(motion(phase).as_ref())?;
                row.piece.surface.visual().Children()?.InsertAtTop(actor.visual())?;
                let mic = mark(self, painter, (h, top))?;
                row.piece.surface.visual().Children()?.InsertAtTop(mic.visual())?;
                row.has = Has::Mascot(Box::new(Actor(actor, phase, mic, false)));
                row
            }
        };
        if let Has::Mascot(actor) = &mut head.has && actor.1 != phase {
            actor.1 = phase;
            actor.0.play(motion(phase).as_ref())?;
        }
        if let Has::Mascot(actor) = &mut head.has && actor.3 != state.hears {
            actor.3 = state.hears;
            actor.2.fade(if state.hears { 1.0 } else { 0.0 })?;
        }
        board.push(head);
        let mut y = top + self.px(25.0);
        let doing = state.doing.as_deref().unwrap_or(status(phase));
        let line = self.px(27.0);
        let key = format!("does {doing}");
        let says = match board.take(&key) {
            Some(row) => row,
            None => self.words(OF, &key, (line, line, 0.0), |dc| self.dim.draw(dc, doing, text, 0.0, w - text))?,
        };
        board.push(says);
        y += line;

        let answer = match phase {
            Phase::Idle if state.answer.is_empty() => crate::say("Try “volume 40”, “open Paint” or “timer 5 min”.", "Prueba «volumen 40», «abre Paint» o «temporizador 5 min»."),
            _ => &state.answer,
        };
        if !answer.is_empty() {
            let (key, high) = (format!("says {answer}"), self.face.high(answer, w, LINES)? + gap);
            let says = match board.take(&key) {
                Some(row) => row,
                None => self.words(OF, &key, (high, high, 0.0), |dc| self.face.write(dc, answer, (0.0, 0.0), w, LINES))?,
            };
            board.push(says);
            y += high;
        }
        let mut keys = Vec::new();
        if state.answered().is_some() {
            let (row, at) = self.copy_row(painter, &mut board, state.copied.is_some())?;
            board.push(row);
            keys.push((Shape { y, ..at }, Key::Copy));
            y += self.px(rows::COPY);
        }

        let field = Shape { x: 0.0, y: 0.0, w, h, r: self.round(10.0) };
        let (name, ends) = if state.speaks { ("entry, or speak", 2.0 * h) } else { ("entry", h) };
        let entry = match board.take(name) {
            Some(row) => row,
            None => {
                let mut row = self.words(OF, name, (h, h, 0.0), |dc| fill(dc, field, Color { A: 35, ..WHITE }))?;
                let line = Surface::new(painter, (w - ends - self.px(rows::IN)) as u32, h as u32)?;
                line.place(self.px(rows::IN), 0.0)?;
                let caret = Plate::new(painter, Shape { x: 0.0, y: self.px(11.0), w: self.px(2.0), h: self.px(18.0), r: self.px(1.0) }, accent::LIVE)?;
                line.visual().Children()?.InsertAtTop(caret.visual())?;
                let arrow = Surface::new(painter, h as u32, h as u32)?;
                arrow.place(w - h, 0.0)?;
                arrow.paint(|dc| middle(dc, &self.glyph, "\u{E724}", (0.0, 0.0), h))?;
                let on = row.piece.surface.visual().Children()?;
                on.InsertAtTop(line.visual())?;
                on.InsertAtTop(arrow.visual())?;
                let speak = if state.speaks {
                    let (lit, sign, pad) = (Surface::new(painter, h as u32, h as u32)?, Surface::new(painter, h as u32, h as u32)?, self.px(5.0));
                    lit.paint(|dc| fill(dc, Shape { x: pad, y: pad, w: h - 2.0 * pad, h: h - 2.0 * pad, r: h / 2.0 - pad }, OPEN))?;
                    sign.paint(|dc| middle(dc, &self.glyph, MICROPHONE, (0.0, 0.0), h))?;
                    lit.visual().SetOpacity(0.0)?;
                    for one in [&lit, &sign] {
                        one.place(w - 2.0 * h, 0.0)?;
                        on.InsertAtTop(one.visual())?;
                    }
                    Some((lit, sign))
                } else { None };
                row.has = Has::Command(Box::new(Entry { line, caret, arrow, speak }));
                row
            }
        };
        if let Has::Command(e) = &entry.has {
            start::written(&e.line, &e.caret, &self.face, &state.field, if state.question() { crate::say("Type your answer", "Escribe tu respuesta") } else { crate::say("Type an order", "Escribe una orden") }, self.screen.scale)?;
            e.arrow.fade(if state.field.text().is_empty() { 0.4 } else { 1.0 })?;
            if let Some((lit, _)) = &e.speak { lit.fade(if phase == Phase::Listening { 1.0 } else { 0.0 })?; }
        }
        board.push(entry);
        keys.extend([(Shape { y, w: w - ends, ..field }, Key::Field), (Shape { x: w - h, y, w: h, ..field }, Key::Send)]);
        if state.speaks { keys.push((Shape { x: w - 2.0 * h, y, w: h, ..field }, Key::Speak)); }
        y += h;

        // Whether it listens for its name: always there, for the microphone to be closed from here.
        let row = self.wake_row(painter, &mut board, state.wake)?;
        board.push(row);
        keys.push((Shape { y, h: self.px(rows::WAKE), ..field }, Key::Wake));
        y += self.px(rows::WAKE) + gap;

        // With something going on, a stop as wide as there is room for; and beside it the yes, if it asks.
        let mut row: Vec<(Key, &str)> = Vec::new();
        if phase.busy() { row.push((Key::Stop, crate::say("Stop", "Parar"))); }
        if phase == Phase::Asking && !state.question() { row.push((Key::Approve, crate::say("Allow once", "Permitir una vez"))); }
        if state.can_go_on() { row.extend([(Key::Stop, crate::say("Stop", "Parar")), (Key::Continue, crate::say("Continue", "Seguir"))]); }
        // (The stop is where it will be when there is another beside it.)
        let wide = ((w + gap) / if state.uses() { 2.0 } else { row.len().max(1) as f32 }).floor() - gap;
        let places: Vec<Shape> = (0..row.len()).map(|n| Shape { x: (wide + gap) * n as f32, w: wide, ..field }).collect();
        let key = format!("keys {wide} {}", row.iter().map(|k| k.1).collect::<Vec<_>>().join(" "));
        let under = match board.take(&key) {
            Some(row) => row,
            None => self.words(OF, &key, (gap + h + foot, gap + h, 0.0), |dc| {
                if row.is_empty() {
                    let hint = crate::say("Enter to do it · Esc to close", "Intro para hacerlo · Esc para cerrar");
                    return self.dim.draw(dc, hint, 0.0, gap + ((h - self.dim.measure(hint)?.1) / 2.0).round(), w);
                }
                row.iter().zip(&places).try_for_each(|((_, word), at)| {
                    fill(dc, Shape { y: gap, ..*at }, Color { A: 42, ..WHITE })?;
                    let (tw, th) = self.face.measure(word)?;
                    self.face.draw(dc, word, at.x + ((at.w - tw) / 2.0).round(), gap + ((h - th) / 2.0).round(), at.w)
                })
            })?,
        };
        board.push(under);
        keys.extend(row.iter().zip(places).map(|((key, _), at)| (Shape { y, ..at }, *key)));
        if let Some(face) = &mut self.lumbi { (face.keys, face.revision) = (keys, state.revision); }
        self.end_lines(OF, board).map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bar::seen::{Seen, looked_at};
    use lumbak_core::settings::{Look, Settings};

    /// Through the whole trial, in each look: a click where the one that opened it was is still the widget's, each key is
    /// where it is seen, and there is a yes only while something is asked. (In four, to go at once.)
    #[test]
    fn its_keys_in_islands() -> Result<()> { played(&[(Look::Islands, Edge::Bottom), (Look::Islands, Edge::Top)]) }
    #[test]
    fn its_keys_at_a_side() -> Result<()> { played(&[(Look::Islands, Edge::Left), (Look::Islands, Edge::Right)]) }
    #[test]
    fn its_keys_on_a_base() -> Result<()> { played(&[(Look::Base, Edge::Right), (Look::Base, Edge::Bottom)]) }
    #[test]
    fn its_keys_in_the_old_looks() -> Result<()> { played(&[(Look::Windows10, Edge::Bottom), (Look::Windows81, Edge::Bottom), (Look::Windows7, Edge::Top)]) }

    /// The caret goes where the pointer is, also in a text longer than the box; the answer can be copied only while there is one;
    /// and a key with no words says what it is for.
    #[test]
    fn its_box_its_rows_and_what_its_keys_say() -> Result<()> {
        let mut t = Seen::with(Settings { widgets: vec![OF], ..Settings::default() }, 1.0)?;
        let mut state = Lumbi::new(false, false);
        t.bar.lumbi(&state, &t.painter, true)?;
        state.open(&mut t.bar, &t.painter)?;
        t.bar.open(Some(PANEL))?;
        let place = |bar: &Bar, key: Key| {
            let (at, k) = (bar.panel_at(PANEL), bar.lumbi.as_ref().unwrap().keys.iter().find(|k| k.1 == key).map(|k| k.0));
            k.map(|k| (at.x + bar.px(EDGE) + k.x, at.y + bar.px(EDGE) + k.y + k.h / 2.0, k.w))
        };
        assert!(place(&t.bar, Key::Copy).is_none(), "there is nothing to copy yet");
        let (x, y, w) = place(&t.bar, Key::Field).unwrap();
        state.field.paste("abre paint");
        state.revision += 1;
        t.bar.lumbi(&state, &t.painter, true)?;
        assert_eq!((t.bar.lumbi_letter(&state.field, x), t.bar.lumbi_letter(&state.field, x + w)), (0, 10));
        let some = t.bar.lumbi_letter(&state.field, x + t.bar.px(rows::IN) + t.bar.face.measure("abre")?.0);
        assert_eq!(some, 4);
        // (Longer than the box, its end shows; with the caret at the start, its start.)
        state.field.paste(&" y otra cosa".repeat(20));
        state.revision += 1;
        t.bar.lumbi(&state, &t.painter, true)?;
        assert!(state.field.rolled.get() < 0.0 && t.bar.lumbi_letter(&state.field, x) > 20);
        state.field.point(0, false);
        state.revision += 1;
        t.bar.lumbi(&state, &t.painter, true)?;
        assert_eq!((state.field.rolled.get(), t.bar.lumbi_letter(&state.field, x)), (0.0, 0));

        state.answer = "Ya".into();
        state.revision += 1;
        t.bar.lumbi(&state, &t.painter, true)?;
        let says = |bar: &Bar| bar.lumbi.as_ref().unwrap().hint.is_some();
        for (key, tells) in [(Key::Copy, false), (Key::Field, false), (Key::Send, true), (Key::Speak, true), (Key::Wake, true)] {
            let (x, y, w) = place(&t.bar, key).unwrap();
            t.bar.pointer = Some((x + w / 2.0, y));
            t.bar.lumbi(&state, &t.painter, true)?;
            assert_eq!(says(&t.bar), tells, "{key:?}");
        }
        (state.wake, state.copied) = (true, Some(std::time::Instant::now()));
        state.revision += 1;
        t.bar.pointer = Some((x + w / 2.0, y));
        t.bar.lumbi(&state, &t.painter, true)?;
        assert!(!says(&t.bar));
        looked_at(&t, "lumbi-rows")
    }

    fn played(looks: &[(Look, Edge)]) -> Result<()> {
        for &(look, position) in looks {
            let mut t = Seen::with(Settings { look, position, widgets: vec![OF], ..Settings::default() }, 1.0)?;
            let mut state = Lumbi::new(false, true);
            t.bar.lumbi(&state, &t.painter, true)?;
            let (x,y) = t.bar.widget_foot(OF);
            assert!(t.bar.hit(x,y) == Some(Hit::Widget(OF)), "{look:?} {position:?}");
            state.open(&mut t.bar, &t.painter)?;
            t.bar.open(Some(PANEL))?;
            // (Its pill leaves the row for the panel at a side, as any other's does: there is nothing where it was.)
            let left = position.stands() && !t.bar.apart();
            for second in 0..=24 {
                state.play(second);
                t.bar.lumbi(&state, &t.painter, true)?;
                assert!(t.bar.hit(x,y) == Some(Hit::Widget(OF)) || left && t.bar.hit(x, y).is_none(), "{look:?} {position:?} {second}");
                let at = t.bar.panel_at(PANEL);
                let keys = &t.bar.lumbi.as_ref().unwrap().keys;
                assert_eq!(keys.iter().any(|k| k.1 == Key::Approve), matches!(second, 8 | 9 | 12 | 13 | 15 | 16), "{second}");
                assert_eq!(keys.iter().any(|k| k.1 == Key::Continue), second == 19);
                assert_eq!(keys.iter().any(|k| k.1 == Key::Stop), state.task.phase().busy() || second == 19);
                for (a, key) in keys {
                    let hit = t.bar.hit(at.x + t.bar.px(EDGE) + a.x + a.w/2.0, at.y + t.bar.px(EDGE) + a.y + a.h/2.0);
                    assert!(hit == Some(Hit::Lumbi(*key)), "{look:?} {position:?} {second}");
                }
                if second == 12 || (matches!(second, 16 | 17 | 19 | 21 | 23) && position == Edge::Bottom) {
                    looked_at(&t, &format!("lumbi-{look:?}-{position:?}-{second}"))?;
                }
            }
            t.bar.open(None)?;
            t.bar.lumbi(&state, &t.painter, false)?;
            assert!(!t.bar.has(Part::Lumbi));
        }
        Ok(())
    }
}
