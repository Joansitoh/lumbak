//! How the card of a notification comes and goes: out of its line in the pill, whole, or through what was on it.
use super::*;

impl Bar {
    /// Its line in the pill becomes the card, as high as that was at first: its icon, its title and its text go from where they were.
    pub(super) fn grows_from_line(&mut self, [face, title, text]: [(f32, f32); 3], parts: Vec<home::Part>, high: f32) -> Result<()> {
        let low = self.px(self.high());
        let Some(card) = &mut self.notice else { return Ok(()) };
        // (One that was still on its way into that line gives it up.)
        self.gone.retain(|gone| !gone.is::<Card>());
        card.pieces.stand.tall(low, None)?;
        for part in &parts {
            match part.key {
                Key::Face(_) => part.piece.put(face.0, face.1)?,
                Key::Named(_) => part.piece.put(title.0, title.1)?,
                Key::Said(..) => part.piece.put(text.0, text.1)?,
                _ => part.piece.put(part.x, high - part.y)?,
            }
        }
        card.pieces.parts = parts;
        stay(card.pieces.stand.visual())?;
        leave_in(self.faces[0].visual(), 40)?;
        self.screen.keep_over();
        self.lay()?;
        let (swing, small, rise) = (self.pill.swing(), self.px(FACE.0), self.px(10.0));
        let Some(card) = &self.notice else { return Ok(()) };
        card.pieces.stand.tall(high, Some(swing))?;
        for home::Part { key, piece, x, y, .. } in &card.pieces.parts {
            match key {
                Key::Face(_) => piece.size(small / piece.surface.size().0 as f32, 1.0, swing).and(piece.go(*x, high - y, swing))?,
                Key::Named(_) | Key::Said(_, true) => piece.go(*x, high - y, swing)?,
                // (The line had only some of it.)
                Key::Said(_, false) => piece.surface.enter_after(0, 0.0, 0.0).and(piece.go(*x, high - y, swing))?,
                _ => piece.surface.enter_after(150, 0.0, rise)?,
            }
        }
        self.stage()
    }

    /// It comes whole.
    pub(super) fn opens_whole(&mut self, painter: &Painter, parts: Vec<home::Part>, high: f32, alone: bool) -> Result<()> {
        for part in &parts {
            part.piece.put(part.x, high - part.y)?;
        }
        if let Some(card) = &mut self.notice {
            card.pieces.stand.tall(high, None)?;
            card.pieces.parts = parts;
            // (By itself it comes from where it isn't seen: whole.)
            if alone { stay(card.pieces.stand.visual())? } else { arrive(card.pieces.stand.visual())? }
        }
        if alone {
            self.fade_parted()?;
            self.come_alone()?;
        }
        if !self.apart() {
            leave(self.faces[0].visual())?;
        }
        if let Some(toast) = self.toast() {
            self.toast_comes(painter, toast)?;
        }
        self.screen.keep_over();
        self.lay()?;
        self.stage()
    }

    /// What is on the card goes through what was.
    pub(super) fn changes(&mut self, old: Vec<home::Part>, parts: Vec<home::Part>, high: f32) -> Result<()> {
        let by = self.px(10.0);
        self.lay()?;
        let Some(card) = &mut self.notice else { return Ok(()) };
        let swing = card.glass.as_ref().unwrap_or(&self.pill).swing();
        card.pieces.stand.tall(high, Some(swing))?;
        for part in &parts {
            if part.new {
                part.piece.put(part.x, high - part.y)?;
                // (The same one, which carries something it wasn't known to: in its place.)
                match old.iter().find(|o| same(&o.key, &part.key)) {
                    Some(last) => {
                        last.piece.go(last.x, high - last.y, swing)?;
                        part.piece.surface.cross(&last.piece.surface, 180)?;
                    }
                    None => part.piece.surface.enter_after(150, 0.0, by)?,
                }
            } else {
                part.piece.go(part.x, high - part.y, swing)?;
            }
        }
        for part in old.iter().filter(|o| !parts.iter().any(|p| same(&o.key, &p.key))) {
            part.piece.surface.exit(0.0, -by)?;
        }
        card.pieces.parts = parts;
        old.into_iter().for_each(|part| self.bin(part));
        Ok(())
    }

