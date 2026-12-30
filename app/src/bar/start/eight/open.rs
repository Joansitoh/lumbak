//! Windows 8.1's Start as it comes, piece by piece: the two pages and their titles, the signs over both, the search at the right
//! and a tile's corner; the user's name, once it is known. And Start as it goes.
use super::*;

/// What its pieces go by while it is made.
struct Making<'a> {
    painter: &'a Painter,
    scale: f32,
    w: f32,
    h: f32,
    ground: Color,
    /// Those that only have to stay.
    still: Vec<Surface>,
}

/// The search's pane.
struct Search {
    view: View,
    roll: Roll,
    plates: [Plate; 2],
    line: Surface,
    caret: Plate,
    found: Strip,
}

impl Making<'_> {
    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    fn pen(&self, size: f32, weight: u16, tint: Color) -> Result<Text> {
        Text::plain(self.painter, self.px(size), weight, tint)
    }

    /// A few words somewhere for good. How big they are.
    fn put(&mut self, pen: &Text, what: &str, on: &Roll, x: f32, y: f32) -> Result<(f32, f32)> {
        let size = pen.measure(what)?;
        let words = Surface::new(self.painter, size.0 as u32, size.1 as u32)?;
        words.paint(|dc| pen.draw(dc, what, 0.0, 0.0, f32::MAX))?;
        words.place(x, y)?;
        on.hold(words.visual())?;
        self.still.push(words);
        Ok(size)
    }

    fn titles(&mut self, pens: &Pens, pages: &Roll) -> Result<()> {
        let (big, left, top) = (self.pen(TITLE.0, 300, WHITE)?, self.px(LEFT), self.px(TITLE.1));
        self.put(&big, crate::say("Start", "Inicio"), pages, left, top)?;
        let (wide, high) = self.put(&big, crate::say("Apps", "Aplicaciones"), pages, left, self.h + top)?;
        let by = crate::say("by name", "por nombre");
        self.put(&pens.head, by, pages, left + wide + self.px(20.0), self.h + top + high * 0.8 - pens.head.measure(by)?.1 * 0.8)?;
        Ok(())
    }

    /// A sign in its ring. (That is a disc on another: a plate's own line is cut where a circle touches its box.)
    fn ringed(&self, pen: &Text, sign: &str, over: &Roll, at: Shape) -> Result<Surface> {
        let (side, line) = (at.w, self.px(2.0));
        let (on, (sw, sh)) = (Surface::new(self.painter, side as u32, side as u32)?, pen.measure(sign)?);
        on.paint(|dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, ..at }, WHITE)?;
            fill(dc, Shape { x: line, y: line, w: side - 2.0 * line, h: side - 2.0 * line, r: at.r - line }, self.ground)?;
            pen.draw(dc, sign, ((side - sw) / 2.0).round(), ((side - sh) / 2.0).round(), f32::MAX)
        })?;
        on.place(at.x, at.y)?;
        over.hold(on.visual())?;
        Ok(on)
    }

    /// The search, out of sight at the right until it is asked for.
    fn search(&mut self, body: &Rise) -> Result<Search> {
        let (painter, w, h, wide) = (self.painter, self.w, self.h, self.px(PANE));
        let view = View::new(painter, wide, h)?;
        view.place(w - wide, 0.0)?;
        body.hold(view.visual())?;
        let roll = view.roll_aside()?;
        roll.put(-wide)?;
        let ground = tint::readable(tint::mix([self.ground.R, self.ground.G, self.ground.B], [255; 3], 0.12));
        let inside = wide - 2.0 * self.px(SIDE);
        let sheet = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: wide, h, r: 0.0 }, accent::colour(ground))?;
        let field = Plate::new(painter, Shape { x: self.px(SIDE), y: self.px(FIELD.0), w: inside, h: self.px(FIELD.1), r: 0.0 }, SHADE)?;
        field.edge(self.px(2.0), WHITE)?;
        roll.hold(sheet.visual())?;
        roll.hold(field.visual())?;

        let head = self.pen(26.0, 300, WHITE)?;
        let title = crate::say("Search", "Buscar");
        self.put(&head, title, &roll, self.px(SIDE), self.px(SEARCH) - (head.measure(title)?.1 / 2.0).round())?;
        let line = Surface::new(painter, (inside - self.px(20.0)) as u32, self.px(FIELD.1) as u32)?;
        line.place(self.px(SIDE) + self.px(10.0), self.px(FIELD.0))?;
        roll.hold(line.visual())?;
        let caret = Plate::new(painter, Shape { x: 0.0, y: self.px(9.0), w: self.px(1.0).max(1.0), h: self.px(18.0), r: 0.0 }, WHITE)?;
        line.visual().Children()?.InsertAtTop(caret.visual())?;
        // (Where it is on the screen; on the pane it starts at its side.)
        let mut found = Strip::new(painter, Shape { x: 0.0, y: self.px(FOUND), w: wide, h: h - self.px(FOUND), r: 0.0 }, 0.0, 0.0, (LIT, 0.0))?;
        roll.hold(found.view.visual())?;
        found.at.x = w - wide;
        Ok(Search { view, roll, plates: [sheet, field], line, caret, found })
    }

    /// What a tile is made bigger by: two short lines, as the corner of a frame.
    fn corner(&self, pins: &Strip) -> Result<Surface> {
        let side = self.px(HOLD);
        let corner = Surface::new(self.painter, side as u32, side as u32)?;
        corner.paint(|dc| {
            let (thick, long) = (self.px(2.0), self.px(10.0));
            let end = side - self.px(6.0);
            fill(dc, Shape { x: end - long, y: end - thick, w: long, h: thick, r: 0.0 }, WHITE)?;
            fill(dc, Shape { x: end - thick, y: end - long, w: thick, h: long, r: 0.0 }, WHITE)
        })?;
        corner.visual().SetOpacity(0.0)?;
        pins.roll.hold(corner.visual())?;
        Ok(corner)
    }
}

