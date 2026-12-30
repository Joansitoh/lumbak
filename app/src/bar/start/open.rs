//! lumbak's own Start menu as it opens, changes and goes: its glass and all that stands on it.
use super::*;

impl Page {
    /// The light goes under that one, or out.
    pub(super) fn choose(&mut self, to: Option<usize>) -> Result<()> {
        let lit = self.chosen.is_some();
        if let Some(i) = to {
            let at = self.places[i].at;
            match lit {
                true if at != self.light.to() => self.light.go(at)?,
                true => {}
                false => self.light.put(at)?, // it was out: it appears there
            }
        }
        if to.is_some() != lit {
            self.light.fade(if to.is_some() { 1.0 } else { 0.0 })?;
        }
        self.chosen = to;
        Ok(())
    }
}

impl Open {
    pub fn look(&self, screen: &Screen, look: Look) -> Result<()> {
        self.glass.as_ref().map_or(Ok(()), |glass| glass.look(screen, look))
    }

    /// Where that button of the foot is, down from the glass's foot; whether all the apps show; and whether the foot has the ways
    /// of leaving.
    pub fn door(&self, pick: Pick) -> Option<Shape> {
        self.doors.iter().find(|d| d.1 == pick).map(|d| d.0)
    }

    pub fn all_show(&self) -> bool {
        self.all
    }

    pub fn leaving(&self) -> bool {
        self.leaving
    }

    /// What it is part of.
    pub fn panel(&self) -> Panel {
        if self.glass.is_some() { Panel::Start } else { Panel::Home }
    }

    /// How high the pill is with a list in the place of what its panel says; none while that shows.
    pub fn instead(&self) -> Option<f32> {
        (self.page.list != List::Row || self.grid.is_some()).then_some(self.at.h)
    }

    /// What the list has to say.
    pub(super) fn list(&self) -> List {
        match () {
            _ if !self.field.text().is_empty() => List::Found,
            _ if self.all => List::All,
            _ if self.grid.is_some() => List::Blocks,
            _ if self.glass.is_some() => List::All,
            _ => List::Row,
        }
    }

    /// And what goes in it: its places, and how long it is.
    pub(super) fn places(&self, start: &mut Start) -> (Vec<Place>, f32) {
        match self.list() {
            List::Row => self.room.row(start.ahead()),
            List::Blocks => (Vec::new(), 0.0),
            List::All => self.room.home(start.ahead(), start.index.apps().len()),
            List::Found => {
                // (That there is nothing is said across all of it.)
                let room = self.room.beside().map_or(self.room, |both| both.0);
                let found = start.results(self.field.text(), room.most());
                if found.is_empty() { self.room } else { room }.results(&found, start.knows())
            }
        }
    }

    /// The light goes under that button of the foot, or out. `keyed`: the keys took it there.
    pub(super) fn glow(&mut self, door: Option<Pick>, keyed: bool) -> Result<()> {
        self.keyed = keyed && door.is_some();
        if door == self.hot {
            return Ok(());
        }
        if let Some((at, _)) = self.doors.iter().find(|d| Some(d.1) == door) {
            if self.hot.is_some() { self.glow.go(*at)? } else { self.glow.put(*at)? }
        }
        if door.is_some() != self.hot.is_some() {
            self.glow.fade(if door.is_some() { 1.0 } else { 0.0 })?;
        }
        self.hot = door;
        Ok(())
    }

    /// What is at that point, with the glass at `at`.
    pub fn pick(&self, at: Shape, x: f32, y: f32) -> Option<Pick> {
        let (x, y) = (x - at.x, y - at.y);
        if let Some((_, pick)) = self.doors.iter().find(|(s, _)| s.has(x, y - at.h)) {
            return Some(*pick);
        }
        let (left, down) = (self.edge, y - self.top);
        if down < 0.0 || down >= self.room.high {
            return None;
        }
        if let Some(row) = self.side_pick(x - left, down) {
            return Some(row);
        }
        let y = down + self.page.roll.to();
        self.page.places.iter().position(|p| p.can_be_chosen() && p.at.has(x - left, y)).map(Pick::Thing)
    }

