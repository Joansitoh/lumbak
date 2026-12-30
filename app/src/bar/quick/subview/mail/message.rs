//! A message, whole.
use super::*;

/// The whole date of a message.
pub(super) fn whole(at: &SYSTEMTIME) -> String {
    format!("{}, {}", begun(&crate::lang::date(at, w!("dddd d MMM yyyy"))), crate::lang::time(Some(at), false))
}

/// How long a file is.
pub(super) fn size(bytes: usize) -> String {
    match bytes as f32 / 1024.0 {
        kb @ ..1000.0 => format!("{:.0} KB", kb.max(1.0)),
        kb => format!("{:.1} MB", kb / 1024.0).replace('.', &crate::lang::numbers().point),
    }
}

/// A text in parts that are painted one by one, each with whole lines of it, unless one is as long as all that.
pub(super) fn in_parts(text: &str) -> Vec<&str> {
    let (mut all, mut rest) = (Vec::new(), text);
    while !rest.is_empty() {
        let (mut lines, mut end, mut space) = (0, None, None);
        let mut letters = rest.char_indices();
        for (at, c) in letters.by_ref().take(TOGETHER.0) {
            match c {
                '\n' => (lines, end) = (lines + 1, Some(at)),
                ' ' => space = Some(at),
                _ => {}
            }
            if lines == TOGETHER.1 {
                break;
            }
        }
        // (What is left is all of it, or it is cut at a line's end, at a word's, or wherever.)
        let over = letters.next().map(|(at, _)| at);
        let Some(at) = over.map(|over| end.or(space).unwrap_or(over)) else {
            all.push(rest);
            break;
        };
        let (part, more) = rest.split_at(at);
        all.push(part);
        rest = more.strip_prefix(['\n', ' ']).unwrap_or(more);
    }
    all
}

/// How much of `text` fits in a line of `room`, by its words. (None fits: all of it.)
fn first_line(pen: &Text, text: &str, room: f32) -> Result<usize> {
    let mut end = 0;
    for at in text.match_indices(' ').map(|(at, _)| at).chain([text.len()]) {
        if pen.measure(text.get(..at).unwrap_or_default())?.0 > room {
            break;
        }
        end = at;
    }
    Ok(if end == 0 { text.len() } else { end })
}

