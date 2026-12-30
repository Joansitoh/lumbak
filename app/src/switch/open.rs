//! The switcher while it is open: each window in its seat, the one chosen, and what is said of it.
use super::*;

pub(super) struct Open {
    pub(super) list: List,
    pub(super) how: How,
    pub(super) takes: Takes,
    /// One entry for each app: they go by their names.
    pub(super) apps: bool,
    pub(super) dim: bool,
    /// It is to come out of the bar; once it shows, whether it did.
    pub(super) docked: bool,
    /// The window in front when it opened (a dialog's own), and what was in front whatever it was.
    pub(super) here: Option<isize>,
    pub(super) front: HWND,
    /// None until Alt has been held for `SHOW`.
    pub(super) view: Option<View>,
}

/// What shows. (In the order it goes.)
pub(super) struct View {
    /// The bar whose monitor it is on, by its window; and where on it.
    pub(super) on: HWND,
    pub(super) at: Shape,
    pub(super) lay: Lay,
    /// Where the pointer was when it came: it chooses nothing until it moves. Then none.
    pub(super) still: Option<(f32, f32)>,
    /// The button is down, on that window or on none.
    pub(super) pressed: Option<Option<usize>>,
    pub(super) held: Held,
    /// The windows, in that look: `held` has only what is typed and the keys then, and the glass isn't seen.
    pub(super) carousel: Option<Carousel>,
    pub(super) glass: Glass,
    /// The screen behind it, darker.
    pub(super) dim: Option<Plate>,
}

/// What the glass holds, from the bottom: the mark, the windows, and what there is of the one chosen alone
/// (`lay.told`), the last of them, over those that are leaving. All that stands on the page, which goes with the glass's
/// top; the line of keys stands on its foot.
pub(super) struct Held {
    pub(super) mark: Plate,
    pub(super) seats: Vec<Seat>,
    pub(super) told: Vec<Face>,
    /// What the last of them tells: whose, where and with what name.
    pub(super) of: Option<(isize, Cell, String)>,
    pub(super) field: Option<Field>,
    /// That nothing was found.
    pub(super) none: Option<Surface>,
    pub(super) keys: Option<(Vec<Hint>, Piece)>,
    pub(super) page: Piece,
    pub(super) stand: Stand,
    /// How wide the page is: the glass as it came. However wide it gets, they have the same middle.
    pub(super) wide: f32,
}

/// A window in its cell: its icon and title and, with the pictures, its live one.
pub(super) struct Seat {
    pub(super) window: isize,
    /// On the page.
    pub(super) cell: Cell,
    pub(super) title: String,
    pub(super) words: Surface,
    /// Its X, which closes it at a click (`point`): seen on the one chosen, which is the one under the pointer.
    pub(super) close: Surface,
    pub(super) face: Option<Face>,
    /// It shows nothing: it is the corner the others count from, and what goes from one cell to another.
    pub(super) corner: Surface,
}

impl Open {
    /// So many logical px of a corner: docked, as the bar's other panels have them (none, on a flat bar).
    pub(super) fn round(&self, v: f32, kit: &Kit) -> f32 {
        if self.docked || !kit.bar.flat() { kit.bar.round(v) } else { kit.px(v) }
    }

    /// As much of the accent as that.
    pub(super) fn accent(&self, kit: &Kit, part: u8) -> Tint {
        if self.docked { Tint::Live(kit.bar.shade(false), part) } else { accent::faint(part) }
    }

    /// The same, before the options have their say. (Round an icon more than round a picture.)
    fn big_round(&self) -> f32 {
        if self.how.mac && self.how.style == AltTab::Icons { 26.0 } else { ROUND }
    }

    /// The corners of what is under the one chosen.
    pub(super) fn corner(&self, kit: &Kit) -> f32 {
        if self.how.band { kit.px(3.0) } else { self.round(self.big_round(), kit) }
    }

    // ---- One window

    /// How much of its cell its icon and title take: all of it, or what is over its picture.
    pub(super) fn head(&self, cell: Cell, kit: &Kit) -> (u32, u32) {
        (cell.w as u32, if self.how.style == AltTab::Pictures && !self.how.mac { kit.px(switch::NAME) } else { cell.h } as u32)
    }

