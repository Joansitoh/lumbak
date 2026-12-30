//! The foot of lumbak's own menu: who the user is, the ways of leaving, and the line over them.
use super::*;

impl Bar {
    /// Whether the menu has a foot: in the pill always, for the button of all the apps.
    pub(super) fn start_foots(&self) -> bool {
        self.start_in_pill() || self.chosen.start_user || self.chosen.start_power || self.blocks().is_some()
    }

    /// The line over the foot is there if the foot is.
    pub(super) fn rule(&mut self, painter: &Painter, open: &mut Open) -> Result<()> {
        if self.start_foots() == open.rule.is_some() {
            return Ok(());
        }
        if let Some(rule) = open.rule.take() {
            rule.fade(0.0)?;
            self.bin(rule);
            return Ok(());
        }
        let rule = Plate::new(painter, self.ruled(open, open.room.wide), Color { A: 26, ..WHITE })?.hidden()?;
        open.stand.visual().Children()?.InsertAtTop(rule.visual())?;
        rule.fade(1.0)?;
        open.rule = Some(rule);
        Ok(())
    }

    pub(super) fn ruled(&self, open: &Open, wide: f32) -> Shape {
        Shape { x: open.edge + self.px(PAD), y: -self.px(FOOT), w: (wide - 2.0 * self.px(PAD)).max(0.0), h: 1.0, r: 0.0 }
    }

    /// From the glass's side to the foot's buttons. Words have a ground, which ends where the blocks do.
    pub(super) fn foot_in(&self, open: &Open) -> f32 {
        if open.arranging() { open.edge } else { self.px(EDGE) }
    }

    /// The right of the foot: locking and the power button (in the pill, before them, all the apps); or, asked for
    /// with that, the ways of leaving. Nothing, if the user wants none of them.
    pub(super) fn doors(&mut self, open: &mut Open) -> Result<()> {
        let (door, gap, word) = (self.px(DOOR), self.px(4.0), self.dim.tinted(WHITE));
        let mut all: Vec<(&str, bool, f32, Pick)> = Vec::new();
        if open.leaving {
            for (name, action) in [
                (crate::say("Sign out", "Cerrar sesión"), power::Action::SignOut),
                (crate::say("Sleep", "Suspender"), power::Action::Sleep),
                (crate::say("Restart", "Reiniciar"), power::Action::Restart),
                (crate::say("Shut down", "Apagar"), power::Action::ShutDown),
            ] {
                all.push((name, true, word.measure(name)?.0 + 2.0 * self.px(PAD), Pick::Power(action)));
            }
            all.push(("\u{E711}", false, door, Pick::Leaving));
            // (In a language of long words, with less at their sides.)
            let over = all.iter().map(|d| d.2 + gap).sum::<f32>() - gap - (open.at.w - 2.0 * self.foot_in(open));
            let words = all.len() as f32 - 1.0;
            all.iter_mut().filter(|d| d.1).for_each(|d| d.2 -= (over.max(0.0) / words).ceil());
        } else if open.grid.as_ref().is_some_and(Grid::editing) {
            let done = crate::say("Done", "Listo");
            all.push((done, true, word.measure(done)?.0 + 2.0 * self.px(20.0), Pick::Grid(Touch::Done)));
        } else {
            // (With blocks, unless all of them are one.)
            if open.grid.as_ref().map_or(open.glass.is_none(), |grid| open.all || grid.laid.iter().all(|b| b.kind != blocks::Kind::Apps)) {
                all.push((if open.all { "\u{E72B}" } else { "\u{E71D}" }, false, door, Pick::All));
            }
            all.push(("\u{E70F}", false, door, Pick::Grid(Touch::Edit)));
            if self.chosen.start_power {
                all.push(("\u{E72E}", false, door, Pick::Power(power::Action::Lock)));
                all.push(("\u{E7E8}", false, door, Pick::Leaving));
            }
        }
        open.doors.retain(|d| d.1 == Pick::Account || grid::on_shelf(d.1));
        if let Some(old) = open.foot.take() {
            old.surface.leave()?;
            self.bin(old);
        }
        // (The light on the button that was there has nothing under it now.)
        open.glow(None, false)?;
        if all.is_empty() {
            return Ok(());
        }
        let wide = all.iter().map(|d| d.2 + gap).sum::<f32>() - gap;
        let foot = open.stand.piece(wide as u32, door as u32)?;
        let accent = self.accent(false);
        let ink = word.tinted(accent::ink(accent, accent::WORDS));
        let (left, up) = (open.at.w - self.foot_in(open) - wide, ((self.px(FOOT) + door) / 2.0).round());
        foot.put(left, up)?;
        foot.surface.paint(|dc| {
            let mut x = 0.0;
            for (what, named, w, pick) in &all {
                let at = Shape { x, y: 0.0, w: *w, h: door, r: self.round(DOOR / 2.0) };
                // (The end of the edition is what there is to press.)
                let main = *pick == Pick::Grid(Touch::Done);
                if *named {
                    fill(dc, at, if main { accent } else { RAISED })?;
                }
                let text = if main { &ink } else if *named { &word } else { &self.glyph };
                let (tw, th) = text.measure(what)?;
                text.draw(dc, what, x + ((w - tw) / 2.0).round(), ((door - th) / 2.0).round(), f32::MAX)?;
                open.doors.push((Shape { x: left + x, y: -up, ..at }, *pick));
                x += w + gap;
            }
            Ok(())
        })?;
        foot.surface.enter_after(60, self.px(if open.leaving { 12.0 } else { -12.0 }), 0.0)?;
        open.foot = Some(foot);
        Ok(())
    }

    /// The left of the foot: who the user is, once it is known. A button too. Or not, if it isn't wanted.
    /// (While its blocks are arranged, how that is done is there; and the ways of leaving take all of the foot.)
    pub(super) fn sign_foot(&mut self, open: &mut Open, start: &Start) -> Result<()> {
        if !self.chosen.start_user || open.arranging() || open.leaving {
            let Some(who) = open.who.take() else { return Ok(()) };
            who.surface.leave()?;
            self.bin(who);
            open.doors.retain(|d| d.1 != Pick::Account);
            return if open.hot == Some(Pick::Account) { open.glow(None, false) } else { Ok(()) };
        }
        if open.who.is_some() || start.user.is_empty() {
            return Ok(());
        }
        let ((gw, gh), (nw, nh)) = (self.glyph.measure("\u{E77B}")?, self.face.measure(&start.user)?);
        let (high, name) = (self.px(DOOR), nw.min((open.at.w - self.px(LEAVING)).clamp(self.px(SIGNED.0), self.px(SIGNED.1))));
        let who = open.stand.piece((self.px(NAME) + name) as u32, high as u32)?;
        let up = ((self.px(FOOT) + high) / 2.0).round();
        who.put(self.px(EDGE), up)?;
        let first = open.doors.iter().take_while(|d| grid::on_shelf(d.1)).count();
        open.doors.insert(first, (Shape { x: self.px(EDGE), y: -up, w: self.px(NAME) + name + self.px(PAD), h: high, r: self.round(DOOR / 2.0) }, Pick::Account));
        who.surface.paint(|dc| {
            self.glyph.draw(dc, "\u{E77B}", self.px(PAD) + ((self.px(ICON) - gw) / 2.0).round(), ((high - gh) / 2.0).round(), f32::MAX)?;
            self.face.draw(dc, &start.user, self.px(NAME), ((high - nh) / 2.0).round(), name)
        })?;
        who.surface.enter(0.0, 0.0)?;
        open.who = Some(who);
        Ok(())
    }
}
