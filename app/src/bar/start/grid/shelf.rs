//! What stands over the foot while the blocks are arranged: those there are to add or the ready-made arrangements, and what can be
//! undone.
use super::*;
use std::any::Any;

/// The shelf while it is told what it has: what its parts go by, and what comes of them.
struct Shelf<'a> {
    stand: &'a Stand,
    edge: f32,
    wide: f32,
    /// A side of the menu is in the hand: what there is goes with it at once.
    held: bool,
    swing: Swing,
    /// From how far aside what is new comes.
    way: f32,
    /// How far up from the menu's foot the words over it are, and what it has.
    over: f32,
    top: f32,
    doors: Vec<(Shape, Pick)>,
    gone: Vec<Box<dyn Any>>,
}

impl Shelf<'_> {
    fn place(&self, piece: &Piece, x: f32, up: f32) -> Result<()> {
        if self.held { piece.hold(x, up) } else { piece.go(x, up, self.swing) }
    }
}

impl Bar {
    /// The shelf has the blocks there are to add, a row of them in pages, those that stay each in its place; or the ready-made
    /// arrangements, with the one there is in the middle. Over it, the two words for that. (`painter`: for what wasn't there.)
    pub(super) fn shelve(&mut self, painter: Option<&Painter>, open: &mut Open) -> Result<()> {
        let Some(grid) = &mut open.grid else { return Ok(()) };
        let (wide, held) = (self.wide(grid.laid.columns), grid.held().is_some());
        let Some(mut edit) = grid.edit.take() else { return Ok(()) };
        let swing = open.glass.as_ref().unwrap_or(self.glass_of(Panel::Home)).swing();
        open.doors.retain(|d| !on_shelf(d.1));
        let (edge, way, top) = (open.edge, self.px(28.0) * std::mem::take(&mut edit.way), self.px(TABS + UNDER));
        edit.shelf = self.px(OVER + REST) + top + self.px(if edit.templates { SHELF.high } else { NAMED });
        let over = self.px(FOOT) + edit.shelf - self.px(OVER);
        // (They come before the foot's, for Tab as for the eye.)
        let doors = vec![(Shape { x: edge, y: edge - open.at.h, w: self.px(FIELD), h: self.px(FIELD), r: open.room.round }, Pick::Grid(Touch::Back))];
        let mut shelf = Shelf { stand: &open.stand, edge, wide, held, swing, way, over, top: over - top, doors, gone: Vec::new() };

        self.shelf_words(painter, &mut shelf, &mut edit)?;
        // The blocks: as many as there is room for in a row, each by the one before.
        let adds: Vec<Kind> = if edit.templates { Vec::new() } else { Kind::ALL.iter().map(|k| k.0).filter(|kind| !grid.has(*kind)).collect() };
        let across = (((wide - self.px(BOX)) / (self.px(CELL_WIDE) + self.px(NEXT))).floor() + 1.0).max(1.0) as usize;
        let pages = adds.len().div_ceil(across);
        edit.page = edit.page.min(pages.saturating_sub(1));
        self.shelf_dots(painter, &mut shelf, &mut edit, pages)?;
        self.shelf_nothing(&mut shelf, &mut edit, adds.is_empty())?;
        let page = edit.page * across;
        self.shelf_adds(painter, &mut shelf, &mut edit, adds.into_iter().skip(page).take(across))?;
        self.shelf_styles(painter, &mut shelf, &mut edit)?;
        let (foot, at) = open.foot.as_ref().map_or((0.0, edge + wide), |foot| (foot.surface.size().0 as f32, foot.goes_across()));
        let long = self.shelf_undo(&mut shelf, &mut edit, at)?;
        // (The light goes over what has just come.)
        let all = open.stand.visual().Children()?;
        all.Remove(open.glow.visual())?;
        all.InsertAtTop(open.glow.visual())?;
        open.doors.splice(0..0, std::mem::take(&mut shelf.doors));
        self.shelf_hint(&mut shelf, &mut edit, wide - foot - long - 2.0 * self.px(PAD))?;
        let gone = shelf.gone;
        grid.edit = Some(edit);
        if !gone.is_empty() {
            self.bin(gone);
        }
        // (The light may be on one that is elsewhere now.)
        open.glow(None, false)
    }