    /// A window's icon, and its title where the style has it.
    pub(super) fn paint(&self, words: &Surface, card: &Card, title: &str, c: Cell, kit: &mut Kit) -> Result<()> {
        if self.how.band {
            return words.paint(|_| Ok(()));
        }
        let (style, asked) = (self.how.style, kit.px(switch::icon(self.how.style, self.how.size, self.how.mac)));
        if self.badged() {
            let (at, label) = (self.frame(c, kit), kit.bar.dim.tinted(WHITE));
            let top = at.y + at.h - (asked / 2.0).round();
            let icon = kit.icons.get(&card.app, asked as u32);
            return words.paint(|dc| {
                emblem(dc, icon, &card.app, (((c.w - asked) / 2.0).round(), top), asked, &kit.bar.letter)?;
                let ((w, h), foot) = (label.measure(title)?, top + asked);
                label.draw(dc, title, ((c.w - w) / 2.0).max(at.x).round(), foot + ((c.h - foot - h) / 2.0).round(), at.w)
            });
        }
        let (side, x, y) = match style {
            AltTab::Icons => (c.w - 2.0 * kit.px(switch::AIR), kit.px(switch::AIR), kit.px(switch::AIR)),
            AltTab::List => (asked, kit.px(switch::EDGE), ((c.h - asked) / 2.0).round()),
            _ => (asked, kit.px(switch::INSET), ((kit.px(switch::NAME) - asked) / 2.0).round()),
        };
        let (gap, edge, label) = (kit.px(10.0), kit.px(switch::EDGE), kit.bar.dim.tinted(WHITE));
        // (The name ends where the X would be, chosen or not.)
        let (bx, ..) = close_box(style, c, kit.px(1.0));
        let letter = if style == AltTab::Icons { &kit.bar.big } else { &kit.bar.letter };
        let icon = kit.icons.get(&card.app, asked as u32);
        words.paint(|dc| {
            emblem(dc, icon, &card.app, (x, y), side, letter)?;
            if style == AltTab::Icons {
                return Ok(());
            }
            let (left, high) = (x + side + gap, label.measure(title)?.1);
            label.draw(dc, title, left, y + ((side - high) / 2.0).round(), (bx - edge / 2.0 - left).max(0.0))
        })
    }

    /// Each picture has its app's icon over its foot.
    fn badged(&self) -> bool {
        self.how.mac && self.how.style == AltTab::Pictures
    }

    /// Where a window's picture is in its cell.
    pub(super) fn frame(&self, c: Cell, kit: &Kit) -> Shape {
        let inset = kit.px(switch::INSET);
        let name = if self.how.band || self.badged() { inset } else { kit.px(switch::NAME) };
        let foot = if self.badged() { kit.px(switch::FOOT) } else { inset };
        Shape { x: inset, y: name, w: c.w - 2.0 * inset, h: c.h - name - foot, r: if self.how.band { 0.0 } else { self.round(PICTURE, kit) } }
    }

    pub(super) fn seat(&self, card: &Card, cell: Cell, kit: &mut Kit) -> Result<Seat> {
        let (corner, (w, h), title) = (Surface::new(kit.painter, 1, 1)?, self.head(cell, kit), self.list.title(card));
        let words = Surface::new(kit.painter, w, h)?;
        self.paint(&words, card, &title, cell, kit)?;
        corner.visual().Children()?.InsertAtTop(words.visual())?;
        let ((x, y, side), glyph) = (close_box(self.how.style, cell, kit.px(1.0)), &kit.bar.glyph);
        let close = Surface::new(kit.painter, side as u32, side as u32)?;
        let (gw, gh) = glyph.measure("\u{E711}")?;
        close.paint(|dc| glyph.draw(dc, "\u{E711}", ((side - gw) / 2.0).round(), ((side - gh) / 2.0).round(), side.max(gw)))?;
        close.place(x, y)?;
        close.visual().SetOpacity(0.0)?;
        let face = match self.how.style {
            AltTab::Pictures => Some(kit.face(card, self.frame(cell, kit))?.into(&corner)?),
            _ => None,
        };
        if self.badged() {
            corner.visual().Children()?.Remove(words.visual())?;
            corner.visual().Children()?.InsertAtTop(words.visual())?;
        }
        corner.visual().Children()?.InsertAtTop(close.visual())?;
        corner.place(cell.x, cell.y)?;
        Ok(Seat { window: card.window, cell, title, words, close, face, corner })
    }