    /// Go back into `to`, fading; or only fade, for the pill to say what it says. Keep it until it has gone.
    pub fn leave(&self, to: Shape, flat: bool) -> Result<()> {
        let Some(glass) = &self.glass else { return leave(self.stand.visual()) };
        if !flat {
            glass.go_as(to, Swing::like(GOES))?;
            return glass.fade(0.0);
        }
        glass.sink(to)?;
        lumbak_compose::leave_in(self.stand.visual(), 160)
    }
}

impl Bar {
    /// The room the menu takes of the pill's panel, with those pins. Before the panel is painted (`head`).
    pub fn start_room(&mut self, start: &mut Start, pins: &[String]) {
        start.shut(); // (it may be open again before it has rested)
        (self.home.over, self.home.under) = (0.0, 0.0);
        if let Some(blocks) = self.blocks().filter(|_| self.start_in_pill()) {
            let (chosen, most) = self.gathered(Some(&blocks));
            start.gather(pins, &chosen, if self.is_dock() { pad::USED } else { most });
            // (They take the place of all that the panel says.)
            let at = self.frame_of(&blocks).at;
            self.home.size = (at.w, at.h);
            std::mem::take(&mut self.home.parts).into_iter().for_each(|part| self.bin(part));
            self.spots.clear();
        } else if self.start_in_pill() {
            start.gather(pins, &self.chosen, FEW);
            self.make_room(start);
        }
    }

    pub(super) fn make_room(&mut self, start: &Start) {
        let [pins, used] = start.ahead();
        let line = |some: Range<usize>, words: f32| if some.is_empty() { 0.0 } else { words + self.px(CELL.1) };
        self.home.over = self.home_wide().1 + self.px(FIELD) + self.px(AIR) + line(pins, 0.0) + line(used, self.px(LABEL));
        self.home.under = self.px(FOOT);
    }

    /// Where the menu goes: over its tile, or in the middle of the screen; or on the pill, which goes to the middle too.
    pub(super) fn start_frame(&self) -> Frame {
        let own = !self.start_in_pill();
        // The bar may be out of the way: it comes back at once, so the menu goes by where it will be.
        let (tile, pill) = (self.run(self.start_tile()), self.screen.lay(self.panel_at(Panel::Home)));
        let foot = if own || self.centred() { self.floor() } else { pill.y + pill.h - self.sunk() };
        let (edge, wide, columns) = match self.home_wide() {
            _ if own => (self.px(EDGE), self.px(CELL.0) * COLUMNS as f32, COLUMNS),
            (w, edge) => (edge, w - 2.0 * edge, FEW),
        };
        let (air, top) = (self.px(AIR), edge + self.px(FIELD) + self.px(AIR));
        // (As many rows with a foot as without: it is the menu that gets lower, not the list longer.)
        let tall = if self.stands() { self.screen.size().1 - air } else { foot };
        let rows = ((tall - air - top - air - self.px(FOOT)) / self.px(ROW)).floor().clamp(2.0, ROWS);
        let cell = ((wide / columns as f32).floor(), self.px(CELL.1));
        let room = Room { wide, columns, cell, row: self.px(ROW), label: self.px(LABEL), round: self.round(ROUND), high: rows * self.px(ROW) };
        let under = if self.start_foots() { air + self.px(FOOT) } else { edge };
        let (w, h) = (room.wide + 2.0 * edge, top + room.high + under);
        let middle = if self.chosen.start_place == StartPlace::Middle { self.screen.long() / 2.0 } else { tile.0 + tile.1 / 2.0 };
        Frame { edge, top, room, at: Shape { r: self.round(28.0), ..self.on_foot(foot, middle, (w, h), air) } }
    }