    /// How wide the sign before a word is with its air, and the air at the word's sides.
    fn signed(&self) -> (f32, f32) {
        (self.px(24.0), self.px(ASIDES))
    }

    /// The two words over it: as wide as the longest needs, on one ground, with the light under the one there is.
    fn shelf_words(&self, painter: Option<&Painter>, shelf: &mut Shelf, edit: &mut Edit) -> Result<()> {
        let two = [(false, "\u{E710}", crate::say("Add", "Añadir")), (true, "\u{ECA5}", crate::say("Templates", "Plantillas"))];
        let ((sign, air), high) = (self.signed(), self.px(TABS));
        let word = two.iter().try_fold(0.0f32, |w, one| self.dim.measure(one.2).map(|size| w.max(size.0)))?.ceil() + sign + 2.0 * air;
        let tab = |on: bool| Shape { x: if on { word } else { 0.0 }, y: 0.0, w: word, h: high, r: self.round(TABS / 2.0) };
        let lit = |on: bool| { let (at, by) = (tab(on), self.px(3.0)); Shape { x: at.x + by, y: by, w: at.w - 2.0 * by, h: at.h - 2.0 * by, r: (at.r - by).max(0.0) } };
        match (&edit.tabs, painter) {
            (Some((tabs, light)), _) => {
                shelf.place(tabs, shelf.edge, shelf.over)?;
                light.go(lit(edit.templates))?;
            }
            (None, Some(painter)) => {
                let tabs = shelf.stand.piece(2 * word as u32, high as u32)?;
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
                tabs.put(shelf.edge, shelf.over)?;
                tabs.surface.enter_after(140, 0.0, self.px(8.0))?;
                edit.tabs = Some((tabs, light));
            }
            _ => {}
        }
        shelf.doors.extend(two.map(|(on, ..)| (Shape { x: shelf.edge + tab(on).x, y: -shelf.over, ..tab(on) }, Pick::Grid(Touch::Templates(on)))));
        Ok(())
    }

