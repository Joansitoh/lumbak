//! What the player says, from its top: the way back, the names of the song, the keys, how loud its app is, and the last row.
use super::*;

impl Bar {
    pub(super) fn player_dim(&self) -> Text {
        self.dim.tinted(Color { A: 200, ..WHITE })
    }

    /// A sign that isn't the main thing.
    fn player_faint(&self) -> Text {
        self.glyph.tinted(Color { A: 150, ..WHITE })
    }

    pub(super) fn player_corners(&self, told: &mut Told, sings: bool) -> Result<()> {
        let px = |v: f32| self.px(v);
        let (wide, soft, sign) = (px(WIDE), self.soft(), &self.glyph);
        // (Free there is no panel to go back to: from its cover it closes. The other takes it off its bar, or back.)
        let free = self.floats();
        let shuts = free && !sings;
        let (back, pin) = (if shuts { ("\u{E711}", Spot::Shut) } else { ("\u{E76B}", Spot::Back) }, if free { "\u{E77A}" } else { "\u{E718}" });
        for (what, x, (says, spot), lit) in [(What::Back(shuts), px(BACK.0), back, false), (What::Pin(free), wide - px(BACK.0 + BACK.1), (pin, Spot::Pin), free)] {
            told.show(Key::Big(what), (x, px(BACK.0)), (px(BACK.1), px(BACK.1)), String::new(), &mut |dc, spots| {
                let at = Shape { x: 0.0, y: 0.0, w: px(BACK.1), h: px(BACK.1), r: px(BACK.1 / 2.0) * soft };
                fill(dc, at, Color { A: 96, R: 0, G: 0, B: 0 })?;
                if lit {
                    fill(dc, at, Color { A: 52, ..WHITE })?;
                }
                spots.push((at, spot));
                mark(dc, sign, at, says)
            })?;
        }
        Ok(())
    }

    pub(super) fn player_names(&self, told: &mut Told, home: &Home, sings: bool, high: f32) -> Result<()> {
        let px = |v: f32| self.px(v);
        let (edge, side, names) = (px(EDGE), px(LITTLE.0), high - px(NAMES));
        let inner = px(WIDE) - 2.0 * edge;
        let (title, dim) = (&self.title, &self.player_dim());
        let nothing = crate::say("Nothing is playing", "No suena nada");
        let (name, artist) = home.track.map_or((nothing, ""), |t| (&t.title, &t.artist));
        let ((tw, th), (aw, ah)) = (title.measure(name)?, dim.measure(artist)?);
        // (Beside the little cover there is less room: that is something else to paint only if they need more.)
        let beside = inner - side - px(SIDE);
        let (at, room) = if sings { ((edge + side + px(SIDE), (px(HEAD) + (side - th - ah) / 2.0).round()), beside) } else { ((edge, names), inner) };
        let cut = sings && tw.max(aw) > beside;
        told.show(Key::Big(What::Names(name.into(), artist.into())), at, (inner, th + ah), cut.to_string(), &mut |dc, _| {
            title.draw(dc, name, 0.0, 0.0, room)?;
            dim.draw(dc, artist, 0.0, th, room)
        })
    }