    /// The menu grows out of its tile, in place of any panel; or comes in the pill's, which is open.
    pub fn start(&mut self, engine: &Engine, painter: &Painter, start: &mut Start, pins: &[String]) -> Result<()> {
        let begun = Instant::now();
        self.starts = Held::default();
        let own = !self.start_in_pill();
        if own {
            start.shut(); // (it may be open again before it has rested)
            self.open(Some(Panel::Start))?;
            let (chosen, most) = self.gathered(self.blocks().as_deref());
            start.gather(pins, &chosen, most); // (in the pill, `start_room` has)
        }
        start.read(self.aero() || self.is_dock(), self.chosen.start_windows);
        if self.is_dock() {
            return self.pad_open(engine, painter, start, begun);
        }
        if self.windows81() {
            return self.eight_open(painter, start, begun);
        }
        if self.aero() {
            return self.seven_open(painter, start, begun);
        }
        if self.ten_look() {
            return self.ten_open(painter, start, begun);
        }

        let blocks = self.blocks();
        let at = blocks.as_ref().map_or_else(|| self.start_frame().at, |laid| self.frame_of(laid).at);
        let glass = if own {
            // (Nearly as big as it is going to be, as the window switcher: from the size of its button all the time went in growing.)
            let glass = self.pane(engine, self.dock_from(at), PANE, Kind::Board)?;
            glass.appear()?;
            Some(glass)
        } else {
            None
        };
        let open = self.make(painter, start, glass, blocks)?;
        if let Some(glass) = &open.glass {
            if self.flat() { glass.go(at)? } else { glass.go_as(at, Swing::like(COMES))? }
        }
        let blocks = open.grid.is_some();
        self.start = Some(open);
        start.opened(begun);
        self.lay()?;
        if blocks && !own { self.start_rides() } else { Ok(()) }
    }

    /// All that is on the menu's glass, or on the pill's, as it opens: with those blocks, or as it comes.
    pub(super) fn make(&mut self, painter: &Painter, start: &mut Start, glass: Option<Glass>, blocks: Option<Laid>) -> Result<Open> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let own = glass.is_some();
        let Frame { edge, top, room, at } = blocks.as_ref().map_or_else(|| self.start_frame(), |laid| self.frame_of(laid));
        // (In the pill it opens with the panel, not with a list.)
        let high = if own || blocks.is_some() { at.h } else { self.panel_at(Panel::Home).h };
        let up = high - edge;
        // (Of a menu with blocks, whatever shows is cut out of as much as there may be.)
        let (across, full) = if blocks.is_some() { (self.screen.size().0, self.screen.size().1.max(room.high)) } else { (room.wide, room.high) };