    /// It goes to another cell; one of another size it is painted for, and comes through what it was.
    pub(super) fn send(&self, seat: &mut Seat, card: &Card, to: Cell, kit: &mut Kit) -> Result<()> {
        let (was, title) = (std::mem::replace(&mut seat.cell, to), self.list.title(card));
        if (was.x, was.y) != (to.x, to.y) {
            seat.corner.slide(to.x, to.y)?;
        }
        let resized = (was.w, was.h) != (to.w, to.h);
        if resized || title != seat.title {
            let (w, h) = self.head(to, kit);
            let words = Surface::new(kit.painter, w, h)?;
            self.paint(&words, card, &title, to, kit)?;
            seat.corner.visual().Children()?.InsertBelow(words.visual(), seat.close.visual())?;
            words.cross(&seat.words, CROSS)?;
            let (x, y, _) = close_box(self.how.style, to, kit.px(1.0));
            seat.close.place(x, y)?;
            kit.bar.bin(std::mem::replace(&mut seat.words, words));
            seat.title = title;
        }
        if let Some(face) = seat.face.as_ref().filter(|_| resized) {
            face.go(self.frame(to, kit))?;
        }
        Ok(())
    }

    // ---- What the glass holds. `lay` is how it is now, and `seen` whether it shows already: then nothing comes in a cut.

    /// Everything, for a panel laid out so.
    pub(super) fn held(&self, lay: &Lay, kit: &mut Kit) -> Result<Held> {
        let stand = Stand::new(kit.painter, lay.w)?;
        stand.tall(lay.h, None)?;
        let page = stand.piece(1, 1)?;
        page.put(0.0, lay.h)?;
        let at = lay.cells.get(self.list.at()).copied().unwrap_or_default();
        let mark = Plate::new(kit.painter, shape(at, self.corner(kit)), if self.how.mac { Tint::Is(PLAIN) } else { self.accent(kit, MARK) })?;
        let mark = if self.how.band { mark.coated(&CHOSEN)? } else { mark };
        page.surface.visual().Children()?.InsertAtTop(mark.visual())?;
        let mut held = Held { mark, seats: Vec::new(), told: Vec::new(), of: None, field: None, none: None, keys: None, page, stand, wide: lay.w };
        self.fill(&mut held, lay, false, kit)?;
        Ok(held)
    }

    pub(super) fn fill(&self, held: &mut Held, lay: &Lay, seen: bool, kit: &mut Kit) -> Result<()> {
        let mut were = std::mem::take(&mut held.seats);
        for (card, cell) in self.list.cards().zip(&lay.cells) {
            let to = held.on_page(*cell, lay);
            let seat = match were.iter().position(|s| s.window == card.window) {
                Some(n) => {
                    let mut seat = were.swap_remove(n);
                    self.send(&mut seat, card, to, kit)?;
                    seat
                }
                None => {
                    let seat = self.seat(card, to, kit)?;
                    held.page.surface.visual().Children()?.InsertAtTop(seat.corner.visual())?;
                    if seen {
                        seat.corner.enter(0.0, 0.0)?;
                    }
                    seat
                }
            };
            held.seats.push(seat);
        }
        for gone in were {
            gone.corner.leave()?;
            kit.bar.bin(gone);
        }
        self.mark(held, lay, seen, CLOSES, kit)?;
        self.find(held, seen, kit)?;
        self.tell(held, lay, kit)
    }

