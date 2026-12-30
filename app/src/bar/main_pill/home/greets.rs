//! The head of the panel: who it greets and the day, or how loud the sound is; and the time across from them.
use super::*;

/// Where the volume's line and number go on their piece: the line's start and length, its middle, and half of how high the number is.
pub(super) struct Volume {
    level: u8,
    from: f32,
    long: f32,
    middle: f32,
    half: f32,
}

impl Bar {
    pub(super) fn greets(&self, home: &Home, y: f32, told: &mut Told) -> Result<Option<Volume>> {
        let px = |v: f32| self.px(v);
        let (edge, wide) = (px(EDGE), px(WIDE));
        let inner = wide - 2.0 * edge;
        let (face, dim, title, big, glyph) = (&self.face, &self.dim, &self.title, &self.big, &self.glyph);
        let (tw, th) = big.measure(home.time)?;
        told.show(Key::Head, (0.0, y), (wide, px(HEAD)), home.time.to_string(), &mut |dc, _| {
            big.draw(dc, home.time, wide - edge - tw, edge - px(4.0), f32::MAX)?;
            fill(dc, Shape { x: edge, y: edge + th + px(8.0), w: inner, h: 1.0, r: 0.0 }, Color { A: 23, ..WHITE })
        })?;
        let (room, high) = (inner - tw - px(16.0), edge + th + px(7.0));
        if let Some((level, muted)) = home.volume {
            // The volume is said here as the pill says it closed: its sign, a line and the number.
            let level = if muted { 0 } else { level };
            let mut one = [0; 4];
            let what = &*status::sound_glyph(&status::Sound { volume: level as f32 / 100.0, muted }).encode_utf8(&mut one);
            let ((gw, sh), (fw, fh), gap) = (glyph.measure(what)?, face.measure("100%")?, px(12.0));
            let (line, mid) = ((room - gw - 2.0 * gap - fw).min(px(150.0)), edge + (th / 2.0).round() - px(4.0));
            told.show(Key::Loud, (edge, y), (room, high), format!("{what}{room}"), &mut |dc, _| glyph.draw(dc, what, 0.0, mid - (sh / 2.0).round(), f32::MAX))?;
            return Ok(Some(Volume { level, from: gw + gap, long: line, middle: mid, half: (fh / 2.0).round() }));
        }
        told.show(Key::Greets, (edge, y), (room, high), format!("{}\n{}\n{room}", home.greeting, home.date), &mut |dc, _| {
            let (_, gh) = title.measure(home.greeting)?;
            title.draw(dc, home.greeting, 0.0, edge, room)?;
            dim.draw(dc, home.date, 0.0, edge + gh + px(4.0), room)
        })?;
        Ok(None)
    }

    /// The volume's line goes to where it is now, softly if it was seen elsewhere.
    pub(super) fn volume_is(&self, painter: &Painter, Volume { level, from: x, long: line, middle: mid, half }: Volume, parts: &mut [Part], opening: bool) -> Result<()> {
        let px = |v: f32| self.px(v);
        for part in parts.iter_mut().filter(|p| p.key == Key::Loud) {
            // (Painted again, as for another sign, its line is as long as before: the time is as wide.)
            let (seen, loud) = match &mut part.loud {
                Some(loud) => (!opening, loud),
                none => {
                    let rail = Rail::new(painter, line, px(6.0), px(3.0), self.soft() == 0.0, [self.lit(false), Color { A: 46, ..WHITE }.into(), self.lit(false)])?;
                    rail.place(x, mid)?;
                    let figures = Digits::new(painter, &self.face, "0123456789%", 4)?;
                    figures.place(x + line + px(12.0), mid - half)?;
                    let all = part.piece.surface.visual().Children()?;
                    all.InsertAtTop(rail.visual())?;
                    all.InsertAtTop(figures.visual())?;
                    (false, none.insert(Loud { rail, figures }))
                }
            };
            loud.rail.go(level as f32 / 100.0, None, seen)?;
            loud.figures.show(&format!("{level}%"))?;
        }
        Ok(())
    }
}