        let stand = Stand::new(painter, at.w)?;
        stand.tall(high, None)?;
        // The field's sign, and what is under it.
        let plate = stand.piece(px(NAME) as u32, px(FIELD) as u32)?;
        plate.put(edge, up)?;
        let ground = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: room.wide, h: px(FIELD), r: room.round }, RAISED)?;
        plate.surface.visual().Children()?.InsertAtBottom(ground.visual())?;
        let view = View::new(painter, across, full)?;
        view.cut(full - room.high, 0)?;
        view.place(0.0, top - edge)?;
        plate.surface.visual().Children()?.InsertAtTop(view.visual())?;
        let looks = Surface::new(painter, px(NAME) as u32, px(FIELD) as u32)?;
        plate.surface.visual().Children()?.InsertAtTop(looks.visual())?;
        looks.paint(|dc| {
            let sign = self.glyph.tinted(Color { A: 168, ..WHITE });
            let (gw, gh) = sign.measure("\u{E721}")?;
            sign.draw(dc, "\u{E721}", px(PAD) + ((px(ICON) - gw) / 2.0).round(), ((px(FIELD) - gh) / 2.0).round(), f32::MAX)
        })?;
        let line = stand.piece((room.wide - px(NAME) - px(PAD)) as u32, px(FIELD) as u32)?;
        line.put(edge + px(NAME), up)?;
        let caret = Plate::new(painter, Shape { x: -px(3.0), y: px(12.0), w: px(2.0), h: px(20.0), r: px(1.0) }, accent::LIVE)?;
        let glow = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: self.round(DOOR / 2.0) }, LIGHT)?;
        glow.visual().SetOpacity(0.0)?;
        line.surface.visual().Children()?.InsertAtTop(caret.visual())?;
        stand.visual().Children()?.InsertAtTop(glow.visual())?;

        stand.on(glass.as_ref().unwrap_or(self.glass_of(Panel::Home)))?;
        let page = page(painter, &view, if blocks.is_some() { List::Blocks } else if own { List::All } else { List::Row }, &room)?;
        let grid = blocks.map(|laid| self.grid(painter, &view, laid)).transpose()?;
        let mut open = Open {
            at, room, edge, top, field: Field::default(), hurry: false, all: false, leaving: false, near: None, hot: None, keyed: false, doors: Vec::new(),
            writing: Text::new(painter, px(15.0), 400, WHITE)?, full, page, side: None, rest: None, grid, glow, caret, line, foot: None, who: None, rule: None, view, ground, sign: looks, plate, stand, glass,
        };
        self.write(&open)?;
        self.rule(painter, &mut open)?;
        self.doors(&mut open)?;
        self.sign_foot(&mut open, start)?;
        (open.page.places, open.page.long) = open.places(start);
        self.stock(painter, start, &mut open, 0.0, false)?;
        self.furnish(painter, start, &mut open)?;
        // (On a glass of its own it fades in with that.)
        if own && !self.flat() { open.stand.visual().SetOpacity(1.0)? } else { arrive(open.stand.visual())? }
        Ok(open)
    }

    /// The options are others with the menu open: what it no longer shows leaves, what it shows now comes, and the
    /// rest closes in or makes room. (In the pill, the panel is told after this, and takes its height: `head`.)
    pub fn start_follow(&mut self, painter: &Painter, start: &mut Start) -> Result<()> {
        // (Its blocks are others, whoever changed them.)
        if let Some(open) = self.start.as_ref().filter(|_| !self.arranging_blocks())
            && open.grid.as_ref().map(|grid| &grid.laid) != self.blocks().as_ref()
        {
            self.regrid(painter, start, self.blocks())?;
        }
        self.start_shows(painter, start, &start.buttons())?;
        self.start_turned(painter, start)
    }

    /// The menu shows what there is to show now, with these pins.
    pub(super) fn start_shows(&mut self, painter: &Painter, start: &mut Start, pins: &[String]) -> Result<()> {
        let kind = if self.start_in_pill() { Panel::Home } else { Panel::Start };
        // (Another kind of menu than the one there: that one is on its way out, or never read these.)
        let Some(mut open) = self.start.take_if(|open| open.panel() == kind) else { return Ok(()) };
        let (chosen, most) = self.gathered(open.grid.as_ref().map(|grid| &grid.laid[..]));
        let anew = start.gather(pins, &chosen, most);
        start.follow(&mut open.page.things);
        if let Some(mut grid) = open.grid.take() {
            grid.pages().for_each(|(_, page, ..)| start.follow(&mut page.things));
            self.fill_grid(painter, start, &mut grid, false)?;
            open.grid = Some(grid);
            let list = open.page.list;
            self.reframe(&mut open, list)?;
        } else if kind == Panel::Home {
            self.make_room(start);
        }
        let frame = self.start_frame();
        if let Some(glass) = open.glass.as_ref().filter(|_| frame.at != open.at && open.grid.is_none()) {
            glass.go(frame.at)?;
            // The field rides with the glass's top, and the list with it.
            let swing = glass.swing();
            self.ride(&mut open, (frame.at.w, frame.at.h), swing)?;
            open.at = frame.at;
        }
        self.rule(painter, &mut open)?;
        self.sign_foot(&mut open, start)?;
        if !open.arranging() && open.doors.iter().any(|d| matches!(d.1, Pick::Power(_) | Pick::Leaving)) != self.chosen.start_power {
            open.leaving = false;
            self.doors(&mut open)?;
        }
        if anew || open.places(start).0 != open.page.places {
            // (The light was on a place of the list that was. On something found, it stays.)
            let kept = found::gone_to(&open.page.places, open.page.chosen).filter(|_| open.page.list == List::Found);
            open.page.choose(None)?;
            self.fill(painter, start, &mut open, false)?;
            if let Some(i) = found::again(&open.page.places, kept) {
                open.page.choose(Some(i))?;
            }
            let was = open.page.roll.to();
            open.page.roll.go(was.min((open.page.long - open.room.high).max(0.0)))?;
            self.stock(painter, start, &mut open, was, true)?;
        }
        if open.side.is_some() {
            self.tell_side(painter, start, &mut open)?; // (what it offers may be other)
        }
        self.start = Some(open);
        self.lay()
    }

    /// All that stands on the menu's glass goes with it to that size, as it was told to go; or, with a side of it in the hand, is
    /// as wide at once.
    pub(super) fn ride(&self, open: &mut Open, (w, h): (f32, f32), swing: Swing) -> Result<()> {
        let (edge, held, wide) = (open.edge, open.held(), w - 2.0 * open.edge);
        let up = h - edge;
        open.stand.tall(h, Some(swing))?;
        open.stand.widen(w, (!held).then_some(swing))?;
        open.plate.go(edge, up, swing)?;
        open.line.go(edge + self.px(NAME), up, swing)?;
        let across = |plate: &Plate, to: Shape| match plate.to() == to {
            true => Ok(()),
            _ if held => plate.put(to),
            _ => plate.go_as(to, swing),
        };
        across(&open.ground, Shape { w: wide, ..open.ground.to() })?;
        if let Some(rule) = &open.rule {
            across(rule, self.ruled(open, wide))?;
        }
        if let Some(foot) = &open.foot {
            let left = w - self.foot_in(open) - foot.surface.size().0 as f32;
            let by = left - foot.goes_across();
            if held { foot.hold(left, foot.goes_up())? } else { foot.go(left, foot.goes_up(), swing)? }
            if by != 0.0 {
                // (With what is to undo beside it.)
                if let Some(undo) = open.grid.as_ref().and_then(Grid::undo) {
                    let to = undo.goes_across() + by;
                    if held { undo.hold(to, undo.goes_up())? } else { undo.go(to, undo.goes_up(), swing)? }
                }
                open.doors.iter_mut().filter(|d| d.1 != Pick::Account && (!grid::on_shelf(d.1) || d.1 == Pick::Grid(Touch::Undo))).for_each(|d| d.0.x += by);
                open.glow(None, false)?;
            }
        }
        open.grips((w, h), swing)
    }

    /// What stands at the top of the pill's panel goes with it, on the swing the pill was just given.
    pub(in crate::bar) fn start_rides(&mut self) -> Result<()> {
        let at = self.panel_at(Panel::Home);
        let Some(mut open) = self.start.take_if(|open| open.glass.is_none()) else { return Ok(()) };
        let glass = self.glass_of(Panel::Home);
        let followed = if open.held() { glass.follow(at) } else { Ok(()) };
        let rides = followed.and_then(|_| self.ride(&mut open, (at.w, at.h), glass.swing()));
        self.start = Some(open);
        rides?;
        self.card_rides(self.glass_of(Panel::Home).swing())?;
        self.stem_follows()
    }

    /// The menu is back in its place, saying `was` before: in the pill, what its panel says gives way to a list or
    /// comes back, and the glass takes the height of what shows.
    pub(super) fn put_back(&mut self, mut open: Open, was: List) -> Result<()> {
        open.follow(side::TYPED);
        let (own, is, blocks) = (open.glass.is_some(), open.page.list, open.grid.is_some());
        self.start = Some(open);
        if blocks && was != is {
            self.lay()?;
            return if own { Ok(()) } else { self.start_rides() };
        }
        if own || was == is {
            return Ok(());
        }
        match (was, is) {
            (List::Row, _) => leave(self.home.stand.visual())?,
            (_, List::Row) => arrive(self.home.stand.visual())?,
            _ => {}
        }
        self.lay()?;
        self.start_rides()
    }

    /// Whether that point is on the field of a menu that is part of the pill's panel, which is at `at`.
    pub(in crate::bar) fn on_field(&self, at: Shape, x: f32, y: f32) -> bool {
        let edge = self.home_wide().1;
        self.start_in_pill() && x >= at.x + edge && x < at.x + at.w - edge && y >= at.y + edge && y < at.y + edge + self.px(FIELD)
    }

    /// Paint the field's line, and take the caret to its end.
    pub(super) fn write(&self, open: &Open) -> Result<()> {
        written(&open.line.surface, &open.caret, &open.writing, &open.field, crate::say("Search apps, files and settings", "Busca aplicaciones, archivos y ajustes"), self.screen.scale)?;
        open.caret.blink()
    }

    /// What is typed is for the menu's field, or for something else of the same panel: only one caret is seen.
    pub(in crate::bar) fn start_caret(&self, on: bool) -> Result<()> {
        match &self.start {
            Some(open) if on => open.caret.blink(),
            Some(open) => open.caret.fade(0.0),
            None => Ok(()),
        }
    }
}
