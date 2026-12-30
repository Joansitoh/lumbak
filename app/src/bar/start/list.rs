//! What is on the list of lumbak's own menu, painted as it comes near: the pins, the apps, what is found, and their icons.
use super::*;

impl Bar {
    /// The list says what goes with what is typed. `anew`: nothing in it is what it was, not even the
    /// things that are called the same.
    pub(super) fn fill(&mut self, painter: &Painter, start: &mut Start, open: &mut Open, anew: bool) -> Result<()> {
        let begun = Instant::now();
        let (list, was) = (open.list(), open.page.list);
        if list != was {
            self.reframe(open, list)?; // (as many rows as there is room for)
        }
        // (The blocks give their place to a list, and are there again after it.)
        if let Some(mut grid) = open.grid.take() {
            if anew {
                self.fill_grid(painter, start, &mut grid, true)?;
            }
            match (was, list) {
                (List::Blocks, List::Blocks) => {}
                (List::Blocks, _) => leave(grid.roll.visual())?,
                (_, List::Blocks) => arrive(grid.roll.visual())?,
                _ => {}
            }
            open.grid = Some(grid);
        }
        let (places, long) = open.places(start);
        let searched = begun.elapsed();

        if anew || list != open.page.list {
            // Another list: it comes in as the one there leaves.
            let new = page(painter, &open.view, list, &open.room)?;
            let old = std::mem::replace(&mut open.page, new);
            leave(old.roll.visual())?;
            self.bin(old);
            arrive(open.page.roll.visual())?;
            (open.page.places, open.page.long) = (places, long);
        } else {
            // The same list with other things in it: those that stay go to their place.
            let page = &mut open.page;
            (page.places, page.long) = (places, long);
            self.start_settle(&page.places, &mut page.things)?;
        }
        if list != List::Found {
            self.shut_side(open)?;
        } else if anew {
            open.side_stale();
        }
        let painted = self.stock(painter, start, open, open.page.roll.to(), !anew)?;
        let page = &mut open.page;
        if list == List::Found {
            page.choose(page.places.iter().position(Place::can_be_chosen))?;
        }
        if list == List::Found {
            start.searched(open.field.text(), searched, painted, begun);
        }
        Ok(())
    }

    /// Everything that shows of the list, or will while it rolls from `was`, is on it; and what is far
    /// from there isn't. How many were painted. `seen`: they come in, for they appear in a list that is
    /// being looked at.
    pub(super) fn stock(&mut self, painter: &Painter, start: &mut Start, open: &mut Open, was: f32, seen: bool) -> Result<usize> {
        if open.grid.is_none() || open.page.list != List::Blocks {
            open.view.fades(&open.page.roll, open.page.long, open.room.high, self.px(SOFT))?;
        }
        self.stock_in(painter, start, &mut open.page, open.room.high, was, seen)
    }

    /// The same of a list of which so much shows.
    pub(super) fn stock_in(&self, painter: &Painter, start: &mut Start, page: &mut Page, high: f32, was: f32, seen: bool) -> Result<usize> {
        let near = passing(&page.places, &mut page.things, &page.roll, high, was);
        let (seen, searching) = ((seen && was == page.roll.to()).then(|| (0.0, self.px(8.0))), page.list == List::Found);
        let painted = stocked(&mut page.things, &page.roll, near, seen, |place| {
            let mut thing = self.thing(painter, start, place, searching)?;
            self.dress(painter, start, &mut thing, false).map(|()| thing)
        })?;
        start.icons.fetch(start.tell[1]);
        Ok(painted)
    }

