//! Two rows of Lumbi's panel that are a key each, and change their word when it is pressed: to copy the answer, and to have it
//! listen for its name. And what a key with no words is for, over it once the pointer has rested there: the compositor counts
//! how long, as in the settings.
use super::*;

/// How high they are.
pub(super) const COPY: f32 = 30.0;
pub(super) const WAKE: f32 = 40.0;
/// From the box's side to what is written in it.
pub(super) const IN: f32 = 14.0;
/// How long the pointer rests, ms.
const REST: u32 = 400;
const HIGH: f32 = 28.0;
const AWAY: f32 = 5.0;
/// Over the panel's words: nothing is seen through it.
const GROUND: Color = Color { A: 255, R: 52, G: 56, B: 70 };

/// What a row says one way and the other, one over the other; and the switch, if it is one.
pub(in crate::bar) struct Turns { pub(super) words: [Surface; 2], pub(super) switch: Option<(Plate, Plate)>, pub(super) on: bool }

/// What the key under the pointer is for.
pub(super) struct Hint { of: (Key, Shape), says: &'static str, piece: Piece }

impl Bar {
    /// The key to copy the answer, that says so for a moment once it is `copied`; and where it is.
    pub(super) fn copy_row(&self, painter: &Painter, was: Option<Row>, copied: bool) -> Result<(Row, Shape)> {
        let says = [("\u{E8C8}", crate::say("Copy", "Copiar")), ("\u{E73E}", crate::say("Copied", "Copiado"))];
        let (high, sign, gap) = (self.px(COPY - 6.0), self.px(12.0), self.px(8.0));
        let wide = says.iter().map(|s| self.dim.measure(s.1).map(|m| m.0)).collect::<Result<Vec<f32>>>()?.into_iter().fold(0.0, f32::max);
        let at = Shape { x: 0.0, y: 0.0, w: (gap + sign + gap + wide + gap).ceil(), h: high, r: self.round(8.0) };
        let mut row = match was {
            Some(row) => row,
            None => {
                let mut row = self.words(OF, "copy", (self.px(COPY), high, 0.0), |dc| fill(dc, at, Color { A: 26, ..WHITE }))?;
                let glyph = Text::glyphs(painter, sign, WHITE)?;
                let word = |(mark, word): (&str, &str)| -> Result<Surface> {
                    let one = Surface::new(painter, at.w as u32, high as u32)?;
                    one.paint(|dc| {
                        glyph.draw(dc, mark, gap, ((high - glyph.measure(mark)?.1) / 2.0).round(), at.w)?;
                        self.dim.draw(dc, word, gap + sign + gap, ((high - self.dim.measure(word)?.1) / 2.0).round(), at.w)
                    })?;
                    row.piece.surface.visual().Children()?.InsertAtTop(one.visual())?;
                    Ok(one)
                };
                row.has = Has::Turns(Box::new(Turns { words: [word(says[0])?, word(says[1])?], switch: None, on: copied }.set()?));
                row
            }
        };
        row.turn(copied)?;
        Ok((row, at))
    }

    /// Whether it listens for its name, with a switch.
    pub(super) fn wake_row(&self, painter: &Painter, board: &mut Board, on: bool) -> Result<Row> {
        let mut row = match board.take("wake") {
            Some(row) => row,
            None => {
                let (high, wide) = (self.px(WAKE), self.inner());
                let track = Shape { x: wide - self.px(38.0), y: ((high - self.px(20.0)) / 2.0).round(), w: self.px(38.0), h: self.px(20.0), r: self.px(10.0) };
                let name = crate::lumbi::wakes();
                let mut row = self.words(OF, "wake", (high, high, 0.0), |dc| {
                    fill(dc, track, Color { A: 46, ..WHITE })?;
                    self.face.draw(dc, name, 0.0, ((high - self.face.measure(name)?.1) / 2.0).round(), wide)
                })?;
                let children = row.piece.surface.visual().Children()?;
                let lit = Plate::new(painter, track, accent::LIVE)?;
                let knob = Plate::new(painter, knob(track, on), WHITE)?;
                for plate in [&lit, &knob] { children.InsertAtTop(plate.visual())?; }
                // (Windows' own words beside a switch.)
                let word = |word: &str| -> Result<Surface> {
                    let (w, h) = self.dim.measure(word)?;
                    let one = Surface::new(painter, w.ceil() as u32 + 1, high as u32)?;
                    one.paint(|dc| self.dim.draw(dc, word, 0.0, ((high - h) / 2.0).round(), wide))?;
                    one.place(track.x - self.px(8.0) - w.ceil(), 0.0)?;
                    children.InsertAtTop(one.visual())?;
                    Ok(one)
                };
                let words = [word(crate::say("Off", "Desactivado"))?, word(crate::say("On", "Activado"))?];
                row.has = Has::Turns(Box::new(Turns { words, switch: Some((lit, knob)), on }.set()?));
                row
            }
        };
        row.turn(on)?;
        Ok(row)
    }