    /// The dots of the blocks' pages, if there are more than one.
    fn shelf_dots(&self, painter: Option<&Painter>, shelf: &mut Shelf, edit: &mut Edit, pages: usize) -> Result<()> {
        let (apart, dot) = (self.px(DOTS.0), self.px(DOTS.1));
        let of = |n: usize, w: f32| Shape { x: apart * n as f32 + ((apart - w) / 2.0).round(), y: ((apart - dot) / 2.0).round(), w, h: dot, r: dot / 2.0 };
        let right = |many: usize| (shelf.edge + shelf.wide - apart * many as f32, shelf.over - ((self.px(TABS) - apart) / 2.0).round());
        if let Some(old) = edit.dots.take_if(|dots| pages < 2 || dots.0 != pages) {
            old.1.surface.leave()?;
            shelf.gone.push(Box::new(old));
        }
        match (&edit.dots, painter) {
            (Some((_, dots, light)), _) => {
                shelf.place(dots, right(pages).0, right(pages).1)?;
                light.go(of(edit.page, 2.0 * dot))?;
            }
            (None, Some(painter)) if pages > 1 => {
                let dots = shelf.stand.piece((apart * pages as f32) as u32, apart as u32)?;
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
            shelf.doors.extend((0..pages).map(|n| (Shape { x: right(pages).0 + apart * n as f32, y: -right(pages).1, w: apart, h: apart, r: apart / 2.0 }, Pick::Grid(Touch::Page(n)))));
        }
        Ok(())
    }

    /// That everything is in the menu, if there is nothing to add (`none`).
    fn shelf_nothing(&self, shelf: &mut Shelf, edit: &mut Edit, none: bool) -> Result<()> {
        let nothing = none && !edit.templates;
        if let Some(old) = edit.none.take_if(|_| !nothing) {
            old.surface.exit(-shelf.way, 0.0)?;
            shelf.gone.push(Box::new(old));
        }
        if nothing {
            let what = crate::say("Everything is in the menu", "Ya está todo en el menú");
            let (w, h) = self.dim.measure(what)?;
            let (x, up) = (shelf.edge + ((shelf.wide - w) / 2.0).round(), shelf.top - ((self.px(NAMED) - h) / 2.0).round());
            match &edit.none {
                Some(none) => shelf.place(none, x, up)?,
                None => {
                    let none = shelf.stand.piece(w.ceil() as u32 + 1, h.ceil() as u32)?;
                    none.surface.paint(|dc| self.dim.draw(dc, what, 0.0, 0.0, f32::MAX).map(|_| ()))?;
                    none.put(x, up)?;
                    none.surface.enter_after(120, shelf.way, 0.0)?;
                    edit.none = Some(none);
                }
            }
        }
        Ok(())
    }

    /// The blocks there are to add, of the page there is.
    fn shelf_adds(&self, painter: Option<&Painter>, shelf: &mut Shelf, edit: &mut Edit, adds: impl Iterator<Item = Kind>) -> Result<()> {
        let (side, least) = (self.px(BOX), self.px(CELL_WIDE));
        let from = least + self.px(NEXT);
        let (mut old, mut pen) = (std::mem::take(&mut edit.cells), None);
        let aside = ((least - side) / 2.0).round();
        for (n, kind) in adds.enumerate() {
            let at = Shape { x: shelf.edge + (n as f32 * from).round(), y: -shelf.top, w: side, h: side, r: self.round(14.0) };
            shelf.doors.push((at, Pick::Grid(Touch::Add(kind))));
            if let Some(i) = old.iter().position(|one| one.0 == kind) {
                let one = old.swap_remove(i);
                shelf.place(&one.1, at.x - aside, shelf.top)?;
                edit.cells.push(one);
                continue;
            }
            let Some(painter) = painter else { continue };
            let sign = match &pen {
                Some(sign) => sign,
                None => pen.insert(Text::glyphs(painter, self.px(24.0), Color { A: 230, ..WHITE })?),
            };
            let (piece, (glyph, name)) = (shelf.stand.piece(least as u32, self.px(NAMED) as u32)?, told(kind));
            piece.surface.paint(|dc| {
                let ((gw, gh), (nw, _)) = (sign.measure(glyph)?, self.dim.measure(name)?);
                fill(dc, Shape { x: aside, y: 0.0, ..at }, RAISED)?;
                sign.draw(dc, glyph, ((least - gw) / 2.0).round(), ((side - gh) / 2.0).round(), f32::MAX)?;
                let plus = self.quick.cross().tinted(Color { A: 150, ..WHITE });
                plus.draw(dc, "\u{E710}", aside + side - self.px(17.0), self.px(7.0), f32::MAX)?;
                self.dim.draw(dc, name, ((least - nw) / 2.0).round().max(0.0), side + self.px(5.0), least).map(|_| ())
            })?;
            piece.put(at.x - aside, shelf.top)?;
            piece.surface.enter_after(if shelf.way == 0.0 { 140 } else { 60 }, shelf.way, if shelf.way == 0.0 { self.px(8.0) } else { 0.0 })?;
            edit.cells.push((kind, piece));
        }
        for one in old {
            if shelf.way == 0.0 { one.1.surface.leave()? } else { one.1.surface.exit(-shelf.way, 0.0)? }
            shelf.gone.push(Box::new(one));
        }
        Ok(())
    }

    /// The arrangements; or they go.
    fn shelf_styles(&self, painter: Option<&Painter>, shelf: &mut Shelf, edit: &mut Edit) -> Result<()> {
        if !edit.templates {
            let Some(card) = edit.shows.card() else { return Ok(()) };
            card.surface.exit(-shelf.way, 0.0)?;
            shelf.gone.push(Box::new(std::mem::take(&mut edit.shows)));
            edit.all.clear();
            return Ok(());
        }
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
            Some(Touch::Mine) => pictures::plan(dc, &own.at(own.columns), at, self.screen.scale),
            Some(Touch::Style(Some(style))) => pictures::plan(dc, &style.laid(), at, self.screen.scale),
            _ => pictures::plan(dc, &edit.first.at(blocks::COLUMNS), at, self.screen.scale),
        };
        let words = match edit.all[edit.at] {
            Touch::Style(style) => [styled(style), pictures::styled_about(style, false)],
            _ => [crate::say("Mine", "El mío"), pictures::styled_about(None, true)],
        };
        let told = Told { sizes: &SHELF, wide: shelf.wide, swing: (!shelf.held).then_some(shelf.swing), all: &keys, now: edit.at, words, anew: !first && edit.painted != painted, paint: &drawn };
        let spots = self.tell_carousel(painter, shelf.stand, &mut edit.shows, &told, &mut shelf.gone)?;
        edit.painted = painted;
        if let Some(card) = edit.shows.card() {
            if first {
                card.put(shelf.edge, shelf.top)?;
                card.surface.enter_after(60, shelf.way, 0.0)?;
            } else {
                shelf.place(card, shelf.edge, shelf.top)?;
            }
        }
        shelf.doors.extend(spots.into_iter().filter_map(|(at, on)| {
            let touch = match on {
                On::Turn(right) => Touch::Turn(right),
                On::Picture(n) if n == edit.at => return None,
                On::Picture(n) | On::Dot(n) => Touch::Look(n),
            };
            Some((Shape { x: shelf.edge + at.x, y: at.y - shelf.top, ..at }, Pick::Grid(touch)))
        }));
        Ok(())
    }