    /// The one chosen is marked, and there is what it has alone: its name under the icons, or its picture beside the
    /// list.
    pub(super) fn mark(&self, held: &mut Held, lay: &Lay, seen: bool, swing: (f32, f32), kit: &mut Kit) -> Result<()> {
        for (n, seat) in held.seats.iter().enumerate() {
            // (Windows Vista's pictures have no X, nor what macOS has: Delete closes them.)
            seat.close.fade(if n == self.list.at() && self.how.crosses() { 1.0 } else { 0.0 })?;
        }
        match lay.cells.get(self.list.at()) {
            Some(cell) => {
                held.mark.go_as(shape(held.on_page(*cell, lay), self.corner(kit)), Swing::like(swing))?;
                held.mark.show(1.0, 120)?;
            }
            None => held.mark.show(0.0, 120)?,
        }
        let of = lay.told.zip(self.list.chosen()).map(|(at, card)| (card.window, held.on_page(self.under(at, lay, card, kit), lay), self.list.title(card)));
        if of == held.of {
            return Ok(());
        }
        held.told.last().map_or(Ok(()), Face::leave)?;
        if let (Some((_, at, title)), Some(card)) = (&of, self.list.chosen()) {
            let new = if self.how.style == AltTab::List {
                kit.face(card, shape(*at, self.round(PICTURE, kit)))?
            } else {
                let label = if self.how.band { Text::named(kit.painter, "Segoe UI", kit.px(TITLE), 400, INK)? } else { kit.bar.dim.tinted(WHITE) };
                let name = Surface::new(kit.painter, at.w as u32, at.h as u32)?;
                let (w, h) = label.measure(title)?;
                let (x, y) = (((at.w - w) / 2.0).max(0.0), (at.h - h) / 2.0);
                name.paint(|dc| if self.how.band { lit(dc, &label, title, (x, y), at.w, kit.px(1.0)) } else { label.draw(dc, title, x, y, at.w) })?;
                name.place(at.x, at.y)?;
                Face::Painted(name)
            };
            let new = new.into(&held.page.surface)?;
            if seen {
                new.appear()?;
            }
            held.told.push(new);
            held.told.drain(..held.told.len().saturating_sub(1 + FADING));
        }
        held.of = of;
        Ok(())
    }

    /// Where the name of the one chosen goes, that has `at`: in macOS' look, right under its icon.
    pub(super) fn under(&self, at: Cell, lay: &Lay, card: &Card, kit: &Kit) -> Cell {
        let Some(cell) = lay.cells.get(self.list.at()).filter(|_| self.how.mac) else { return at };
        let wide = kit.bar.dim.measure(&self.list.title(card)).map_or(0.0, |size| size.0.ceil() + 2.0).min(at.w);
        Cell { x: (cell.x + (cell.w - wide) / 2.0).clamp(at.x, (at.x + at.w - wide).max(at.x)).round(), w: wide, ..at }
    }

    /// What is typed, over the windows; and that none is called so.
    pub(super) fn find(&self, held: &mut Held, seen: bool, kit: &mut Kit) -> Result<()> {
        let typed = self.list.typed();
        let top = kit.px(switch::EDGE);
        if typed.is_empty() {
            if let Some(gone) = held.field.take() {
                gone.line.exit(0.0, -kit.px(8.0))?;
                kit.bar.bin(gone);
            }
        } else if held.field.is_none() {
            let field = Field::new(((held.wide - kit.px(FIELD.0)) / 2.0, top), (kit.px(FIELD.0), kit.px(FIELD.1)), "", self.accent(kit, 255), kit)?;
            held.page.surface.visual().Children()?.InsertAtTop(field.line.visual())?;
            if seen {
                field.line.enter(0.0, -kit.px(8.0))?;
            }
            held.field = Some(field);
        }
        if let Some(field) = held.field.as_mut().filter(|_| !typed.is_empty()) {
            field.write(typed, self.round(FIELD.1 / 2.0, kit), kit)?;
        }
        // (The carousel says it where the name goes.)
        let nobody = self.list.cards().len() == 0 && self.how.style != AltTab::Carousel;
        if nobody && held.none.is_none() {
            let none = told(crate::say("No window has that name", "Ninguna ventana se llama así"), held.wide, top + kit.px(switch::FIND) + kit.px(switch::NONE) / 2.0, kit)?;
            held.page.surface.visual().Children()?.InsertAtTop(none.visual())?;
            none.enter(0.0, 0.0)?;
            held.none = Some(none);
        } else if let Some(gone) = held.none.take_if(|_| !nobody) {
            gone.leave()?;
            kit.bar.bin(gone);
        }
        Ok(())
    }