    /// The one that has just been made is on its way: `lay` brings it.
    fn toast_comes(&mut self, painter: &Painter, toast: &Toast) -> Result<()> {
        let Some(at) = self.notice_at() else { return Ok(()) };
        let tail = self.tail(painter, toast, at)?;
        let from = if self.pictured() { at } else { self.past_side(toast, at) };
        let Some(card) = &mut self.notice else { return Ok(()) };
        card.tail = tail;
        card.glass.as_ref().map_or(Ok(()), |glass| glass.be(from).and_then(|()| glass.appear()))
    }

    /// The card closes into the pill, and what that says comes back.
    pub(in crate::bar) fn notice_away(&mut self) -> Result<()> {
        let Some(mut card) = self.notice.take() else { return Ok(()) };
        if self.draft.take().is_some() {
            self.start_caret(true)?;
        }
        if let (Some(toast), Some(glass)) = (self.toast(), &card.glass) {
            glass.go(self.past_side(toast, glass.to()))?;
            glass.fade(0.0)?;
            card.tail.as_ref().map_or(Ok(()), Surface::leave)?;
            self.away.alone = false;
            self.bin(card);
            return self.lay();
        }
        // By itself, it goes back past the edge as it is.
        if std::mem::take(&mut self.away.alone) && self.out() {
            match &card.glass {
                Some(glass) => glass.go(self.past(glass.to()))?,
                None => self.part_alone(card.pieces.size),
            }
            self.bin(card);
            return self.lay();
        }
        // The pill says the same in a line: what is in both goes from one to the other, and only the rest goes away.
        let id = card.said.as_ref().map(|said| said.0.id);
        if let Some([face, title, text]) = id.map_or(Ok(None), |id| self.said_line(id))? {
            self.lay()?;
            let (swing, small) = (self.pill.swing(), self.px(FACE.0));
            card.pieces.stand.tall(self.px(self.high()), Some(swing))?;
            card.pieces.point(&[], None)?;
            for home::Part { key, piece, .. } in &card.pieces.parts {
                match key {
                    Key::Face(_) => piece.size(1.0, small / piece.surface.size().0 as f32, swing).and(piece.go(face.0, face.1, swing))?,
                    Key::Named(_) => piece.go(title.0, title.1, swing)?,
                    Key::Said(_, one) => {
                        piece.go(text.0, text.1, swing)?;
                        piece.surface.fade_after(if *one { GOES } else { 0 }, 0.0)?;
                        continue;
                    }
                    _ => {
                        piece.surface.leave()?;
                        continue;
                    }
                }
                piece.surface.fade_after(GOES, 0.0)?;
            }
            self.faces[0].fade_after(COMES, 1.0)?;
            self.bin(card);
            return self.stage();
        }
        // Or it says something else, and its sender's is the newest icon of the pile there: that goes into it.
        card.pieces.point(&[], None)?;
        let face = card.pieces.parts.iter().find_map(|part| if let Key::Face(sender) = &part.key { Some((part, self.newest_at(sender)?)) } else { None });
        if let (Some((home::Part { piece, .. }, (x, up))), true) = (face, self.is_row()) {
            arrive(self.faces[0].visual())?;
            self.lay()?;
            let (swing, icon) = (self.pill.swing(), self.px(widget::notes::ICON));
            card.pieces.stand.tall(self.px(self.high()), Some(swing))?;
            for part in &card.pieces.parts {
                if !matches!(part.key, Key::Face(_)) {
                    part.piece.surface.leave()?;
                }
            }
            piece.size(1.0, icon / piece.surface.size().0 as f32, swing).and(piece.go(self.px(WIDE) / 2.0 + x, up, swing))?;
            piece.surface.fade_after(GOES, 0.0)?;
            self.stage()?;
            self.newest_after(COMES)?;
            self.bin(card);
            return Ok(());
        }
        leave(card.pieces.stand.visual())?;
        match &card.glass {
            Some(glass) => {
                glass.go(self.notice_from(Some(glass.to())))?;
                glass.fade(0.0)?;
            }
            None => arrive(self.faces[0].visual())?,
        }
        self.bin(card);
        self.lay()?;
        self.stage()
    }
}