    /// Playing it, the ones beside it, and its app's own key.
    pub(super) fn player_keys(&self, painter: &Painter, told: &mut Told, home: &Home, now: &Now, playing: bool, high: f32) -> Result<()> {
        let px = |v: f32| self.px(v);
        let (wide, soft, accent) = (px(WIDE), self.soft(), self.accent(false));
        let middle = high - px(KEYS);
        let key = &Text::glyphs(painter, px(20.0), WHITE)?;
        // (Of a button that can't be pressed now.)
        let gone = &key.tinted(Color { A: 70, ..WHITE });
        let round = |x: f32, side: f32| Shape { x, y: 0.0, w: side, h: side, r: side / 2.0 * soft };
        let (play, step, small) = (px(PLAY), px(BESIDE), px(SIGN));
        let left = ((wide - play) / 2.0).round();
        told.show(Key::Big(What::Beside(now.previous, now.next)), (left + play / 2.0 - step - small / 2.0, middle - small / 2.0), (2.0 * step + small, small), String::new(), &mut |dc, spots| {
            for (x, can, what, spot) in [(0.0, now.previous, "\u{E892}", Spot::Previous), (2.0 * step, now.next, "\u{E893}", Spot::Next)] {
                mark(dc, if can { key } else { gone }, round(x, small), what)?;
                if can {
                    spots.push((round(x, small), spot));
                }
            }
            Ok(())
        })?;
        told.show(Key::Big(What::Drop(accent)), (left, middle - play / 2.0), (play, play), String::new(), &mut |dc, spots| {
            spots.push((round(0.0, play), Spot::Play));
            drop_of_glass(dc, round(0.0, play), accent, px(1.0))
        })?;
        let ink = &key.tinted(accent::ink(accent, accent::SIGNS));
        told.show(Key::Big(What::Sign(playing, accent)), (left, middle - play / 2.0), (play, play), String::new(), &mut |dc, _| mark(dc, ink, round(0.0, play), if playing { "\u{E769}" } else { "\u{E768}" }))?;
        if let Some((own, liked)) = home.own.and_then(|own| Some((own, own.like?))) {
            told.show(Key::Big(What::Own(liked, own.on)), (left + play / 2.0 + px(OWN) - small / 2.0, middle - small / 2.0), (small, small), String::new(), &mut |dc, spots| {
                spots.push((round(0.0, small), Spot::Own));
                peek_controls::heart(dc, key, (liked, own.on), round(0.0, small))
            })?;
        }
        Ok(())
    }

    /// How loud its app is: from hardly to all there is.
    pub(super) fn player_sound(&self, told: &mut Told, (id, muted): (isize, bool), high: f32) -> Result<()> {
        let px = |v: f32| self.px(v);
        let (edge, soft, faint) = (px(EDGE), self.soft(), &self.player_faint());
        let (inner, box_w, reach) = (px(WIDE) - 2.0 * edge, px(ENDS), px(REACH));
        told.show(Key::Big(What::Sound(id)), (edge, high - px(SOUND) - reach / 2.0), (inner, reach), muted.to_string(), &mut |dc, spots| {
            let ends = [0.0, inner - box_w].map(|x| Shape { x, y: 0.0, w: box_w, h: reach, r: reach / 2.0 * soft });
            mark(dc, faint, Shape { w: px(18.0), ..ends[0] }, if muted { "\u{E74F}" } else { "\u{E993}" })?;
            mark(dc, faint, Shape { x: inner - px(18.0), w: px(18.0), ..ends[1] }, "\u{E995}")?;
            spots.push((Shape { x: -px(6.0), ..ends[0] }, Spot::Hush(id)));
            spots.push((Shape { x: box_w, y: 0.0, w: inner - 2.0 * box_w, h: reach, r: 0.0 }, Spot::App(id)));
            Ok(())
        })
    }

    /// Its line, where it is now.
    pub(super) fn player_loud(&mut self, painter: &Painter, player: &mut Player, sound: Option<(isize, f32, bool)>, parts: &[home::Part]) -> Result<()> {
        let (inner, box_w, reach) = (self.px(WIDE) - 2.0 * self.px(EDGE), self.px(ENDS), self.px(REACH));
        match (sound, parts.iter().find(|p| matches!(p.key, Key::Big(What::Sound(_))))) {
            (Some((_, level, muted)), Some(part)) => {
                let level = if muted { 0.0 } else { level };
                if part.new {
                    let rail = Rail::new(painter, inner - 2.0 * box_w, self.px(4.0), self.px(KNOB), false, [WHITE.into(), Color { A: 46, ..WHITE }.into(), WHITE.into()])?;
                    rail.place(box_w, reach / 2.0)?;
                    rail.go(level, None, false)?;
                    part.piece.surface.visual().Children()?.InsertAtTop(rail.visual())?;
                    if let Some(last) = player.loud.replace((rail, level)) {
                        self.bin(last);
                    }
                } else if let Some((rail, is)) = player.loud.as_mut().filter(|(_, is)| *is != level) {
                    *is = level;
                    rail.go(level, None, true)?;
                }
            }
            _ => player.loud.take().into_iter().for_each(|last| self.bin(last)),
        }
        Ok(())
    }