    /// What each key does, along the foot: painted again only when it is something else (fewer fit, or the arrows
    /// lead elsewhere).
    pub(super) fn tell(&self, held: &mut Held, lay: &Lay, kit: &mut Kit) -> Result<()> {
        if !self.how.keys {
            return Ok(());
        }
        // (On light glass, dark words.)
        let (dim, name) = if self.how.band { (&kit.bar.dim.tinted(INK), kit.bar.dim.tinted(INK)) } else { (&kit.bar.dim, kit.bar.dim.tinted(WHITE)) };
        let raised = if self.how.band { Color { A: 90, ..WHITE } } else { RAISED };
        let said = |hint: Hint| -> (String, &'static str) {
            match hint {
                Hint::Move(ways) => (match ways { Ways::Across => "← →", Ways::Along => "↑ ↓", Ways::All => "← ↑ ↓ →" }.into(), crate::say("Move", "Moverse")),
                Hint::Go => (crate::say("Enter", "Intro").into(), crate::say("Go to it", "Ir a ella")),
                Hint::Find => (crate::say("Letters", "Letras").into(), crate::say("Find", "Buscar")),
                Hint::Cancel => ("Esc".into(), crate::say("Cancel", "Cancelar")),
                Hint::Close => (crate::say("Del", "Supr").into(), crate::say("Close", "Cerrar")),
            }
        };
        let (pad, apart, h) = (kit.px(PAD), kit.px(APART), kit.px(KEY));
        let cap = |key: &str| -> Result<f32> { Ok((name.measure(key)?.0 + 2.0 * pad).max(h)) };
        let wide = |hint: Hint| -> Result<f32> {
            let (key, does) = said(hint);
            Ok(cap(&key)? + pad + dim.measure(does)?.0)
        };
        let hints = switch::hints(&lay.cells, self.takes, lay.w - 2.0 * kit.px(switch::EDGE), apart, |hint| wide(hint).unwrap_or_default());
        if held.keys.as_ref().is_some_and(|k| k.0 == hints) {
            return Ok(());
        }
        let w = hints.iter().map(|hint| wide(*hint)).sum::<Result<f32>>()? + apart * (hints.len() - 1) as f32;
        let line = held.stand.piece(w as u32, h as u32)?;
        let r = self.round(6.0, kit);
        line.surface.paint(|dc| {
            let mut x = 0.0;
            for hint in &hints {
                let ((key, does), (kw, kh)) = (said(*hint), name.measure(&said(*hint).0)?);
                let (box_w, (dw, dh)) = (cap(&key)?, dim.measure(does)?);
                fill(dc, Shape { x, y: 0.0, w: box_w, h, r }, raised)?;
                name.draw(dc, &key, x + ((box_w - kw) / 2.0).round(), ((h - kh) / 2.0).round(), f32::MAX)?;
                dim.draw(dc, does, x + box_w + pad, ((h - dh) / 2.0).round(), f32::MAX)?;
                x += box_w + pad + dw + apart;
            }
            Ok(())
        })?;
        line.put(((held.wide - w) / 2.0).round(), kit.px(switch::EDGE) + h)?;
        // (One through the other: the old one is under the same foot.)
        if let Some((_, old)) = held.keys.take() {
            line.surface.cross(&old.surface, CROSS)?;
            kit.bar.bin(old);
        }
        held.keys = Some((hints, line));
        Ok(())
    }

    // ---- The panel

    /// The panel for the windows that show, on that bar's monitor. Those past what fits are left out: the ones used
    /// longest ago.
    // ponytail: some 70 pictures on a 1920 x 1080 monitor, 60 lines or 200 icons. Scroll them if anyone
    // gets there. (The search finds the others.)
    pub(super) fn lay(&mut self, bar: &Bar) -> Lay {
        let r = bar.screen.rect;
        let (wide, high) = ((r.right - r.left) as f32 * MOST.0, (r.bottom - r.top) as f32 * MOST.1);
        let most = if self.docked { bar.dock_most((wide, high)) } else { (wide, high) };
        let proportion = |c: &Card| wins::place(c.window).map_or(1.6, |p| (p.right - p.left).max(1) as f32 / (p.bottom - p.top).max(1) as f32);
        self.how.typed = !self.list.typed().is_empty();
        let lay = switch::lay(self.how, &self.list.cards().map(proportion).collect::<Vec<_>>(), most, bar.screen.scale);
        self.list.cut(lay.cells.len());
        lay
    }

