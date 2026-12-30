//! What stands over the foot while the blocks are arranged: those there are to add or the ready-made arrangements, and what can be
//! undone.
use super::*;

impl Bar {
    /// The shelf has the blocks there are to add, a row of them in pages, those that stay each in its place; or the ready-made
    /// arrangements, with the one there is in the middle. Over it, the two words for that. (`painter`: for what wasn't there.)
    pub(super) fn shelve(&mut self, painter: Option<&Painter>, open: &mut Open) -> Result<()> {
        let (edge, scale) = (open.edge, self.screen.scale);
        let Some(grid) = &mut open.grid else { return Ok(()) };
        let (wide, held) = (self.wide(grid.laid.columns), grid.held().is_some());
        let Some(mut edit) = grid.edit.take() else { return Ok(()) };
        let mut gone: Vec<Box<dyn std::any::Any>> = Vec::new();
        let swing = open.glass.as_ref().unwrap_or(self.glass_of(Panel::Home)).swing();
        let place = |piece: &Piece, x: f32, up: f32| if held { piece.hold(x, up) } else { piece.go(x, up, swing) };
        open.doors.retain(|d| !on_shelf(d.1));
        // (They come before the foot's, for Tab as for the eye.)
        let mut doors = vec![(Shape { x: edge, y: edge - open.at.h, w: self.px(FIELD), h: self.px(FIELD), r: open.room.round }, Pick::Grid(Touch::Back))];

        let say = crate::say::<&'static str>;
        let (way, top) = (self.px(28.0) * std::mem::take(&mut edit.way), self.px(TABS + UNDER));
        edit.shelf = self.px(OVER + REST) + top + self.px(if edit.templates { SHELF.high } else { NAMED });
        let over = self.px(FOOT) + edit.shelf - self.px(OVER);
        let top = over - top;

        // The two words: as wide as the longest needs, on one ground, with the light under the one there is.
        let two = [(false, "\u{E710}", say("Add", "Añadir")), (true, "\u{ECA5}", say("Templates", "Plantillas"))];
        let (sign, air, high) = (self.px(24.0), self.px(ASIDES), self.px(TABS));
        let word = two.iter().try_fold(0.0f32, |w, one| self.dim.measure(one.2).map(|size| w.max(size.0)))?.ceil() + sign + 2.0 * air;
        let tab = |on: bool| Shape { x: if on { word } else { 0.0 }, y: 0.0, w: word, h: high, r: self.round(TABS / 2.0) };
        let lit = |on: bool| { let (at, by) = (tab(on), self.px(3.0)); Shape { x: at.x + by, y: by, w: at.w - 2.0 * by, h: at.h - 2.0 * by, r: (at.r - by).max(0.0) } };
        match (&edit.tabs, painter) {
            (Some((tabs, light)), _) => {
                place(tabs, edge, over)?;
                light.go(lit(edit.templates))?;
            }
            (None, Some(painter)) => {
                let tabs = open.stand.piece(2 * word as u32, high as u32)?;
                let pen = self.dim.tinted(WHITE);
                tabs.surface.paint(|dc| {
                    fill(dc, Shape { w: 2.0 * word, ..tab(false) }, RAISED)?;
                    two.iter().try_for_each(|(on, glyph, name)| {
                        let (at, (gw, gh), (_, nh)) = (tab(*on), self.glyph.measure(glyph)?, pen.measure(name)?);
                        self.glyph.draw(dc, glyph, at.x + air + ((self.px(16.0) - gw) / 2.0).round(), ((high - gh) / 2.0).round(), f32::MAX)?;
                        pen.draw(dc, name, at.x + air + sign, ((high - nh) / 2.0).round(), f32::MAX).map(|_| ())
                    })
                })?;
                let light = Plate::new(painter, lit(edit.templates), Color { A: 38, ..WHITE })?;
                tabs.surface.visual().Children()?.InsertAtBottom(light.visual())?;
                tabs.put(edge, over)?;
                tabs.surface.enter_after(140, 0.0, self.px(8.0))?;
                edit.tabs = Some((tabs, light));
            }
            _ => {}
        }
        doors.extend(two.map(|(on, ..)| (Shape { x: edge + tab(on).x, y: -over, ..tab(on) }, Pick::Grid(Touch::Templates(on)))));

        // The blocks: as many as there is room for in a row, each by the one before.
        let adds: Vec<Kind> = if edit.templates { Vec::new() } else { Kind::ALL.iter().map(|k| k.0).filter(|kind| !grid.has(*kind)).collect() };
        let (side, least) = (self.px(BOX), self.px(CELL_WIDE));
        let across = (((wide - side) / (least + self.px(NEXT))).floor() + 1.0).max(1.0);
        let (from, pages) = (least + self.px(NEXT), adds.len().div_ceil(across as usize));
        edit.page = edit.page.min(pages.saturating_sub(1));
        let (apart, dot) = (self.px(DOTS.0), self.px(DOTS.1));
        let of = |n: usize, w: f32| Shape { x: apart * n as f32 + ((apart - w) / 2.0).round(), y: ((apart - dot) / 2.0).round(), w, h: dot, r: dot / 2.0 };
        let right = |many: usize| (edge + wide - apart * many as f32, over - ((high - apart) / 2.0).round());
        if let Some(old) = edit.dots.take_if(|dots| pages < 2 || dots.0 != pages) {
            old.1.surface.leave()?;
            gone.push(Box::new(old));
        }
        match (&edit.dots, painter) {
            (Some((_, dots, light)), _) => {
                place(dots, right(pages).0, right(pages).1)?;
                light.go(of(edit.page, 2.0 * dot))?;
            }
            (None, Some(painter)) if pages > 1 => {
                let dots = open.stand.piece((apart * pages as f32) as u32, apart as u32)?;
                dots.surface.paint(|dc| (0..pages).try_for_each(|n| fill(dc, of(n, dot), Color { A: 70, ..WHITE })))?;
                let light = Plate::new(painter, of(edit.page, 2.0 * dot), Color { A: 230, ..WHITE })?;
                dots.surface.visual().Children()?.InsertAtTop(light.visual())?;
                dots.put(right(pages).0, right(pages).1)?;
                dots.surface.enter(0.0, 0.0)?;
                edit.dots = Some((pages, dots, light));
            }
            _ => {}
        }
        if pages > 1 {
            doors.extend((0..pages).map(|n| (Shape { x: right(pages).0 + apart * n as f32, y: -right(pages).1, w: apart, h: apart, r: apart / 2.0 }, Pick::Grid(Touch::Page(n)))));
        }
        let nothing = adds.is_empty() && !edit.templates;
        if let Some(old) = edit.none.take_if(|_| !nothing) {
            old.surface.exit(-way, 0.0)?;
            gone.push(Box::new(old));
        }
        if nothing {
            let what = say("Everything is in the menu", "Ya está todo en el menú");
            let (w, h) = self.dim.measure(what)?;
            let (x, up) = (edge + ((wide - w) / 2.0).round(), top - ((self.px(NAMED) - h) / 2.0).round());
            match &edit.none {
                Some(none) => place(none, x, up)?,
                None => {
                    let none = open.stand.piece(w.ceil() as u32 + 1, h.ceil() as u32)?;
                    none.surface.paint(|dc| self.dim.draw(dc, what, 0.0, 0.0, f32::MAX).map(|_| ()))?;
                    none.put(x, up)?;
                    none.surface.enter_after(120, way, 0.0)?;
                    edit.none = Some(none);
                }
            }
        }
        let (mut old, mut pen) = (std::mem::take(&mut edit.cells), None);
        let aside = ((least - side) / 2.0).round();
        for (n, kind) in adds.into_iter().skip(edit.page * across as usize).take(across as usize).enumerate() {
            let at = Shape { x: edge + (n as f32 * from).round(), y: -top, w: side, h: side, r: self.round(14.0) };
            doors.push((at, Pick::Grid(Touch::Add(kind))));
            if let Some(i) = old.iter().position(|one| one.0 == kind) {
                let one = old.swap_remove(i);
                place(&one.1, at.x - aside, top)?;
                edit.cells.push(one);
                continue;
            }
            let Some(painter) = painter else { continue };
            let sign = match &pen {
                Some(sign) => sign,
                None => pen.insert(Text::glyphs(painter, self.px(24.0), Color { A: 230, ..WHITE })?),
            };
            let (piece, (glyph, name)) = (open.stand.piece(least as u32, self.px(NAMED) as u32)?, told(kind));
            piece.surface.paint(|dc| {
                let ((gw, gh), (nw, _)) = (sign.measure(glyph)?, self.dim.measure(name)?);
                fill(dc, Shape { x: aside, y: 0.0, ..at }, RAISED)?;
                sign.draw(dc, glyph, ((least - gw) / 2.0).round(), ((side - gh) / 2.0).round(), f32::MAX)?;
                let plus = self.quick.cross().tinted(Color { A: 150, ..WHITE });
                plus.draw(dc, "\u{E710}", aside + side - self.px(17.0), self.px(7.0), f32::MAX)?;
                self.dim.draw(dc, name, ((least - nw) / 2.0).round().max(0.0), side + self.px(5.0), least).map(|_| ())
            })?;
            piece.put(at.x - aside, top)?;
            piece.surface.enter_after(if way == 0.0 { 140 } else { 60 }, way, if way == 0.0 { self.px(8.0) } else { 0.0 })?;
            edit.cells.push((kind, piece));
        }
        for one in old {
            if way == 0.0 { one.1.surface.leave()? } else { one.1.surface.exit(-way, 0.0)? }
            gone.push(Box::new(one));
        }

        // The arrangements.
        if edit.templates {
            let own = &self.chosen.start_own;
            // (Which one there is, as the settings would say it.)
            let there = match edit.menu.ready() {
                _ if edit.menu == edit.first => Touch::Style(None),
                None => Touch::Mine,
                style => Touch::Style(style),
            };
            let mine = (!own.is_empty()).then_some(Touch::Mine);
            edit.all = mine.into_iter().chain([None].into_iter().chain(Style::ALL.map(Some)).map(Touch::Style)).collect();
            edit.at = edit.all.iter().position(|one| *one == there).unwrap_or(0);
            let (first, painted) = (edit.shows.card().is_none(), Some(own.clone()));
            let key = |touch: Touch| if let Touch::Style(style) = touch { style.map_or(0, |style| 1 + style as usize) } else { usize::MAX };
            let keys: Vec<usize> = edit.all.iter().map(|one| key(*one)).collect();
            let drawn = |dc: &Context, of: usize, at: Shape| match edit.all.iter().find(|one| key(**one) == of) {
                Some(Touch::Mine) => pictures::plan(dc, &own.at(own.columns), at, scale),
                Some(Touch::Style(Some(style))) => pictures::plan(dc, &style.laid(), at, scale),
                _ => pictures::plan(dc, &edit.first.at(blocks::COLUMNS), at, scale),
            };
            let words = match edit.all[edit.at] {
                Touch::Style(style) => [styled(style), pictures::styled_about(style, false)],
                _ => [crate::say("Mine", "El mío"), pictures::styled_about(None, true)],
            };
            let told = Told { sizes: &SHELF, wide, swing: (!held).then_some(swing), all: &keys, now: edit.at, words, anew: !first && edit.painted != painted, paint: &drawn };
            let spots = self.tell_carousel(painter, &open.stand, &mut edit.shows, &told, &mut gone)?;
            edit.painted = painted;
            if let Some(card) = edit.shows.card() {
                if first {
                    card.put(edge, top)?;
                    card.surface.enter_after(60, way, 0.0)?;
                } else {
                    place(card, edge, top)?;
                }
            }
            doors.extend(spots.into_iter().filter_map(|(at, on)| {
                let touch = match on {
                    On::Turn(right) => Touch::Turn(right),
                    On::Picture(n) if n == edit.at => return None,
                    On::Picture(n) | On::Dot(n) => Touch::Look(n),
                };
                Some((Shape { x: edge + at.x, y: at.y - top, ..at }, Pick::Grid(touch)))
            }));
        } else if let Some(card) = edit.shows.card() {
            card.surface.exit(-way, 0.0)?;
            gone.push(Box::new(std::mem::take(&mut edit.shows)));
            edit.all.clear();
        }
        // To undo, beside the foot's button, while there is something to.
        let (foot, at) = open.foot.as_ref().map_or((0.0, edge + wide), |foot| (foot.surface.size().0 as f32, foot.goes_across()));
        let (what, high) = (say("Undo", "Deshacer"), self.px(DOOR));
        let long = (self.dim.measure(what)?.0 + sign + 2.0 * air).ceil();
        let (x, up) = (at - self.px(4.0) - long, ((self.px(FOOT) + high) / 2.0).round());
        if let Some(old) = edit.undo.take_if(|_| edit.steps.len() < 2) {
            old.surface.exit(self.px(12.0), 0.0)?;
            gone.push(Box::new(old));
        }
        if edit.steps.len() > 1 {
            let at = Shape { x: 0.0, y: 0.0, w: long, h: high, r: self.round(DOOR / 2.0) };
            match &edit.undo {
                Some(undo) => place(undo, x, up)?,
                None => {
                    let (undo, pen) = (open.stand.piece(long as u32, high as u32)?, self.dim.tinted(WHITE));
                    undo.surface.paint(|dc| {
                        let ((gw, gh), (_, nh)) = (self.glyph.measure("\u{E7A7}")?, pen.measure(what)?);
                        fill(dc, at, RAISED)?;
                        self.glyph.draw(dc, "\u{E7A7}", air + ((self.px(16.0) - gw) / 2.0).round(), ((high - gh) / 2.0).round(), f32::MAX)?;
                        pen.draw(dc, what, air + sign, ((high - nh) / 2.0).round(), f32::MAX).map(|_| ())
                    })?;
                    undo.put(x, up)?;
                    undo.surface.enter(self.px(12.0), 0.0)?;
                    edit.undo = Some(undo);
                }
            }
            doors.push((Shape { x, y: -up, ..at }, Pick::Grid(Touch::Undo)));
        }
        // (The light goes over what has just come.)
        let all = open.stand.visual().Children()?;
        all.Remove(open.glow.visual())?;
        all.InsertAtTop(open.glow.visual())?;
        open.doors.splice(0..0, doors);
        // How they are arranged is said beside the foot's words, in one line or in two; or not at all, if it would be cut.
        let parts = [say("Drag a block to move it", "Arrastra un bloque para moverlo"), say("or its corner to resize it", "o su esquina para cambiar su tamaño")];
        let room = wide - foot - long - 2.0 * self.px(PAD);
        let fits = |text: &str| self.dim.measure(text).map(|(w, _)| w <= room);
        let lines = match parts.join(", ") {
            all if fits(&all)? => vec![all],
            _ if fits(parts[0])? && fits(parts[1])? => parts.map(String::from).into(),
            _ => Vec::new(),
        };
        if edit.hint.as_ref().map_or(!lines.is_empty(), |hint| hint.0 != lines) {
            if let Some((_, old)) = edit.hint.take() {
                old.surface.leave()?;
                gone.push(Box::new(old));
            }
            if !lines.is_empty() {
                let sizes = lines.iter().map(|line| self.dim.measure(line)).collect::<Result<Vec<_>>>()?;
                let (w, h) = sizes.iter().fold((0.0, 0.0), |all: (f32, f32), one| (all.0.max(one.0.ceil()), all.1 + one.1.ceil()));
                let piece = open.stand.piece(w as u32, h as u32)?;
                piece.surface.paint(|dc| lines.iter().zip(&sizes).try_fold(0.0, |y, (line, size)| self.dim.draw(dc, line, 0.0, y, f32::MAX).map(|_| y + size.1.ceil())).map(|_| ()))?;
                piece.put(edge, ((self.px(FOOT) + h) / 2.0).round())?;
                piece.surface.enter(0.0, 0.0)?;
                edit.hint = Some((lines, piece));
            }
        }
        grid.edit = Some(edit);
        if !gone.is_empty() {
            self.bin(gone);
        }
        // (The light may be on one that is elsewhere now.)
        open.glow(None, false)
    }
}

/// Those of the shelf and the way back over the blocks, among the menu's buttons.
pub(in crate::bar::start) fn on_shelf(pick: Pick) -> bool {
    matches!(pick, Pick::Grid(Touch::Add(_) | Touch::Turn(_) | Touch::Look(_) | Touch::Back | Touch::Templates(_) | Touch::Page(_) | Touch::Undo))
}
