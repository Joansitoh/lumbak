//! Lumbi on the bar and in its panel: the mascot of the welcome tour, moved by the compositor, which plays how it is. In the
//! panel it has over it what it does and what it answers, a line at a time, and under them the box to type in and the keys.
//! What is nearest the bar has nothing in it, so that the click that opened the panel closes it from the same place.
use super::*;
use crate::lumbi::{Button as Key, Lumbi, PANEL};
use crate::lumbi::Hearing;
use lumbak_compose::Foothold;
use lumbak_core::alive::Beat;
use lumbak_core::lumbi::Phase;

pub mod mascot;
pub(in crate::bar) use mascot::Mascot;
pub(in crate::bar) mod chat;
pub(in crate::bar) mod rows;
pub(in crate::bar) mod steps;

const OF: Widget = Widget::Lumbi;
/// The mascot on the bar, and how far under the middle of the row its foot is, in parts of that; and in the panel's head,
/// with its foot from the head's top.
const SIDE: f32 = 52.0;
const UNDER: f32 = 0.21;
const HEAD: (f32, f32) = (58.0, 36.0);
/// How much of its drawing its face is across: what it takes of the pill.
const FACE: f32 = 0.78;
/// What lights the key to speak.
const OPEN: Color = Color { A: 255, R: 224, G: 60, B: 60 };
/// And what is behind the word that deletes: darker, for the white on it to be read.
const SURE: Color = Color { A: 255, R: 188, G: 44, B: 44 };
const MICROPHONE: &str = "\u{E720}";
/// The box to type in and the keys; what is between two rows.
const TALL: f32 = 40.0;
const APART: f32 = 10.0;
/// Between the mascot on the bar and what it says there, and how wide that is at most.
const GAP: f32 = 4.0;
const MOST: f32 = 220.0;

pub struct Face {
    pin: Pin,
    mascot: Mascot,
    revision: usize,
    /// Where each key of the panel is, from its first line's corner; those of what was said are in it (`chat`). And how high what
    /// was said is, by its number.
    keys: Vec<(Shape, Key)>,
    highs: std::collections::HashMap<u32, f32>,
    /// What the pill says beside it while something goes on with the panel shut, and how wide that is.
    word: Option<(String, Surface, f32)>,
}

/// The box to type in: what is written, and what is painted once.
pub(in crate::bar) struct Entry {
    line: Surface,
    caret: Plate,
    arrow: Surface,
    /// Its key to speak, and what lights it.
    speak: Option<(Surface, Surface)>,
}

fn middle(dc: &Context, glyph: &Text, sign: &str, (x, y): (f32, f32), side: f32) -> Result<()> {
    let (w, h) = glyph.measure(sign)?;
    glyph.draw(dc, sign, x + ((side - w) / 2.0).round(), y + ((side - h) / 2.0).round(), side)
}