    /// Where a panel laid out so goes on that bar's monitor.
    pub(super) fn place(&self, lay: &Lay, bar: &Bar) -> Shape {
        let r = if self.how.band { BAND } else { self.big_round() + switch::EDGE };
        if self.docked { bar.dock((lay.w, lay.h), r) } else { Shape { r: if bar.flat() { (r * bar.screen.scale).round() } else { bar.round(r) }, ..middle(lay, bar) } }
    }

    /// What people call each app: for one entry an app, and for the search.
    pub(super) fn name(&mut self) {
        self.list.name(|card| wins::name(&card.app, Some(card.window)));
    }

    /// Another window is the one chosen.
    pub(super) fn moved(&mut self, room: &mut Room) -> Result<()> {
        let Some(mut view) = self.view.take() else { return Ok(()) };
        if let Some(mut kit) = room.on(view.on) {
            match &mut view.carousel {
                Some(carousel) => carousel.turn(self, &mut kit)?,
                None => self.mark(&mut view.held, &view.lay, true, STEP, &mut kit)?,
            }
        }
        self.view = Some(view);
        Ok(())
    }

    /// The timer rang while it shows: it is the carousel's.
    pub(super) fn heard(&mut self, room: &mut Room) -> Result<()> {
        let Some(mut view) = self.view.take() else { return Ok(()) };
        if let (Some(mut kit), Some(carousel)) = (room.on(view.on), &mut view.carousel) {
            carousel.heard(self, &mut kit)?;
        }
        self.view = Some(view);
        Ok(())
    }

    /// Others are the windows that show: those that no longer do leave, and the rest close in around the same middle or,
    /// docked, towards the bar.
    pub(super) fn changed(&mut self, room: &mut Room) -> Result<()> {
        let Some(mut view) = self.view.take() else { return Ok(()) };
        if let Some(mut kit) = room.on(view.on) {
            if let Some(carousel) = &mut view.carousel {
                self.find(&mut view.held, true, &mut kit)?;
                carousel.changed(self, &view.held, &view.glass, &mut kit)?;
                (view.still, view.pressed) = (None, None);
                self.view = Some(view);
                return Ok(());
            }
            view.lay = self.lay(kit.bar);
            view.at = self.place(&view.lay, kit.bar);
            view.glass.go_as(view.at, Swing::like(CLOSES))?;
            view.held.stand.tall(view.lay.h, Some(view.glass.swing()))?; // (it only counts under a bar at the top)
            view.held.page.go(0.0, view.lay.h, view.glass.swing())?;
            self.fill(&mut view.held, &view.lay, true, &mut kit)?;
            // (What came under the pointer now was not chosen with it.)
            (view.still, view.pressed) = (None, None);
        }
        self.view = Some(view);
        Ok(())
    }
}

/// Where a window's X is in its cell: over its picture's name, at the end of its line, or on its icon's corner.
pub(super) fn close_box(style: AltTab, c: Cell, scale: f32) -> (f32, f32, f32) {
    let band = match style {
        AltTab::Pictures => switch::NAME * scale,
        AltTab::Icons => switch::CLOSE * scale,
        _ => c.h,
    };
    switch::close_box(c.w, band.min(c.h), scale)
}

impl Held {
    /// Where a cell of `lay` is on the page: the glass may be wider or narrower than it came.
    fn on_page(&self, cell: Cell, lay: &Lay) -> Cell {
        Cell { x: cell.x + (self.wide - lay.w) / 2.0, ..cell }
    }
}

/// The middle of that bar's monitor, for a panel of that size.
pub(super) fn middle(lay: &Lay, bar: &Bar) -> Shape {
    let r = bar.screen.rect;
    let (w, h) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
    Shape { x: ((w - lay.w) / 2.0).round(), y: ((h - lay.h) / 2.0).round(), w: lay.w, h: lay.h, r: 0.0 }
}