    /// The last row: as many as there are, as far from each other as from the sides.
    pub(super) fn player_row(&self, told: &mut Told, home: &Home, now: &Now, sings: bool, high: f32) -> Result<()> {
        let px = |v: f32| self.px(v);
        let (edge, soft, faint) = (px(EDGE), self.soft(), &self.player_faint());
        let inner = px(WIDE) - 2.0 * edge;
        let on = |on: bool| if on { Color { A: 52, ..WHITE } } else { Color::default() };
        let row: Vec<(What, &str, Spot, bool)> = [
            now.shuffle.map(|on| (What::Shuffle(on), "\u{E8B1}", Spot::Shuffle, on)),
            home.track.map(|_| (What::Lyrics(sings), "\u{ED1E}", Spot::Lyrics, sings)),
            Some((What::Outputs, "\u{E7F5}", Spot::Outputs, false)),
            now.repeat.map(|how| (What::Repeat(how), if how == Repeat::One { "\u{E8ED}" } else { "\u{E8EE}" }, Spot::Repeat, how != Repeat::Off)),
        ]
        .into_iter()
        .flatten()
        .collect();
        let step = (inner - px(SIGN)) / (row.len() as f32 - 1.0).max(1.0);
        let start = if row.len() == 1 { edge + step / 2.0 } else { edge };
        for (n, (what, sign, spot, lit)) in row.into_iter().enumerate() {
            let at = Shape { x: 0.0, y: 0.0, w: px(SIGN), h: px(SIGN), r: px(SIGN / 2.0) * soft };
            told.show(Key::Big(what), ((start + step * n as f32).round(), high - px(ROW) - px(SIGN / 2.0)), (at.w, at.h), String::new(), &mut |dc, spots| {
                fill(dc, at, on(lit))?;
                spots.push((at, spot));
                mark(dc, if lit { &self.glyph } else { faint }, at, sign)
            })?;
        }
        Ok(())
    }

    /// The cover, and the colour all is on.
    pub(super) fn player_cover(&mut self, painter: &Painter, player: &mut Player, now: &Now, home: &Home, icons: &mut Icons) -> Result<()> {
        let px = |v: f32| self.px(v);
        let wide = px(WIDE);
        let (app, picture) = (home.track.map_or("", |t| &t.app), now.cover.as_ref().or(home.cover));
        let icon = if picture.is_none() { icons.get(app, px(APP) as u32) } else { None };
        let art = Art::of(app, picture, icon.is_some());
        if player.art.as_ref().is_none_or(|(was, ..)| *was != art) {
            let surface = Surface::new(painter, wide as u32, wide as u32)?;
            let all = Shape { x: 0.0, y: 0.0, w: wide, h: wide, r: 0.0 };
            surface.paint(|dc| art.paint(dc, all, icon, px(APP), &Text::glyphs(painter, px(72.0), Color { A: 150, ..WHITE })?))?;
            surface.fills()?;
            player.slot.hold(surface.visual())?;
            let little = Surface::new(painter, px(LITTLE.0) as u32, px(LITTLE.0) as u32)?;
            let all = Shape { x: 0.0, y: 0.0, w: px(LITTLE.0), h: px(LITTLE.0), r: 0.0 };
            little.paint(|dc| art.paint(dc, all, icon, px(LITTLE.0 * 0.6), &Text::glyphs(painter, px(24.0), Color { A: 150, ..WHITE })?))?;
            little.fills()?;
            little.visual().SetOpacity(if player.verses.is_some() { 1.0 } else { 0.0 })?;
            surface.visual().Children()?.InsertAtTop(little.visual())?;
            let shade = shade(home.cover.or(picture).map(|p| &**p).or(icon));
            if player.shade != shade {
                player.shade = shade;
                player.ground.tint(shade)?;
                player.melt.tint(shade)?;
                player.verses.iter().try_for_each(|verses| verses.tint(shade))?;
                self.tint_afloat(shade)?;
            }
            if let Some((_, last, small)) = player.art.replace((art, surface, little)) {
                player.art.iter().try_for_each(|(_, new, _)| new.cross(&last, 260))?;
                self.bin((last, small));
            }
        }
        Ok(())
    }
}
