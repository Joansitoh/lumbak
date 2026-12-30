//! What the pill says while it is closed.
use crate::bar::*;

impl Bar {
    /// The pill says `face`. The same thing as before (the volume a little higher, a second less) is
    /// painted in place; another comes in softly while the old one leaves quickly and the glass
    /// takes its size. `cover` is the picture of what is playing.
    pub fn say(&mut self, face: &Face, icons: &mut Icons, cover: Option<&Arc<Icon>>) -> Result<()> {
        if self.flat() || !self.holds_part(Part::Pill) {
            return Ok(());
        }
        // (In the menu bar of macOS' look a volume has a card of its own, and the pill goes on with what it said.)
        let was;
        let face = if self.is_menu() {
            let turned = match face {
                Face::Volume(v) => Some((None, *v)),
                Face::App(app, v) => Some((Some(&app[..]), *v)),
                _ => None,
            };
            self.hud(turned, icons)?;
            was = turned.map(|_| self.said.clone().unwrap_or(Face::Idle(pill::Greeting::Morning)));
            was.as_ref().unwrap_or(face)
        } else {
            face
        };
        // (Of another accent, what is painted with it gives its place as another face would.)
        let tint = accent::now();
        let tinted = matches!(face, Face::Idle(_)) && std::mem::replace(&mut self.tint, tint) != tint;
        if self.said.as_ref() == Some(face) && !std::mem::take(&mut self.stale) && !tinted {
            return Ok(());
        }
        let same = !tinted && self.said.as_ref().is_some_and(|s| pill::identity(s) == pill::identity(face));
        let before = self.said.replace(face.clone());
        if !same {
            self.faces.swap(0, 1);
        }
        let (h, pad) = (self.px(self.high()), self.px(ENDS));
        let middle = |th: f32| ((h - th) / 2.0).round();
        match face {
            Face::Volume(v) => self.say_loud(None, *v, icons, !same)?,
            Face::App(app, v) => self.say_loud(Some(app), *v, icons, !same)?,
            Face::Resume(what) => self.say_resume(what, icons)?,
            Face::Code(_) => self.say_code()?,
            _ if self.stands() && !matches!(face, Face::Media(_)) => self.say_standing(face, icons)?,
            Face::Idle(greeting) => {
                let greeting = crate::greeting(*greeting);
                let (w, th) = self.face.measure(greeting)?;
                let dot = self.px(7.0);
                self.faces[0].resize((pad + dot + self.px(10.0) + w + pad) as u32, h as u32)?;
                self.faces[0].paint(|dc| {
                    fill(dc, Shape { x: pad, y: middle(dot), w: dot, h: dot, r: dot / 2.0 }, tint)?;
                    self.face.draw(dc, greeting, pad + dot + self.px(10.0), middle(th), f32::MAX)
                })?;
            }
            // Its sender's icon, or a bell.
            Face::Notification(n) => {
                // (A provider's mark is whole, as on the card: a circle would cut what reaches its corners.)
                let round = if lumbak_core::mail::marks::is(&n.sender) { 0.25 } else { 0.5 };
                self.card(icons.get(&n.sender, self.px(FACE.0) as u32).map(|icon| (icon, round)), '\u{EA8F}', &n.title, &n.text, (150.0, 330.0))?
            }
            Face::Media(t) => {
                // Its picture and whether it plays change without a word painted again.
                if !matches!(&before, Some(Face::Media(b)) if (&b.title, &b.artist) == (&t.title, &t.artist)) {
                    self.track(&t.title, &t.artist)?;
                }
                self.art(&t.app, icons, cover)?
            }
            Face::Timer { kind, left, paused, .. } => {
                let kind = match (paused, kind) {
                    (true, _) => crate::say("Paused", "En pausa"),
                    (_, timer::Kind::Focus) => crate::say("Focus", "Concentración"),
                    _ => crate::say("Timer", "Temporizador"),
                };
                self.card(None, '\u{E916}', &timer::label(*left), kind, (60.0, 160.0))?
            }
        }
        // Open, it is the panel that shows: the face waits under it for the pill to come back.
        if !same && !self.unfaced() {
            self.faces[1].leave()?;
            self.faces[0].arrive()?;
        } else if !same {
            self.faces[1].visual().SetOpacity(0.0)?;
        }
        self.lay()?;
        self.stage()
    }

    /// The pill is its panel now, or a notification's card, and its face is not seen.
    pub(in crate::bar) fn unfaced(&self) -> bool {
        !self.apart() && (self.noticed() || self.parting() || self.open == Some(Panel::Home) && !self.has_risen())
    }

    /// A face of two lines beside a picture (or a glyph, with none), as wide as its words within
    /// those limits.
    // ponytail: the picture's corners are square. Round ones when pictures can be cut to a shape.
    pub(in crate::bar) fn card(&self, image: Option<(&Icon, f32)>, glyph: char, title: &str, text: &str, (least, most): (f32, f32)) -> Result<()> {
        let (h, side, edge) = (self.px(self.high()), self.px(FACE.0), self.px(FACE.1));
        let (tw, sw) = (self.face.measure(title)?.0, self.dim.measure(text)?.0);
        let room = tw.max(sw).clamp(self.px(least), self.px(most));
        let x = edge + side + self.px(FACE.2);
        self.faces[0].resize((x + room + self.px(16.0)) as u32, h as u32)?;
        self.faces[0].paint(|dc| {
            match image {
                // In its square, as round as the pills are: a circle in a whole pill, as a song's cover.
                Some((p, round)) => lumbak_compose::cover(dc, &p.bgra, (p.w, p.h), Shape { x: edge, y: ((h - side) / 2.0).round(), w: side, h: side, r: self.corner(side * round) })?,
                None => {
                    let mut one = [0; 4];
                    let glyph = &*glyph.encode_utf8(&mut one);
                    let (gw, gh) = self.glyph.measure(glyph)?;
                    self.glyph.draw(dc, glyph, edge + ((side - gw) / 2.0).round(), ((h - gh) / 2.0).round(), f32::MAX)?
                }
            }
            self.lines(dc, title, text, x, room)
        })
    }

    /// Two lines at `x` in a face, one over the other in its middle; or the first alone.
    pub(in crate::bar) fn lines(&self, dc: &Context, title: &str, text: &str, x: f32, room: f32) -> Result<()> {
        let (top, second) = self.line_tops(title, text)?;
        self.face.draw(dc, title, x, top, room)?;
        if text.is_empty() { Ok(()) } else { self.dim.draw(dc, text, x, second, room) }
    }

    /// How far down each of the two is.
    pub(in crate::bar) fn line_tops(&self, title: &str, text: &str) -> Result<(f32, f32)> {
        let (h, th) = (self.px(self.high()), self.face.measure(title)?.1);
        if text.is_empty() {
            return Ok((((h - th) / 2.0).round(), h));
        }
        // (Closer than their line boxes, which have air of their own: the two read as one thing.)
        let closer = self.px(3.0);
        let top = ((h - th - self.dim.measure(text)?.1 + closer) / 2.0).round();
        Ok((top, top + th - closer))
    }
}