impl Open {
    /// It comes up, on the pointer's monitor (or the first bar's, if there is no bar on that one). (Of the two of macOS' look, by the Dock.)
    pub(super) fn show(&mut self, room: &mut Room, timing: Option<Instant>) -> Result<()> {
        let mut p = POINT::default();
        _ = unsafe { GetCursorPos(&mut p) };
        let Some((n, docked)) = comes_up(self.docked, p, room.bars.iter().map(|b| (if b.is_menu() { RECT::default() } else { b.screen.rect }, b.out()))) else { return Ok(()) };
        let on = room.bars[n].screen.input();
        self.docked = docked;
        let Some(mut kit) = room.on(on) else { return Ok(()) };
        if self.apps {
            self.name();
        }
        if docked {
            // (Before anything is placed: its row closes in.)
            kit.bar.make_way(kit.engine, kit.painter)?;
        }
        let windows = self.list.cards().len();
        let plan = (self.how.style == AltTab::Carousel).then(|| carousel::plan(self, kit.bar));
        let lay = plan.as_ref().map_or_else(|| self.lay(kit.bar), |plan| plan.lay.clone());
        let held = self.held(&lay, &mut kit)?;
        let at = self.place(&lay, kit.bar);
        let (glass, carousel) = if let Some(plan) = &plan {
            // (What is over the pictures and under them stands on a stage that isn't seen, with their panes behind it.)
            let at = Shape { x: at.x.round(), y: at.y.round(), ..at };
            let carousel = Carousel::new(self, plan, at, &held, &mut kit)?;
            let mut stage = Glass::bare(kit.engine, &kit.bar.screen, at)?;
            stage.edge = lumbak_core::edge::Edge::Bottom;
            (stage, Some(carousel))
        } else if self.how.band {
            let mut glass = kit.bar.band_glass(kit.engine, if docked { kit.bar.dock_from(at) } else { small(at) })?;
            if !docked {
                glass.edge = lumbak_core::edge::Edge::Bottom;
            }
            (glass, None)
        } else if docked {
            (kit.bar.dock_glass(kit.engine, at, PANE)?, None)
        } else {
            let mut glass = Glass::new(kit.engine, &kit.bar.screen, small(at), PANE)?;
            glass.edge = lumbak_core::edge::Edge::Bottom; // (it is in the middle of the monitor, whatever the edge the bar is at)
            glass.look(&kit.bar.screen, kit.bar.look)?;
            (glass, None)
        };
        let glass_at = if carousel.is_some() { glass.to() } else { at };
        held.stand.on(&glass)?;
        held.stand.visual().SetOpacity(1.0)?; // it fades in with the glass
        // (After the glass has its look: that may put a shadow at the bottom, and the dark goes under it.)
        let dim = if self.dim {
            let r = kit.bar.screen.rect;
            let all = Shape { x: 0.0, y: 0.0, w: (r.right - r.left) as f32, h: (r.bottom - r.top) as f32, r: 0.0 };
            let dim = Plate::new(kit.painter, all, DIM)?;
            dim.visual().SetOpacity(0.0)?;
            kit.bar.screen.under(dim.visual())?;
            dim.fade(1.0)?;
            Some(dim)
        } else {
            None
        };
        glass.appear()?;
        if carousel.is_some() || docked && kit.bar.flat() { glass.go(glass_at)? } else { glass.go_as(glass_at, Swing::like(COMES))? }
        kit.bar.lend(true, docked)?;
        if let Some(started) = timing {
            eprintln!("switcher {:.1} ms ({:.1} of them the pictures): {} of {windows} windows, {:?}{}, {} x {} px", started.elapsed().as_secs_f64() * 1e3, kit.pictures.as_secs_f64() * 1e3, carousel.as_ref().map_or(lay.cells.len(), Carousel::made), self.how.style, if docked { ", docked" } else { "" }, lay.w, lay.h);
        }
        self.view = Some(View { on, at: glass_at, lay, still: None, pressed: None, held, carousel, glass, dim });
        room.icons.fetch(crate::icons_came);
        Ok(())
    }
}
