//! The card of what is playing.
use super::*;

/// A drop of glass of that colour, lit from above: its rim catches the light on top and loses it at the foot, and a gleam lies
/// across its upper half. `line`: how thick the rim is.
// ponytail: painted, not a lens as the bar's liquid glass: there is nothing behind it but its card to bend.
pub(super) fn drop_of_glass(dc: &Context, at: Shape, tint: Color, line: f32) -> Result<()> {
    let to = |other: Color, much: f32| {
        let part = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * much).round() as u8;
        Color { A: tint.A, R: part(tint.R, other.R), G: part(tint.G, other.G), B: part(tint.B, other.B) }
    };
    let (black, white) = (Color { A: 255, R: 0, G: 0, B: 0 }, |a: u8| Color { A: a, ..WHITE });
    lumbak_compose::shaded(dc, at, &[(0.0, to(WHITE, 0.6)), (0.45, to(WHITE, 0.12)), (1.0, to(black, 0.3))])?;
    let body = Shape { x: at.x + line, y: at.y + line, w: at.w - 2.0 * line, h: at.h - 2.0 * line, r: (at.r - line).max(0.0) };
    lumbak_compose::shaded(dc, body, &[(0.0, to(WHITE, 0.16)), (0.5, tint), (1.0, to(black, 0.14))])?;
    let gleam = Shape { x: at.x + at.w * 0.16, y: at.y + line * 2.0, w: at.w * 0.68, h: at.h * 0.42, r: at.r };
    lumbak_compose::shaded(dc, gleam, &[(0.0, white(84)), (1.0, white(0))])?;
    // (And the light that gathers at its foot, having gone through.)
    let foot = Shape { x: at.x + at.w * 0.2, y: at.y + at.h * 0.56, w: at.w * 0.6, h: at.h * 0.4, r: 0.0 };
    lumbak_compose::ball(dc, foot, (0.5, 0.85), &[(0.0, white(46)), (1.0, white(0))])
}

impl Bar {
    /// What is beside the cover on a card so wide: from its left, and how wide.
    pub(in crate::bar) fn song_beside(&self, inner: f32) -> (f32, f32) {
        let (px, covers) = (|v: f32| self.px(v), inner >= self.px(COVERS));
        let x = px(AIR) + if covers { px(COVER) + px(BESIDE) } else { 0.0 };
        (x, inner - px(if covers { BESIDE } else { AIR }) - x)
    }