impl Bar {
    /// It comes: all of the screen fades in, and the tiles come the last bit from the right. (`Bar::start`)
    pub(in crate::bar::start) fn eight_open(&mut self, painter: &Painter, start: &mut Start, begun: Instant) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        self.start_comes();
        let (w, h) = (self.screen.size().0, self.screen.deep());
        let at = self.on_foot(h, 0.0, (w, h), 0.0);
        let ground = self.plain(Kind::Side);
        let body = Rise::new(painter, &self.screen, at, ground)?;
        // (The bar comes over it when it is called.)
        if let Some(flat) = &self.flat {
            body.under(&flat.ground)?;
        }
        let mut making = Making { painter, scale, w, h, ground, still: Vec::new() };
        let all = View::new(painter, w, h)?;
        body.hold(all.visual())?;
        let (pages, room) = (all.roll()?, h - px(TOP) - px(UNDER));
        let rows = [tiles::rows(room, px(TILE + GAP), px(GAP), ROWS), tiles::rows(room, px(ROW), 0.0, usize::MAX).max(2)];
        let strip = |high: f32, down: f32, lit| -> Result<Strip> {
            let strip = Strip::new(painter, Shape { x: 0.0, y: px(TOP - FRAME), w, h: high + 2.0 * px(FRAME), r: 0.0 }, down, px(LEFT), lit)?;
            pages.hold(strip.view.visual())?;
            Ok(strip)
        };
        let high = px(TILE + GAP) * rows[0] as f32 - px(GAP);
        let pins = strip(high, 0.0, (AROUND, px(FRAME)))?;
        let apps = strip(px(ROW) * rows[1] as f32, h, (LIT, 0.0))?;
        let pen = |size, weight, tint| making.pen(size, weight, tint);
        let pens = Pens { name: pen(12.0, 400, WHITE)?, faint: pen(12.0, 400, FAINT)?, letter: pen(20.0, 300, WHITE)?, typed: pen(14.0, 400, WHITE)?, head: pen(20.0, 300, WHITE)?, sign: Text::plain_glyphs(painter, px(16.0), WHITE)? };
        making.titles(&pens, &pages)?;