    /// What goes in that place, with its words painted; its icon is another matter ([`Bar::dress`]).
    pub(super) fn thing(&self, painter: &Painter, start: &Start, place: &Place, searching: bool) -> Result<Thing> {
        let at = place.at;
        let made = |wide: f32| -> Result<Thing> {
            let face = Surface::new(painter, wide.min(at.w) as u32, at.h as u32)?;
            face.place(at.x, at.y)?;
            Ok(Thing::new(place.key, at, face))
        };
        let middle = |th: f32| ((at.h - th) / 2.0).round();
        let words = |what: &str| -> Result<Thing> {
            let (tw, th) = self.dim.measure(what)?;
            let thing = made(self.px(PAD) + tw)?;
            thing.face.paint(|dc| self.dim.draw(dc, what, self.px(PAD), middle(th), at.w))?;
            Ok(thing)
        };
        let alone = |what: &str| -> Result<Thing> {
            let (tw, th) = self.dim.measure(what)?;
            let thing = made(at.w)?;
            thing.face.paint(|dc| self.dim.draw(dc, what, ((at.w - tw) / 2.0).round(), middle(th), at.w))?;
            Ok(thing)
        };
        // (On an open folder's card they are bigger.)
        let side = if let Key::In(_) = place.key { self.card_side() } else { self.tile_side(at.h) };
        let tile = |name: &str| -> Result<Thing> {
            let (text, inset) = (self.dim.tinted(WHITE), self.px(6.0));
            let thing = made(at.w)?;
            let tw = text.measure(name)?.0.min(at.w - 2.0 * inset);
            thing.face.paint(|dc| text.draw(dc, name, ((at.w - tw) / 2.0).round(), self.px(12.0) + side + self.px(8.0), at.w - 2.0 * inset))?;
            Ok(thing)
        };
        // (`more` is dimmed after its name, if there is any.)
        let row = |name: &str, more: &str| -> Result<Thing> {
            let x = self.px(NAME);
            let ((nw, nh), (kw, kh)) = (self.face.measure(name)?, self.dim.measure(more)?);
            // (It gives way to the name, but not all the way.)
            let kw = kw.min((at.w - x - self.px(10.0 + PAD) - nw).max((at.w - x) * 0.3));
            let after = if more.is_empty() { 0.0 } else { self.px(10.0) + kw };
            let room = nw.min(at.w - x - after - self.px(PAD));
            let thing = made(x + room + after)?;
            thing.face.paint(|dc| {
                self.face.draw(dc, name, x, middle(nh), room)?;
                if more.is_empty() { Ok(()) } else { self.dim.draw(dc, more, x + room + self.px(10.0), middle(kh), kw) }
            })?;
            Ok(thing)
        };
        match place.key {
            Key::Pinned => words(crate::say("Pinned", "Ancladas")),
            Key::Used => words(crate::say("Most used", "Más usadas")),
            Key::All => words(crate::say("All apps", "Todas las aplicaciones")),
            Key::Nothing => alone(crate::say("Nothing with that name", "No hay nada con ese nombre")),
            Key::Reading => alone(start.waiting()),
            Key::Letter(_) | Key::Often(_) | Key::Folder(_) | Key::Kept(..) => words(""),
            Key::In(i) => {
                let says = tile(&start.folding.inside[i].1)?.face;
                says.place(0.0, 0.0)?;
                self.kept(painter, place, says)
            }
            Key::Block(kind) => words(grid::named(kind)),
            Key::NoFiles => words(crate::say("No recent files", "No hay archivos recientes")),
            Key::Shelf(shelf, more) => self.pad_shelf(painter, start, place, (shelf, more)),
            Key::Pin(i) => tile(&start.pins[i].1),
            Key::Near(kind, i) => {
                let near = &start.near.of(kind)[i];
                if at.h > self.px(ROW) { tile(&near.name) } else { row(&near.name, &near.says(at.w, self.screen.scale)) }
            }
            Key::Thing(i) if at.h > self.px(ROW) => tile(&start.entry(i).name),
            Key::Thing(i) => row(&start.entry(i).name, if searching { start.tag(i, crate::say("Settings", "Ajustes")) } else { "" }),
        }
    }

    /// Its icon goes on it, if it has been read: a setting's is its sign, and an app with none has its
    /// initial. `late`: it was already looked at, so it comes in.
    pub(super) fn dress(&self, painter: &Painter, start: &mut Start, thing: &mut Thing, late: bool) -> Result<()> {
        if self.dress_folder(painter, start, thing, late)? {
            return Ok(());
        }
        let (side, x, y) = match thing.key {
            Key::In(_) if !self.ten_look() => (self.card_side(), ((thing.at.w - self.card_side()) / 2.0).round(), self.px(12.0)),
            Key::Pin(_) | Key::In(_) | Key::Near(..) | Key::Thing(_) if thing.at.h > self.px(ROW) => {
                let side = self.tile_side(thing.at.h);
                (side, ((thing.at.w - side) / 2.0).round(), self.px(12.0))
            }
            _ => (self.px(ICON), self.px(PAD), ((thing.at.h - self.px(ICON)) / 2.0).round()),
        };
        if thing.icon.is_some() {
            return Ok(());
        }
        let Some(icon) = self.icon_of(painter, start, thing.key, side)? else { return Ok(()) };
        icon.place(x, y)?;
        if late {
            icon.enter(0.0, 0.0)?;
        }
        thing.face.visual().Children()?.InsertAtTop(icon.visual())?;
        thing.icon = Some(icon);
        Ok(())
    }