    /// What is on the card of what is playing, on its `face` (`sources.rs`). Where it is too narrow for all, without the cover.
    pub(in crate::bar) fn song_face(&self, painter: &Painter, home: &Home, icons: &mut Icons, (edge, y, inner): (f32, f32, f32), told: &mut Told, on: &Piece) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let soft = self.soft();
        let (face, dim, glyph, accent) = (&self.face, &self.dim, &self.glyph, self.accent(false));
        let covers = inner >= px(COVERS);
        let sign = |dc: &Context, x: f32, y: f32, what: &str| sign(dc, glyph, scale, x, y, what);
        // What is playing: its cover or what stands for it, and beside it its name, how far along it is, and its buttons.
        let Some(track) = home.track else { return Ok(()) };
        let icon = if home.cover.is_none() { icons.get(&track.app, px(APP) as u32) } else { None };
        let (side, art) = (px(COVER), Art::of(&track.app, home.cover, icon.is_some()));
        if covers {
            told.show_on(on, Key::Cover(art.clone()), (edge + px(AIR), y + px(AIR)), (side, side), String::new(), &mut |dc, _| {
                art.paint(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: px(12.0) * soft }, icon, px(APP), &Text::glyphs(painter, px(34.0), Color { A: 190, ..WHITE })?)
            })?;
        }
        let (x, long) = self.song_beside(inner);
        let (x, dots) = (edge + x, self.dots_room(home));
        // (Where the cover is the app's icon already, it isn't said twice.)
        let mark = match art {
            // (And with several it is what tells them apart.)
            Art::Picture(_) if covers || dots > 0.0 => icons.get(&track.app, px(SMALL) as u32),
            _ => None,
        };
        let ((_, th), room) = (face.measure(&track.title)?, long - if mark.is_some() { px(SMALL + 10.0) } else { 0.0 });
        let song = (px(LINE) - px(REACH) / 2.0 - px(AIR)).max(1.0);
        told.show_on(on, Key::Song(track.title.clone(), track.artist.clone()), (x, y + px(AIR)), (long, song), format!("{room} {dots}"), &mut |dc, _| {
            // (With no artist, the name in the middle of the room of both.)
            let top = if track.artist.is_empty() { ((song - th) / 2.0).round() } else { 0.0 };
            face.draw(dc, &track.title, 0.0, top, room)?;
            dim.draw(dc, &track.artist, 0.0, th, long - dots)
        })?;
        if let Some(icon) = mark {
            told.show_on(on, Key::Mark(track.app.clone()), (x + long - px(SMALL), y + px(AIR) + ((th - px(SMALL)) / 2.0).round()), (px(SMALL), px(SMALL)), String::new(), &mut |dc, _| image(dc, icon, 0.0, 0.0, px(SMALL)))?;
        }
        if let Some(played) = &home.played {
            let (length, middle) = (figures(played.length), px(REACH) / 2.0);
            let (lw, lh) = dim.measure(&length)?;
            told.show_on(on, Key::Length(length.clone()), (x + long - lw, y + px(LINE) + px(TIMES)), (lw, lh), String::new(), &mut |dc, _| dim.draw(dc, &length, 0.0, 0.0, f32::MAX))?;
            // (What moves on it is on it: `Along`.)
            told.show_on(on, Key::Along, (x, y + px(LINE) - middle), (long, middle + px(TIMES) + lh), played.seeks.to_string(), &mut |_, spots| {
                if played.seeks {
                    spots.push((Shape { x: 0.0, y: 0.0, w: long, h: px(REACH), r: 0.0 }, Spot::Seek));
                }
                Ok(())
            })?;
        }
        // The buttons, in the middle: between the two times, or of all there is under the name.
        let (key, step) = (px(KEY), px(KEY) + px(APART));
        let at = (x + ((long - key - 2.0 * step) / 2.0).round(), y + px(if home.played.is_some() { KEYS.0 } else { KEYS.1 }));
        told.show_on(on, Key::Keys(accent), at, (key + 2.0 * step, key), String::new(), &mut |dc, spots| {
            drop_of_glass(dc, Shape { x: step, y: 0.0, w: key, h: key, r: key / 2.0 * soft }, accent, px(1.0))?;
            spots.push((Shape { x: step, y: 0.0, w: key, h: key, r: key / 2.0 * soft }, Spot::Play));
            spots.push((sign(dc, 0.0, px(1.0), "\u{E892}")?, Spot::Previous));
            spots.push((sign(dc, 2.0 * step, px(1.0), "\u{E893}")?, Spot::Next));
            Ok(())
        })?;
        let ink = &glyph.tinted(accent::ink(accent, accent::SIGNS));
        told.show_on(on, Key::Sign(track.playing, accent), (at.0 + step, at.1), (key, key), String::new(), &mut |dc, _| self::sign(dc, ink, scale, 0.0, px(1.0), if track.playing { "\u{E769}" } else { "\u{E768}" }).map(|_| ()))?;
        // And after them its app's own. They stay where they are: it is in what they leave free.
        // ponytail: not where the length needs that room (an hour or more), nor in a block that narrow. The big player has it always.
        if let Some((own, liked)) = home.own.and_then(|own| Some((own, own.like?))) {
            let length = home.played.map_or(Ok(0.0), |played| dim.measure(&figures(played.length)).map(|size| size.0))?;
            let (left, box_of) = (at.0 + 3.0 * step, Shape { x: 0.0, y: px(1.0), w: key, h: px(32.0), r: px(16.0) });
            if left + key - px(8.0) + length <= x + long {
                told.show_on(on, Key::Own(liked, own.on), (left, at.1), (key, key), String::new(), &mut |dc, spots| {
                    spots.push((box_of, Spot::Own));
                    peek_controls::heart(dc, glyph, (liked, own.on), box_of)
                })?;
            }
        }
        Ok(())
    }

    /// What moves on the line of what is playing goes on it. (Held, it stays with the pointer.) `opening`: nobody sees it yet.
    pub(in crate::bar) fn moves(&self, painter: &Painter, home: &Home, parts: &mut [Part], opening: bool) -> Result<()> {
        let (scale, dim) = (self.screen.scale, &self.dim);
        let soft = self.soft();
        if let Some(played) = home.played {
            for part in parts.iter_mut().filter(|p| p.key == Key::Along) {
                match &mut part.along {
                    Some(along) if along.is(&played) && !opening => {}
                    Some(along) => along.follow(played, !opening)?,
                    None => {
                        let along = part.along.insert(Along::new(painter, &part.piece.surface, scale, soft == 0.0, dim, self.lit(false), played)?);
                        along.follow(played, false)?;
                    }
                }
            }
        }
        Ok(())
    }
}