    /// To undo, beside the foot's button, which is `at` that, while there is something to. How long it is.
    fn shelf_undo(&self, shelf: &mut Shelf, edit: &mut Edit, at: f32) -> Result<f32> {
        let (what, high) = (crate::say("Undo", "Deshacer"), self.px(DOOR));
        let (sign, air) = self.signed();
        let long = (self.dim.measure(what)?.0 + sign + 2.0 * air).ceil();
        let (x, up) = (at - self.px(4.0) - long, ((self.px(FOOT) + high) / 2.0).round());
        if let Some(old) = edit.undo.take_if(|_| edit.steps.len() < 2) {
            old.surface.exit(self.px(12.0), 0.0)?;
            shelf.gone.push(Box::new(old));
        }
        if edit.steps.len() > 1 {
            let at = Shape { x: 0.0, y: 0.0, w: long, h: high, r: self.round(DOOR / 2.0) };
            match &edit.undo {
                Some(undo) => shelf.place(undo, x, up)?,
                None => {
                    let (undo, pen) = (shelf.stand.piece(long as u32, high as u32)?, self.dim.tinted(WHITE));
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
            shelf.doors.push((Shape { x, y: -up, ..at }, Pick::Grid(Touch::Undo)));
        }
        Ok(long)
    }

    /// How they are arranged is said beside the foot's words, in one line or in two; or not at all, if it would be cut.
    fn shelf_hint(&self, shelf: &mut Shelf, edit: &mut Edit, room: f32) -> Result<()> {
        let parts = [crate::say::<&'static str>("Drag a block to move it", "Arrastra un bloque para moverlo"), crate::say("or its corner to resize it", "o su esquina para cambiar su tamaño")];
        let fits = |text: &str| self.dim.measure(text).map(|(w, _)| w <= room);
        let lines = match parts.join(", ") {
            all if fits(&all)? => vec![all],
            _ if fits(parts[0])? && fits(parts[1])? => parts.map(String::from).into(),
            _ => Vec::new(),
        };
        if edit.hint.as_ref().map_or(!lines.is_empty(), |hint| hint.0 != lines) {
            if let Some((_, old)) = edit.hint.take() {
                old.surface.leave()?;
                shelf.gone.push(Box::new(old));
            }
            if !lines.is_empty() {
                let sizes = lines.iter().map(|line| self.dim.measure(line)).collect::<Result<Vec<_>>>()?;
                let (w, h) = sizes.iter().fold((0.0, 0.0), |all: (f32, f32), one| (all.0.max(one.0.ceil()), all.1 + one.1.ceil()));
                let piece = shelf.stand.piece(w as u32, h as u32)?;
                piece.surface.paint(|dc| lines.iter().zip(&sizes).try_fold(0.0, |y, (line, size)| self.dim.draw(dc, line, 0.0, y, f32::MAX).map(|_| y + size.1.ceil())).map(|_| ()))?;
                piece.put(shelf.edge, ((self.px(FOOT) + h) / 2.0).round())?;
                piece.surface.enter(0.0, 0.0)?;
                edit.hint = Some((lines, piece));
            }
        }
        Ok(())
    }
}

/// Those of the shelf and the way back over the blocks, among the menu's buttons.
pub(in crate::bar::start) fn on_shelf(pick: Pick) -> bool {
    matches!(pick, Pick::Grid(Touch::Add(_) | Touch::Turn(_) | Touch::Look(_) | Touch::Back | Touch::Templates(_) | Touch::Page(_) | Touch::Undo))
}