impl Bar {
    /// A message: who, what about, when and to which mailbox; what it says; and what is attached.
    pub(super) fn mail_message(&self, painter: &Painter, laying: &mut Laying, open: &Open) -> Result<f32> {
        let (px, (x, w), m) = (|v: f32| self.px(v), self.form_inside(), &open.m);
        let (face, big, dim) = (self.form_pen(painter, FROM)?, self.form_pen(painter, ABOUT)?, &self.dim);
        let (circle, beside) = (Shape { x: 0.0, y: 0.0, w: px(FACE), h: px(FACE), r: px(FACE) / 2.0 }, px(FACE + 12.0));
        laying.piece(Key::Mail(Bit::Round(m.which.clone())), Shape { x, y: px(IN), ..circle }, |dc| self.form_circle(dc, circle, (&m.letter, m.hue), &self.form_pen(painter, 13.0 / LESS[0])?))?;
        // (With no name, the address is what is in its place.)
        let address = if m.address == m.from { "" } else { &m.address };
        let ((_, nh), (_, ah), room) = (face.measure("0")?, dim.measure("0")?, w - beside);
        let top = px(IN) + ((circle.h - nh - if address.is_empty() { 0.0 } else { ah }) / 2.0).round();
        laying.piece(Key::Mail(Bit::From(m.which.clone())), Shape { x: x + beside, y: top, w: room, h: nh, r: 0.0 }, |dc| face.draw(dc, &m.from, 0.0, 0.0, room))?;
        if !address.is_empty() {
            self.mail_says(laying, (x + beside, top + nh, room), address, dim)?;
        }
        // The subject, whole: its first line is what was in the list.
        let mut y = px(IN) + circle.h + px(12.0);
        let (first, rest) = m.subject.split_at(first_line(&big, &m.subject, w)?);
        for (text, is_first) in [(first, true), (rest.trim_start(), false)].into_iter().filter(|(text, _)| !text.is_empty()) {
            let high = big.high(text, w, 8)?;
            laying.piece(Key::Mail(Bit::About(m.which.clone(), is_first)), Shape { x, y, w, h: high, r: 0.0 }, |dc| big.write(dc, text, (0.0, 0.0), w, 8))?;
            y += high;
        }
        y += px(8.0);
        for text in [m.when.clone(), crate::say(format!("To {}", m.to), format!("Para {}", m.to))].iter().filter(|text| !text.is_empty()) {
            y = self.mail_says(laying, (x, y, w), text, dim)?;
        }
        let from = self.mail_card(painter, laying, "head", (0.0, y + px(IN)))?;
        // What it says.
        y = from + px(IN);
        let says = match &open.came {
            None => {
                y = self.mail_says(laying, (x, y, w), crate::say("Reading…", "Leyendo…"), dim)?;
                None
            }
            Some(Err(fail)) => {
                y = self.mail_warns(laying, (x, y, w), why(*fail))? + px(12.0);
                y = self.mail_button(painter, laying, (x, y, w), (crate::say("Try again", "Reintentar"), false), Some(Act::Retry))?;
                None
            }
            Some(Ok(says)) => Some(says),
        };
        let Some(says) = says else { return Ok(self.mail_card(painter, laying, "says", (from, y + px(IN)))? - px(GAP)) };
        let pen = dim.tinted(Color { A: 235, ..WHITE });
        for part in in_parts(&says.text) {
            let lines = part.len() + 1; // (more than it can take)
            let high = pen.high(part, w, lines)?;
            laying.piece(Key::Mail(Bit::Text(part.into())), Shape { x, y, w, h: high, r: 0.0 }, |dc| pen.write(dc, part, (0.0, 0.0), w, lines))?;
            y += high;
        }
        let ends = match (says.text.is_empty(), says.more) {
            (true, _) => Some(crate::say("There is no text in this message that can be shown here.", "Este mensaje no tiene texto que se pueda mostrar aquí.")),
            (_, true) => Some(crate::say("The message goes on, but no more of it is shown here.", "El mensaje sigue, pero aquí no se muestra más.")),
            _ => None,
        };
        if let Some(text) = ends {
            y = self.mail_says(laying, (x, if says.text.is_empty() { y } else { y + px(12.0) }, w), text, dim)?;
        }
        y = self.mail_card(painter, laying, "says", (from, y + px(IN)))?;
        if says.files.is_empty() && !says.cut {
            return Ok(y - px(GAP));
        }
        // What is attached: only told.
        let from = y;
        y = self.mail_says(laying, (x, y + px(12.0), w), crate::say("Attachments", "Adjuntos"), dim)? + px(4.0);
        for (n, file) in says.files.iter().enumerate() {
            let name = if file.name.is_empty() { crate::say("No name", "Sin nombre") } else { &file.name };
            let long = file.size.map(size).unwrap_or_default();
            laying.piece(Key::Mail(Bit::File(format!("{n}\n{name}\n{long}"))), Shape { x, y, w, h: px(FILE), r: 0.0 }, |dc| {
                let ((_, gh), (_, h), (lw, lh)) = (self.glyph.measure(CLIP)?, pen.measure(name)?, dim.measure(&long)?);
                self.glyph.draw(dc, CLIP, 0.0, ((px(FILE) - gh) / 2.0).round(), f32::MAX)?;
                pen.draw(dc, name, px(26.0), ((px(FILE) - h) / 2.0).round(), w - px(26.0 + 10.0) - lw)?;
                dim.draw(dc, &long, w - lw, ((px(FILE) - lh) / 2.0).round(), f32::MAX)
            })?;
            y += px(FILE);
        }
        if says.cut {
            y = self.mail_says(laying, (x, y + px(4.0), w), crate::say("The message is too long to tell all it has.", "El mensaje es demasiado largo para decir todos los que tiene."), dim)?;
        }
        Ok(self.mail_card(painter, laying, "files", (from, y + px(12.0)))? - px(GAP))
    }
}