    /// The byte of what is typed that is under `x`.
    pub fn lumbi_letter(&self, field: &lumbak_core::field::Field, x: f32) -> usize {
        start::letter(&self.face, field, x - self.panel_at(PANEL).x - self.px(EDGE) - self.px(IN)).unwrap_or(field.text().len())
    }

    /// The key under the pointer says what it is for, or no longer.
    pub(super) fn lumbi_hint(&mut self, state: &Lumbi) -> Result<()> {
        let Some(face) = &self.lumbi else { return Ok(()) };
        let on = self.pointer.filter(|_| self.opened() == Some(PANEL)).and_then(|(x, y)| self.lumbi_at(x, y));
        let new = on.and_then(|key| Some(((key, self.lumbi_keys().iter().find(|k| k.1 == key)?.0), tip(key, state)?)));
        if face.hint.as_ref().map(|h| (h.of, h.says)) == new { return Ok(()) }
        let new = new.map(|(of, says)| -> Result<Hint> {
            let ((wide, tall), pad, h) = (self.dim.measure(says)?, self.px(10.0), self.px(HIGH));
            let w = wide.ceil() + 2.0 * pad;
            let shown = &self.widgets[OF as usize];
            let piece = shown.stand.piece(w as u32, h as u32)?;
            piece.surface.paint(|dc| {
                fill(dc, Shape { x: 0.0, y: 0.0, w, h, r: self.round(8.0) }, GROUND)?;
                self.dim.draw(dc, says, pad, ((h - tall) / 2.0).round(), w)
            })?;
            let (size, edge) = (shown.size, self.px(EDGE));
            let x = (edge + of.1.x + (of.1.w - w) / 2.0).min(size.0 - w - edge / 2.0).max(edge / 2.0).round();
            self.set_piece(OF, &piece, (x, size.1 - (edge + of.1.y - self.px(AWAY) - h)), true)?;
            piece.surface.enter_after(REST, 0.0, self.px(4.0))?;
            Ok(Hint { of, says, piece })
        }).transpose()?;
        let old = self.lumbi.as_mut().and_then(|face| std::mem::replace(&mut face.hint, new));
        if let Some(old) = old {
            old.piece.surface.leave()?;
            self.bin(old);
        }
        Ok(())
    }
}

/// Where the switch's knob is.
fn knob(track: Shape, on: bool) -> Shape {
    let side = (track.h * 0.6).round();
    let air = (track.h - side) / 2.0;
    Shape { x: if on { track.x + track.w - air - side } else { track.x + air }, y: track.y + air, w: side, h: side, r: side / 2.0 }
}

/// What a key is for, if nothing on it says it.
fn tip(key: Key, state: &Lumbi) -> Option<&'static str> {
    let say = crate::say::<&'static str>;
    Some(match key {
        Key::New | Key::Chats if state.holds() => say("Wait until Lumbi finishes", "Espera a que Lumbi acabe"),
        Key::New => say("New chat", "Chat nuevo"),
        Key::Chats => say("Chats", "Chats"),
        Key::Delete(Some(_)) if !matches!(state.sure, Some(Some(_))) => say("Delete chat", "Eliminar chat"),
        Key::Tuck if state.holds() => say("Goes on from the bar", "Sigue desde la barra"),
        Key::Tuck => say("Close", "Cerrar"),
        Key::Send => say("Send", "Enviar"),
        Key::Speak if state.live.is_some() => say("End the conversation", "Terminar la conversación"),
        Key::Speak if state.task.phase() == Phase::Listening => say("Stop listening", "Dejar de escuchar"),
        Key::Speak => say("Talk with Lumbi", "Hablar con Lumbi"),
        Key::Wake if state.wake => say("Closes the microphone", "Cierra el micrófono"),
        Key::Wake => say("Keeps the microphone open", "Deja el micrófono abierto"),
        Key::Mute if state.live.as_ref().is_some_and(|l| l.muted) => say("Opens the microphone again", "Vuelve a abrir el micrófono"),
        Key::Mute => say("Closes the microphone, and the conversation goes on", "Cierra el micrófono, y la conversación sigue"),
        _ => return None,
    })
}

impl Turns {
    /// As it is from the start: nothing moves.
    pub(super) fn set(self) -> Result<Self> {
        for (n, word) in self.words.iter().enumerate() { word.visual().SetOpacity(if (n == 1) == self.on { 1.0 } else { 0.0 })?; }
        if let Some((lit, _)) = &self.switch { lit.visual().SetOpacity(if self.on { 1.0 } else { 0.0 })?; }
        Ok(self)
    }
}

impl Row {
    /// It says the other thing from now on, and its switch goes there.
    pub(super) fn turn(&mut self, on: bool) -> Result<()> {
        let Has::Turns(turns) = &mut self.has else { return Ok(()) };
        if std::mem::replace(&mut turns.on, on) == on { return Ok(()) }
        for (n, word) in turns.words.iter().enumerate() { word.fade(if (n == 1) == on { 1.0 } else { 0.0 })?; }
        if let Some((lit, at)) = &turns.switch {
            lit.fade(if on { 1.0 } else { 0.0 })?;
            at.go(knob(lit.to(), on))?;
        }
        Ok(())
    }
}