/// The mark that it is still a trial, after its name: `x` is where that ends and `mid` its middle. Amber, not the accent: it warns.
pub(in crate::bar) fn alpha(dc: &Context, pen: &Text, (x, mid): (f32, f32), scale: f32) -> Result<()> {
    const AMBER: Color = Color { A: 255, R: 255, G: 190, B: 92 };
    let px = |v: f32| (v * scale).round();
    let what = crate::say("Alpha", "Alfa");
    let (w, h) = pen.measure(what)?;
    let at = Shape { x: (x + px(8.0)).round(), y: (mid - h / 2.0).round() - px(1.0), w: w + 2.0 * px(7.0), h: h + 2.0 * px(1.0), r: (h / 2.0 + px(1.0)).round() };
    fill(dc, at, Color { A: 46, ..AMBER })?;
    pen.tinted(AMBER).draw(dc, what, at.x + px(7.0), at.y + px(1.0), f32::MAX)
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
        if !enabled || !self.holds_part(Part::Lumbi) {
            if let Some(face) = self.lumbi.take() {
                leave(face.pin.visual())?;
                self.bin(face);
                self.idle(OF)?;
            }
            return Ok(())
        }
        if self.lumbi.is_none() {
            let (side, across) = (self.px(SIDE), self.px(self.high()));
            let pin = Pin::new(painter, self.pair((side, across)))?;
            // (Still while it has nothing to do: what moves for ever has the screen drawn for ever.)
            let mascot = Mascot::new(painter, side, self.screen.scale, self.lumbi_seat(), state.phase(), state.hearing())?;
            pin.visual().Children()?.InsertAtTop(mascot.puppet().visual())?;
            let shown = &mut self.widgets[OF as usize];
            pin.on(&shown.glass, across)?;
            pin.put(-side / 2.0)?;
            shown.shows = true;
            shown.own = Some(((side * FACE).round(), (side * FACE).round()));
            self.lumbi = Some(Face { pin, mascot, revision: 0, keys: Vec::new(), highs: Default::default(), word: None });
            self.lay()?;
        }
        if self.opened() == Some(PANEL) && self.lumbi.as_ref().is_some_and(|f| f.revision != state.revision) {
            self.lumbi_panel(state, painter)?;
        }
        self.lumbi_word(state, painter)?;
        // (With its panel open it is in the head of it, unless that is another glass: the same one goes there and back.)
        let (seat, swing) = (self.lumbi_seat(), self.glass_of(PANEL).swing());
        self.mascots().try_for_each(|mascot| mascot.be(state.phase(), state.hearing()))?;
        if let Some(face) = &mut self.lumbi { face.mascot.sits(seat, swing)?; }
        Ok(())
    }

    /// The pill says how it is while its panel is shut and something goes on, and is as wide as that takes. (At a side there
    /// is no room for words.)
    fn lumbi_word(&mut self, state: &Lumbi, painter: &Painter) -> Result<()> {
        let word = if state.tucked() && !self.stands() { state.brief().or_else(|| Self::lumbi_status(state).map(Into::into)) } else { None };
        let (side, across, gap) = (self.px(SIDE), self.px(self.high()), self.px(GAP));
        let own = (side * FACE).round();
        let Some(face) = &mut self.lumbi else { return Ok(()) };
        if face.word.as_ref().map(|w| &*w.0) == word.as_deref() { return Ok(()) }
        let old = face.word.take();
        let mut long = own;
        if let Some(word) = word.as_deref() {
            let (w, h) = self.face.measure(word)?;
            let w = w.min((MOST * self.screen.scale).round());
            let there = Surface::new(painter, w as u32, h as u32)?;
            there.paint(|dc| self.face.draw(dc, word, 0.0, 0.0, w))?;
            long = own + gap + w;
            // (From the pin's corner, whose middle is the glass's.)
            there.place(((side - long) / 2.0).round() + own + gap, ((across - h) / 2.0).round())?;
            face.pin.visual().Children()?.InsertAtBottom(there.visual())?;
            there.enter_after(if old.is_some() { 60 } else { 110 }, -self.screen.scale * 6.0, 0.0)?;
            face.word = Some((word.to_string(), there, w));
        }
        if let Some((_, there, _)) = old {
            there.leave()?;
            self.bin(there);
        }
        self.widgets[OF as usize].own = Some((long, long));
        self.lay()
    }

    /// How far left of the pill's middle the mascot stands, with words beside it.
    fn lumbi_aside(&self) -> f32 {
        self.lumbi.as_ref().and_then(|face| face.word.as_ref()).map_or(0.0, |word| ((word.2 + self.px(GAP)) / 2.0).round())
    }

    /// How it is, in a word or two: nothing while nothing goes on.
    fn lumbi_status(state: &Lumbi) -> Option<&'static str> {
        match (state.phase(), state.hearing()) {
            (Phase::Listening, Hearing::Off) if state.live.as_ref().is_some_and(|l| l.muted) => Some(crate::say("Microphone off", "Micrófono apagado")),
            (Phase::Listening | Phase::Thinking, Hearing::Speaks) => Some(crate::say("Talking…", "Hablando…")),
            (Phase::Idle, Hearing::Awake | Hearing::Talking) => Some(status(Phase::Listening)),
            (Phase::Idle, _) => None,
            (phase, _) => Some(status(phase)),
        }
    }

    /// The one on the bar, and the one in the head of a panel that is another glass.
    fn mascots(&mut self) -> impl Iterator<Item = &mut Mascot> {
        let head = self.widgets[OF as usize].rows.iter_mut().find_map(|row| if let Has::Mascot(mascot) = &mut row.has { Some(&mut **mascot) } else { None });
        self.lumbi.as_mut().map(|face| &mut face.mascot).into_iter().chain(head)
    }

    /// Its panel is open, and is what its pill grew into.
    fn lumbi_grown(&self) -> bool { self.opened() == Some(PANEL) && !self.apart() }

    /// What the panel leaves clear over its lines in a pill at the top: what the click that opened it is on.
    fn lumbi_clear(&self) -> f32 {
        if self.apart() || self.screen.edge != Edge::Top { 0.0 } else { self.px(self.high()) - self.px(EDGE) }
    }

    /// Where the one in the head stands, from the panel's corner.
    fn lumbi_head(&self) -> Foothold {
        let (side, edge) = (self.px(HEAD.0), self.px(EDGE));
        Foothold { mid: edge + side / 2.0, foot: edge + self.lumbi_clear() + self.px(HEAD.1), side }
    }

    /// Where the bar's stands, from the corner of what holds it.
    fn lumbi_seat(&self) -> Foothold {
        let (side, across) = (self.px(SIDE), self.px(self.high()));
        let (w, h) = self.pair((side, across));
        if !self.lumbi_grown() { return Foothold { mid: w / 2.0 - self.lumbi_aside(), foot: h / 2.0 + side * UNDER, side } }
        // (That corner is where its pin is in the glass: `Pin::on`.)
        let (glass, head) = (self.panel_at(PANEL), self.lumbi_head());
        let (x, y) = match self.screen.edge {
            Edge::Bottom => ((glass.w - w) / 2.0, (glass.h - across).floor()),
            Edge::Top => ((glass.w - w) / 2.0, 0.0),
            Edge::Left | Edge::Right => (0.0, (glass.h - h) / 2.0),
        };
        Foothold { mid: head.mid - x, foot: head.foot - y, ..head }
    }

    /// Where the bar's stands on the desktop: what goes out of it comes from there, and goes back.
    pub fn lumbi_home(&self) -> Foothold {
        let (left, top) = (self.screen.rect.left as f32, self.screen.rect.top as f32);
        if self.lumbi_grown() {
            let (at, head) = (self.panel_at(PANEL), self.lumbi_head());
            return Foothold { mid: left + at.x + head.mid, foot: top + at.y + head.foot, ..head }
        }
        let ((x, y), side) = (self.widget_foot(OF), self.px(SIDE));
        Foothold { mid: left + x - self.lumbi_aside(), foot: top + y + side * UNDER, side }
    }

    /// What it does by itself, with the pointer at that point of the desktop.
    pub fn lumbi_lives(&mut self, beat: Beat, (x, y): (i32, i32)) -> Result<()> {
        let (home, scale, apart) = (self.lumbi_home(), self.screen.scale, self.opened() == Some(PANEL) && self.apart());
        let from = |at: Foothold| ((x as f32 - at.mid) / scale, (y as f32 - at.foot + at.side * UNDER) / scale);
        let mut eyes = vec![from(home)];
        if apart {
            let (at, head, corner) = (self.panel_at(PANEL), self.lumbi_head(), self.screen.rect);
            eyes.push(from(Foothold { mid: corner.left as f32 + at.x + head.mid, foot: corner.top as f32 + at.y + head.foot, ..head }));
        }
        self.mascots().zip(eyes).try_for_each(|(mascot, at)| mascot.lives(beat, at))
    }

    /// How it is, for whoever rests the pointer on it.
    pub fn lumbi_says(state: &Lumbi) -> String {
        let phase = state.phase();
        let waits = if state.live.is_some() { crate::say("Listening for you", "Te oye") } else if state.wake { crate::say("Listening for “Hey Lumbi”", "Esperando a «Oye Lumbi»") } else { crate::say("Listening for “stop”", "Esperando a «para»") };
        let hears = match state.hearing() {
            Hearing::Off => None,
            Hearing::Waiting | Hearing::Speaks => Some(waits),
            Hearing::Awake | Hearing::Talking => (phase != Phase::Listening).then(|| status(Phase::Listening)),
        };
        std::iter::once("Lumbi").chain((phase != Phase::Idle).then(|| Self::lumbi_status(state).unwrap_or(status(phase)))).chain(hears).collect::<Vec<_>>().join(" · ")
    }

    /// The pointer is on its panel.
    pub fn lumbi_pointed(&self) -> bool {
        let at = self.panel_at(PANEL);
        self.opened() == Some(PANEL) && self.pointer.is_some_and(|(x, y)| x >= at.x && x < at.x + at.w && y >= at.y && y < at.y + at.h)
    }

    pub(in crate::bar) fn lumbi_at(&self, x: f32, y: f32) -> Option<Key> {
        if self.opened() != Some(PANEL) { return None }
        let at = self.panel_at(PANEL);
        let (x, y) = (x - at.x - self.px(EDGE), y - at.y - self.px(EDGE));
        self.lumbi_keys().iter().rev().find_map(|(a, k)| (x >= a.x && x < a.x + a.w && y >= a.y && y < a.y + a.h).then_some(*k))
    }

    /// Its panel's lines, told again: only the ones that say something else are painted.
    pub fn lumbi_panel(&mut self, state: &Lumbi, painter: &Painter) -> Result<()> {
        let phase = state.phase();
        let (w, h, gap, text) = (self.inner(), self.px(TALL), self.px(APART), self.px(60.0));
        let top = self.lumbi_clear();
        let mut board = self.begin_lines(OF);
        let (tools, own) = self.tools_row(painter, &mut board, state, top + self.px(8.0))?;
        let (mut keys, words) = (own.to_vec(), own[0].0.x - self.px(8.0) - text);
        board.push(tools);

        // Who it is, and beside it what it does: that alone is painted as it changes.
        let head = match board.take("head") {
            Some(row) => row,
            None => {
                let label = if state.demo { crate::say("Lumbi · Demo", "Lumbi · Prueba") } else { "Lumbi" };
                let mut row = self.words(OF, "head", (top + self.px(25.0), top + h, 0.0), |dc| {
                    self.title.draw(dc, label, text, top, words)?;
                    let (long, high) = self.title.measure(label)?;
                    alpha(dc, &self.dim, (text + long, top + high / 2.0), self.screen.scale)
                })?;
                // (Else it is the bar's own that comes to stand there.)
                if self.apart() {
                    let (at, edge) = (self.lumbi_head(), self.px(EDGE));
                    let mascot = Mascot::new(painter, at.side, self.screen.scale, Foothold { mid: at.mid - edge, foot: at.foot - edge, ..at }, phase, state.hearing())?;
                    row.piece.surface.visual().Children()?.InsertAtTop(mascot.puppet().visual())?;
                    row.has = Has::Mascot(Box::new(mascot));
                }
                row
            }
        };
        board.push(head);
        let mut y = top + self.px(25.0);
        let doing = state.doing.as_deref().unwrap_or(Self::lumbi_status(state).unwrap_or(status(phase)));
        let line = self.px(27.0);
        let key = format!("does {doing}");
        let says = match board.take(&key) {
            Some(row) => row,
            None => self.words(OF, &key, (line, line, 0.0), |dc| self.dim.draw(dc, doing, text, 0.0, words))?,
        };
        board.push(says);
        y += line;

        // What was said, and what is asked with its keys. (The room is what the rest leaves, which is always as high.)
        let asks: &[(Key, &str)] = &if phase == Phase::Asking && !state.question() {
            let yes = (Key::Approve, if state.asks_leave() { crate::say("Allow", "Permitir") } else if state.live.is_some() { crate::say("Allow it", "Permitirlo") } else { crate::say("Allow once", "Permitir una vez") });
            if state.live.is_some() { vec![yes] } else { vec![(Key::Stop, crate::say("Stop", "Parar")), yes] }
        } else if state.can_go_on() { vec![(Key::Stop, crate::say("Stop", "Parar")), (Key::Continue, crate::say("Continue", "Seguir"))] } else { Vec::new() };
        let high = self.chat_high(self.tallest() - 2.0 * self.px(EDGE) - y - 2.0 * h - self.px(rows::WAKE) - 3.0 * gap);
        let mut talk = self.chat_row(painter, &mut board, state, asks, (y, high))?;
        talk.takes(high + gap);
        board.push(talk);
        y += high + gap;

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
            let hint = match &state.live {
                Some(live) if !live.muted => crate::say("Say it, or type it", "Dilo, o escríbelo"),
                _ if state.question() => crate::say("Type your answer", "Escribe tu respuesta"),
                _ if state.led() => crate::say("Add to it, or change it", "Añade algo, o cámbialo"),
                _ => crate::say("Type an order", "Escribe una orden"),
            };
            start::written(&e.line, &e.caret, &self.face, &state.field, hint, self.screen.scale)?;
            e.arrow.fade(if state.field.text().is_empty() { 0.4 } else { 1.0 })?;
            if let Some((lit, _)) = &e.speak { lit.fade(if state.live.as_ref().map_or(phase == Phase::Listening, |l| !l.muted) { 1.0 } else { 0.0 })?; }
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

        // With something going on, a stop; but what is asked has its own.
        let mut row: Vec<(Key, &str)> = Vec::new();
        if state.live.is_some() || phase.busy() && asks.is_empty() { row.push((Key::Stop, if state.live.is_some() { crate::say("End", "Terminar") } else { crate::say("Stop", "Parar") })); }
        if let Some(live) = &state.live { row.push((Key::Mute, if live.muted { crate::say("Unmute", "Reactivar") } else { crate::say("Mute", "Silenciar") })); }
        let (under, own) = self.keys_row(&mut board, if asks.is_empty() { "keys" } else { "keys, and asks" }, &row, if state.uses() { 2 } else { 1 }, gap)?;
        board.push(under);
        keys.extend(own.into_iter().map(|(at, key)| (Shape { y, ..at }, key)));
        if let Some(face) = &mut self.lumbi { (face.keys, face.revision) = (keys, state.revision); }
        self.end_lines(OF, board)?;
        // (What is under the pointer may be another key now.)
        self.point_lumbi(self.pointer.and_then(|(x, y)| self.lumbi_at(x, y)))
    }

    /// Some keys beside one another, with that much over them: as wide as there is room for, or as if they were `least`, so that the
    /// first is where it will be when there is another beside it. With none, what the keyboard does. And where each is.
    fn keys_row(&self, board: &mut Board, name: &str, row: &[(Key, &'static str)], least: usize, over: f32) -> Result<(Row, Vec<(Shape, Key)>)> {
        let (w, h, gap) = (self.inner(), self.px(TALL), self.px(APART));
        let wide = ((w + gap) / row.len().max(least) as f32).floor() - gap;
        let places: Vec<Shape> = (0..row.len()).map(|n| Shape { x: (wide + gap) * n as f32, y: over, w: wide, h, r: self.round(10.0) }).collect();
        let key = format!("{name} {wide} {}", row.iter().map(|k| k.1).collect::<Vec<_>>().join(" "));
        let under = match board.take(&key) {
            Some(row) => row,
            None => self.words(OF, &key, (over + h, over + h, 0.0), |dc| {
                if row.is_empty() {
                    let hint = if name == "keys" { crate::say("Enter to do it · Esc to close", "Intro para hacerlo · Esc para cerrar") } else { crate::say("Esc to stop", "Esc para parar") };
                    return self.dim.draw(dc, hint, 0.0, over + ((h - self.dim.measure(hint)?.1) / 2.0).round(), w);
                }
                row.iter().zip(&places).try_for_each(|((_, word), at)| {
                    fill(dc, *at, Color { A: 42, ..WHITE })?;
                    let (tw, th) = self.face.measure(word)?;
                    self.face.draw(dc, word, at.x + ((at.w - tw) / 2.0).round(), over + ((h - th) / 2.0).round(), at.w)
                })
            })?,
        };
        Ok((under, row.iter().zip(places).map(|((key, _), at)| (Shape { y: 0.0, ..at }, *key)).collect()))
    }
}

#[cfg(test)]
mod tests;