        // What stays over both pages: the arrow and the signs.
        let over = all.roll()?;
        let side = px(DOOR);
        let door = |x: f32, y: f32| Shape { x, y, w: side, h: side, r: side / 2.0 };
        let (right, top) = (w - px(EDGE) - side, px(HEAD) - (side / 2.0).round());
        let (seek, leaves) = (door(right, top), door(right - side - px(APART), top));
        let more = door(px(LEFT), px(TOP + UNDER / 2.0) + high - (side / 2.0).round());
        let ringed = |sign, at| making.ringed(&pens.sign, sign, &over, at);
        let (arrow, signs) = (ringed("\u{E74B}", more)?, [ringed("\u{E7E8}", leaves)?, ringed("\u{E721}", seek)?]);
        let lit = Light::new(painter, LIT)?;
        lit.plates.iter().try_for_each(|p| over.hold(p.visual()))?;
        let search = making.search(&body)?;
        let corner = making.corner(&pins)?;
        making.still.extend(signs);
        let doors = [more, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, leaves, seek];
        let mut eight = Eight {
            at, scale, user: String::new(), field: Field::default(), hurry: false, near: None, on: None, keyed: false, corner, pens, rows, pins, apps, found: search.found, below: false, seeks: false, doors, lit,
            arrow, who: None, line: search.line, caret: search.caret, ways: None, _still: (search.plates, making.still), aside: search.roll, _pane: search.view, pages, over, _all: all, body,
        };
        eight.pins.set(tiled(px, &start.sizes_of(), rows[0]))?;
        self.eight_supply(painter, start, &mut eight.pins, &eight.pens, 0.0, false)?;
        self.eight_who(painter, start, &mut eight)?;
        self.eight_apps(painter, start, &mut eight)?;
        eight.pins.roll.put(-px(40.0))?;
        eight.pins.roll.glide(0.0, TURN)?;
        eight.body.come(0.0)?;
        self.eight = Some(eight);
        read_face(start.tell[1], px(FACE) as u32);
        start.opened(begun);
        self.lay()
    }

    pub(in crate::bar) fn eight_away(&mut self, to: Option<Panel>) -> Result<()> {
        if let Some(eight) = self.eight.take_if(|_| to != Some(Panel::Start)) {
            grid::points(grid::Pointer::Usual);
            eight.body.go()?;
            self.bin(eight);
        }
        Ok(())
    }

    /// The user's name and picture, before the signs, once they are known: until then, and with none, a grey somebody.
    pub(super) fn eight_who(&mut self, painter: &Painter, start: &Start, eight: &mut Eight) -> Result<()> {
        let mut read = FACE_READ.lock().unwrap_or_else(|e| e.into_inner());
        let new = std::mem::take(&mut read.new);
        if eight.who.is_some() && eight.user == start.user && !new {
            return Ok(());
        }
        eight.user.clone_from(&start.user);
        let name = if eight.user.is_empty() { crate::say("Account", "Cuenta") } else { &eight.user };
        let (w, h) = eight.pens.head.measure(name)?;
        let (w, side, face, before) = (w.min(self.px(300.0)), self.px(8.0), self.px(FACE), eight.doors[LEAVE]);
        let wide = side + w + self.px(APART) + face;
        let at = Shape { x: before.x - self.px(APART) - wide, y: self.px(HEAD) - (face / 2.0).round(), w: wide, h: face, r: 0.0 };
        let words = Surface::new(painter, at.w as u32, at.h as u32)?;
        words.paint(|dc| eight.pens.head.draw(dc, name, side, ((at.h - h) / 2.0).round(), w))?;
        words.place(at.x, at.y)?;
        let picture = Surface::new(painter, face as u32, face as u32)?;
        picture.paint(|dc| match &read.face {
            Some(p) => lumbak_compose::cover(dc, &p.bgra, (p.w, p.h), Shape { x: 0.0, y: 0.0, w: face, h: face, r: 0.0 }),
            None => somebody(dc, face, [NOBODY; 2]),
        })?;
        picture.place(wide - face, 0.0)?;
        words.visual().Children()?.InsertAtTop(picture.visual())?;
        eight.over.hold(words.visual())?;
        if eight.who.is_some() {
            words.enter(0.0, 0.0)?;
        }
        eight.doors[NAME] = at;
        if let Some(old) = eight.who.replace((words, picture)) {
            old.0.leave()?;
            self.bin(old);
        }
        Ok(())
    }
}
