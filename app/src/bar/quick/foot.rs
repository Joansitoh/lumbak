//! The foot of the quick settings: the battery, the pencil, lumbak's settings, locking, and (asked for) the ways of leaving. While
//! the tiles are edited, the way to the themes and the end of it.
use super::lay::Layout;
use super::*;

impl Layout<'_> {
    pub(super) fn foot(&mut self, y: f32) -> Result<()> {
        if self.editing {
            self.foot_editing(y)
        } else if self.loose && !self.q.leaving {
            self.foot_loose(y)
        } else if self.q.leaving {
            self.foot_leaving(y)
        } else {
            self.foot_usual(y)
        }
    }

    /// A button with a glyph.
    fn button(&mut self, key: Key, x: f32, y: f32, what: &str, spot: Spot) -> Result<()> {
        let at = Shape { x, y, w: self.px(34.0), h: self.px(32.0), r: self.px(16.0) };
        self.laying.spots.push((at, spot));
        self.laying.piece(key, at, |dc| sign(dc, &self.style.glyph, self.bar.screen.scale, 0.0, 0.0, what).map(drop)).map(drop)
    }

    /// Where the last button goes.
    fn right(&self) -> f32 {
        self.px(EDGE) + self.inner() - self.px(34.0)
    }

    /// The dot on the way to the settings, while a new version waits.
    fn gear_dot(&mut self) -> Result<()> {
        let at = Shape { x: self.px(22.0), y: self.px(4.0), w: self.px(8.0), h: self.px(8.0), r: self.px(4.0) };
        let Some(gear) = self.laying.parts.iter_mut().find(|part| part.key == Key::Gear) else { return Ok(()) };
        if !matches!(gear.inside, Inside::Dot(_)) {
            let dot = Plate::new(self.painter, at, self.style.accent)?.hidden()?;
            gear.piece.surface.visual().Children()?.InsertAtTop(dot.visual())?;
            gear.inside = Inside::Dot(dot);
        }
        if let Inside::Dot(dot) = &gear.inside { dot.show(if self.offer.is_some() { 1.0 } else { 0.0 }, 260) } else { Ok(()) }
    }

    fn foot_editing(&mut self, y: f32) -> Result<()> {
        let (style, soft, scale) = (self.style.clone(), self.soft, self.bar.screen.scale);
        let px = |v: f32| (v * scale).round();
        let (face, dim, glyph) = (&style.name, &style.state, &style.glyph);
        let (edge, inner) = (px(EDGE), self.inner());
        let done = crate::say("Done", "Listo");
        let end = face.measure(done)?.0 + px(26.0);
        // (In the accent, as in the Start menu: it is what there is to press.)
        let at = Shape { x: edge + inner - end, y, w: end, h: px(FOOT), r: px(FOOT / 2.0) };
        self.laying.spots.push((at, Spot::Edit(false)));
        self.laying.piece(Key::Done, at, |dc| {
            let (ink, (tw, th)) = (face.tinted(style.on), face.measure(done)?);
            fill(dc, Shape { x: 0.0, y: 0.0, r: at.r * soft, ..at }, style.shade)?;
            ink.draw(dc, done, ((end - tw) / 2.0).round(), ((at.h - th) / 2.0).round(), f32::MAX)
        })?;
        // (The looks of other systems are as those have them.)
        if self.bar.flat() || style.theme.loose {
            return Ok(());
        }
        let ((what, name), chosen) = (told(Tile::Theme), &style.theme.name[crate::lang::spanish() as usize]);
        let ((gw, gh), (nw, nh), (cw, ch)) = (glyph.measure(what)?, face.measure(name)?, dim.measure(chosen)?);
        let from = px(12.0) + gw + px(8.0) + nw + px(7.0);
        let at = Shape { x: edge, y, w: (from + cw + px(14.0)).min(inner - end - px(GAP)), h: px(FOOT), r: px(FOOT / 2.0) };
        self.laying.spots.push((at, Spot::View(Tile::Theme)));
        self.laying.piece(Key::Theme(chosen.clone()), at, |dc| {
            let middle = |h: f32| ((at.h - h) / 2.0).round();
            fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
            glyph.draw(dc, what, px(12.0), middle(gh), f32::MAX)?;
            face.draw(dc, name, px(20.0) + gw, middle(nh), nw + 1.0)?;
            dim.draw(dc, chosen, from, middle(ch), at.w - from - px(12.0))
        }).map(drop)
    }

    /// (As macOS has it: the way to change it all in the middle. The settings and leaving are at its sides.)
    fn foot_loose(&mut self, y: f32) -> Result<()> {
        let (wide, high, side, air) = (self.px(WIDE), self.px(FOOT), self.px(34.0), self.px(LOOSE));
        let round = self.px(FOOT / 2.0) * self.soft;
        if self.edits {
            let what = crate::say("Edit controls", "Editar controles");
            let (w, h) = self.style.name.measure(what)?;
            let long = w.ceil() + 2.0 * self.px(18.0);
            let at = Shape { x: ((wide - long) / 2.0).round(), y, w: long, h: high, r: round };
            self.bar.slab(self.painter, &mut self.laying, loose::FEET + 1, at)?;
            self.laying.spots.push((at, Spot::Edit(true)));
            self.laying.piece(Key::Pencil, at, |dc| self.style.name.draw(dc, what, ((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round(), f32::MAX))?;
        }
        let ends = [(Key::Gear, "\u{E713}", Spot::Settings, air), (Key::Power, "\u{E7E8}", Spot::Leaving, wide - air - side)];
        for (n, (key, what, spot, x)) in ends.into_iter().enumerate() {
            self.bar.slab(self.painter, &mut self.laying, loose::FEET + 2 + n, Shape { x, y, w: side, h: high, r: round })?;
            self.button(key, x, y, what, spot)?;
        }
        self.gear_dot()
    }

    fn foot_leaving(&mut self, y: f32) -> Result<()> {
        if self.loose {
            let air = self.px(LOOSE);
            let at = Shape { x: air, y, w: self.px(WIDE) - 2.0 * air, h: self.px(FOOT), r: self.px(FOOT / 2.0) * self.soft };
            self.bar.slab(self.painter, &mut self.laying, loose::FEET + 1, at)?;
        }
        let mut x = self.px(EDGE);
        for (i, way) in [crate::say("Sleep", "Suspender"), crate::say("Restart", "Reiniciar"), crate::say("Shut down", "Apagar")].into_iter().enumerate() {
            // A word in a raised pill.
            let at = Shape { x, y, w: self.style.name.measure(way)?.0 + self.px(26.0), h: self.px(32.0), r: self.px(16.0) };
            self.laying.spots.push((at, Spot::Leave(i)));
            self.laying.piece(Key::Way(i), at, |dc| chip(dc, &self.style.name, self.bar.screen.scale, self.soft, 0.0, 0.0, way).map(drop))?;
            x += at.w + self.px(8.0);
        }
        self.button(Key::Cancel, self.right(), y, "\u{E711}", Spot::Leaving)
    }

    fn foot_usual(&mut self, y: f32) -> Result<()> {
        let mut from = self.px(EDGE);
        if let Some(battery) = self.q.battery {
            from = self.battery(&battery, y)? + self.px(2.0);
        }
        let mut buttons = vec![(Key::Gear, "\u{E713}", Spot::Settings), (Key::Lock, "\u{E72E}", Spot::Lock), (Key::Power, "\u{E7E8}", Spot::Leaving)];
        if self.edits {
            buttons.insert(0, (Key::Pencil, "\u{E70F}", Spot::Edit(true)));
        }
        let first = self.right() - (buttons.len() - 1) as f32 * self.px(38.0);
        if self.edits {
            self.add_more(from, first - self.px(4.0) - from, y)?;
        }
        for (n, (key, what, spot)) in buttons.into_iter().enumerate() {
            self.button(key, first + n as f32 * self.px(38.0), y, what, spot)?;
        }
        self.gear_dot()
    }

    /// The battery and how full it is. Where it ends.
    fn battery(&mut self, battery: &Battery, y: f32) -> Result<f32> {
        let (dim, glyph) = (&self.style.state, &self.style.glyph);
        let (what, left, mut buffer) = (status::battery_glyph(battery), format!("{}%", battery.percent), [0; 4]);
        let sign = &*what.encode_utf8(&mut buffer);
        let ((gw, gh), (w, h)) = (glyph.measure(sign)?, dim.measure(&left)?);
        let (pad, after) = (self.px(10.0), self.px(18.0));
        let at = Shape { x: self.px(EDGE) - self.px(6.0), y, w: pad + gw + self.px(8.0) + w + pad, h: self.px(FOOT), r: self.px(16.0) * self.soft };
        self.laying.spots.extend(Tile::Saver.page().map(|page| (at, Spot::Go(page))));
        self.laying.piece(Key::Battery(what, battery.percent), at, |dc| {
            glyph.draw(dc, sign, pad, ((at.h - gh) / 2.0).round(), f32::MAX)?;
            dim.draw(dc, &left, after + gw, ((at.h - h) / 2.0).round(), f32::MAX)
        })?;
        Ok(at.x + at.w)
    }

    /// (Always, while there is any: nobody guesses from a pencil that there is a calendar, or their mail.)
    fn add_more(&mut self, from: f32, room: f32, y: f32) -> Result<()> {
        let chosen = &self.bar.chosen;
        // (lumbak's own before those Windows has too.)
        let (ours, theirs): (Vec<_>, Vec<_>) = self.q.state.spare(&chosen.quick_sections, &chosen.quick_wide, &chosen.quick_small).into_iter().partition(|tile| tile.is_ours());
        let fresh: Vec<&str> = ours.into_iter().chain(theirs).take(3).map(|tile| told(tile).0).collect();
        if fresh.is_empty() {
            return Ok(());
        }
        let (face, glyph, shade) = (&self.style.name, &self.style.glyph, self.style.shade);
        let (words, step, pad, air) = (crate::say("Add more", "Añadir más"), self.px(23.0), self.px(12.0), self.px(2.0));
        let ((tw, th), signs) = (face.measure(words)?, step * fresh.len() as f32);
        let says = 2.0 * pad + signs + air + tw <= room;
        let at = Shape { x: from, y, w: 2.0 * pad + signs + if says { air + tw } else { self.px(-5.0) }, h: self.px(FOOT), r: self.px(FOOT / 2.0) * self.soft };
        if at.w > room {
            return Ok(());
        }
        self.laying.spots.push((at, Spot::Edit(true)));
        self.laying.piece(Key::More(fresh.concat(), says), at, |dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, ..at }, Color { A: 64, ..shade })?;
            for (n, sign) in fresh.iter().enumerate() {
                glyph.draw(dc, sign, pad + step * n as f32, ((at.h - glyph.measure(sign)?.1) / 2.0).round(), f32::MAX)?;
            }
            if says { face.draw(dc, words, pad + signs + air, ((at.h - th) / 2.0).round(), f32::MAX)?; }
            Ok(())
        }).map(drop)
    }
}