    /// How big the icon is in a cell so high.
    pub(super) fn tile_side(&self, high: f32) -> f32 {
        if self.is_dock() && high > self.px(ROW) { self.pad_icon(high) } else { self.px(TILE) }
    }

    /// The icon of what is in that place, so big, painted; none if it has none or hasn't been read.
    pub(super) fn icon_of(&self, painter: &Painter, start: &mut Start, key: Key, side: f32) -> Result<Option<Surface>> {
        let (app, name, sign) = match key {
            Key::Pin(_) | Key::In(_) => {
                let Some((app, name)) = start.pin(key).cloned() else { return Ok(None) };
                (app, name, None)
            }
            Key::Thing(i) | Key::Often(i) => {
                let e = start.entry(i);
                (found::pictured(e), e.name.to_string(), e.page().then_some(e.sign.unwrap_or('\u{E713}')))
            }
            Key::Near(kind, i) => {
                let near = &start.near.of(kind)[i];
                (near.icon.clone(), near.name.clone(), None)
            }
            _ => return Ok(None),
        };
        // (With the look of the bar's, if the user wants them alike. What is no app has its own.)
        let worn = self.chosen.icons_in_start && !matches!(key, Key::Near(..));
        if sign.is_none() && start.icons.ask(&app, side as u32, worn).is_none() && start.icons.waits(&app, side as u32, worn) {
            return Ok(None);
        }
        let picture_of = if sign.is_some() { None } else { start.icons.ask(&app, side as u32, worn) };
        let icon = Surface::new(painter, side as u32, side as u32)?;
        // (Windows 7's are on white.)
        let ink = if self.aero() { Color { A: 255, R: 0x3A, G: 0x5A, B: 0x80 } } else { WHITE };
        icon.paint(|dc| {
            let written = |text: &Text, what: &str| -> Result<()> {
                let (w, h) = text.measure(what)?;
                text.draw(dc, what, ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX)
            };
            match (picture_of, sign) {
                (Some(p), _) => {
                    // Never scaled up: an app with only small art is shown at its size, centred.
                    let (w, h) = ((p.w as f32).min(side), (p.h as f32).min(side));
                    picture(dc, &p.bgra, (p.w, p.h), (((side - w) / 2.0).round(), ((side - h) / 2.0).round()), (w, h))
                }
                (None, Some(sign)) => {
                    if self.is_dock() {
                        self.pad_plate(dc, side)?;
                    }
                    written(&if self.is_dock() { Text::glyphs(painter, (side * 0.52).round(), ink)? } else { self.glyph.tinted(ink) }, sign.encode_utf8(&mut [0; 4]))
                }
                (None, None) => {
                    fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: if self.ten_look() { 0.0 } else { (side * 0.29).round() } }, Color { A: 60, ..ink })?;
                    written(&if side > self.px(TILE) { &self.big } else { &self.letter }.tinted(ink), &name.chars().find(|c| c.is_alphanumeric()).unwrap_or('?').to_uppercase().to_string())
                }
            }
        })?;
        Ok(Some(icon))
    }
}

/// A list with nothing in it yet.
pub(super) fn page(painter: &Painter, view: &View, list: List, room: &Room) -> Result<Page> {
    let light = Plate::new(painter, room.line(Key::Nothing, 0.0, room.row).at, LIGHT)?;
    light.visual().SetOpacity(0.0)?;
    let roll = view.roll()?;
    roll.hold(light.visual())?;
    Ok(Page { list, places: Vec::new(), long: 0.0, chosen: None, things: Vec::new(), light, roll })
}

/// What starts the one chosen, if one is.
pub(super) fn chosen(open: &Open, start: &Start) -> Option<Ask> {
    let key = match open.grid() {
        Some(grid) => grid.picked()?.key,
        None => open.page.places[open.page.chosen?].key,
    };
    match key {
        Key::Pin(_) => start.starts(key),
        Key::Thing(i) => Some(start.opens(i)),
        Key::Near(kind, i) => Some(Ask::File(start.near.of(kind).get(i)?.path.clone())),
        _ => None,
    }
}
