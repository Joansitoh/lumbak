//! Windows 7's menu as it comes, piece by piece: the dark side with the links, the white pane over it, "All Programs", the box
//! to search in, the buttons, and the user's picture half out of its top. And the menu as it goes.
use super::*;

/// What its pieces go by while it is made.
struct Making<'a> {
    painter: &'a Painter,
    scale: f32,
    cut: &'static Cut,
    /// The menu, and what holds all of it.
    w: f32,
    h: f32,
    body: &'a Rise,
    /// Where the dark side begins; the white pane, and its band at the foot.
    left: f32,
    sheet: Shape,
    band: Shape,
    /// What is on the glass is written with.
    word: &'a Text,
    /// Those that only have to stay.
    plates: Vec<Plate>,
}

fn put(on: &View, what: &Surface, x: f32, y: f32) -> Result<()> {
    what.place(x, y)?;
    on.visual().Children()?.InsertAtTop(what.visual())
}

impl Making<'_> {
    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// All of the menu, for some of it to come and go together.
    fn view(&self) -> Result<View> {
        let view = View::new(self.painter, self.w, self.h)?;
        view.visual().SetOpacity(1.0)?;
        self.body.hold(view.visual())?;
        Ok(view)
    }

    fn plate(&mut self, on: &View, at: Shape, tint: Color) -> Result<&Plate> {
        let plate = Plate::new(self.painter, at, tint)?;
        on.visual().Children()?.InsertAtTop(plate.visual())?;
        Ok(self.plates.push_mut(plate))
    }

    fn lights(&self, on: &View, coat: &'static Coat) -> Result<Light> {
        let light = light(self.painter, self.scale, coat)?;
        light.plates.iter().try_for_each(|p| on.visual().Children()?.InsertAtTop(p.visual()))?;
        Ok(light)
    }

    /// The dark side: where each link is, with a line after some, and their light. (At the top edge the picture has the bar over it:
    /// it stands in the menu, and all under it.)
    fn dark(&mut self) -> Result<(View, Vec<Shape>, Light)> {
        let (left, w, splits) = (self.left, self.w, self.cut.splits);
        let side = self.view()?;
        let lit = self.lights(&side, self.cut.lit)?;
        let down = if self.body.hangs() { 32.0 } else { 0.0 };
        let links = (0..self.cut.links.len()).map(|i| Shape { x: left + self.px(3.0), y: self.px(middle(i, splits) + down) - self.px(HIGH / 2.0), w: w - left - self.px(3.0 + 6.0), h: self.px(HIGH), r: self.px(3.0) }).collect();
        for i in splits {
            let y = self.px((middle(*i, splits) + middle(i + 1, splits)) / 2.0 + down);
            for (n, tint) in [ink(110, 0x000000), ink(46, 0xD8E8F8)].into_iter().enumerate() {
                self.plate(&side, Shape { x: left + self.px(15.0), y: y + n as f32, w: w - left - self.px(15.0 + 13.0), h: 1.0, r: 0.0 }, tint)?;
            }
        }
        Ok((side, links, lit))
    }

    /// The white pane, over that: it is the one that widens. (Without a band, it is a line that isn't seen at the pane's foot.)
    fn white(&self) -> Result<[Plate; 4]> {
        let (cut, sheet, band) = (self.cut, self.sheet, self.band);
        let foot = if cut.band { FOOT } else { [CLEAR; 2] };
        let pane = [
            Plate::new(self.painter, Shape { x: sheet.x - 1.0, y: sheet.y - 1.0, w: sheet.w + 2.0, h: sheet.h + 2.0, r: sheet.r + 1.0 }, cut.rim[0])?,
            Plate::new(self.painter, sheet, WHITE)?,
            Plate::new(self.painter, band, foot[0])?,
            Plate::new(self.painter, Shape { h: 1.0, r: 0.0, ..band }, foot[1])?,
        ];
        pane[1].edge(1.0, cut.rim[1])?;
        pane.iter().try_for_each(|p| self.body.hold(p.visual()))?;
        Ok(pane)
    }

    /// Its columns: the first programs, all of them, and what is found.
    fn columns(&self) -> Result<[Pane; 3]> {
        let (cut, sheet) = (self.cut, self.sheet);
        let wide = |sheet: f32| sheet - 2.0 * self.px(AIR);
        let room = Room { wide: wide(sheet.w), columns: 1, cell: (0.0, 0.0), row: self.px(ROW), label: self.px(HEAD), round: self.px(3.0), high: self.h - self.px(cut.rest) };
        let made = |room: Room| -> Result<Pane> {
            let mut pane = Pane::new(self.painter, (sheet.x + self.px(AIR), sheet.y + self.px(AIR)), room, CLEAR, self.px(2.0))?;
            pane.light = light(self.painter, self.scale, cut.hot)?;
            pane.light.plates.iter().try_for_each(|p| pane.roll.hold(p.visual()))?;
            pane.thumb.tint(ink(90, 0))?;
            Ok(pane)
        };
        let tall = if cut.band { self.px(BAND) } else { 0.0 };
        let all = [
            made(room)?,
            made(Room { row: self.px(SMALL), ..room })?,
            made(Room { wide: if cut.band { wide(self.w - 2.0 * self.px(INSIDE)) } else { room.wide }, row: self.px(FOUND), high: sheet.h - tall - 2.0 * self.px(AIR), ..room })?,
        ];
        for (pane, shown) in all.iter().zip([1.0, 0.0, 0.0]) {
            pane.view.visual().SetOpacity(shown)?;
            self.body.hold(pane.view.visual())?;
        }
        Ok(all)
    }

    /// "All Programs", under a line, or "Back"; where that is, and its light.
    fn turn(&mut self, name: &Text) -> Result<(View, Shape, Light, [Surface; 2])> {
        let (cut, sheet) = (self.cut, self.sheet);
        let under = self.view()?;
        let turn = Shape { x: sheet.x + self.px(AIR), y: self.band.y - self.px(AIR) - self.px(TURN), w: sheet.w - 2.0 * self.px(AIR), h: self.px(TURN), r: self.px(3.0) };
        self.plate(&under, Shape { x: sheet.x + self.px(12.0), y: turn.y - self.px(4.0), w: sheet.w - self.px(24.0), h: 1.0, r: 0.0 }, RULE)?;
        let turned = self.lights(&under, cut.hot)?;
        let pen = if cut.band { name.clone() } else { Text::named(self.painter, "Segoe UI", self.px(12.0), 700, INK)? };
        let says = |what: &str, sign: &str| -> Result<Surface> {
            let (on, side) = (Surface::new(self.painter, turn.w as u32, turn.h as u32)?, self.px(12.0));
            on.paint(|dc| {
                logo(dc, sign, (self.px(6.0), ((turn.h - side) / 2.0).round()), side, INK)?;
                pen.draw(dc, what, self.px(cut.names[0]), ((turn.h - pen.measure(what)?.1) / 2.0).round(), f32::MAX)
            })?;
            put(&under, &on, turn.x, turn.y)?;
            Ok(on)
        };
        let says = [says(crate::say("All Programs", "Todos los programas"), "M8 5L15 12L8 19z")?, says(crate::say("Back", "Atrás"), "M15 5L8 12L15 19z")?];
        says[1].visual().SetOpacity(0.0)?;
        Ok((under, turn, turned, says))
    }

    /// The box in the band: what it says with nothing typed, the magnifier and the cross, and the line for what is.
    fn searches(&mut self, still: &View) -> Result<(Shape, Surface, [Surface; 2], Surface, Plate)> {
        let (cut, sheet, painter) = (self.cut, self.sheet, self.painter);
        let field = if cut.band {
            Shape { x: self.px(INSIDE + 12.0), y: self.band.y + ((self.px(BAND) - self.px(BOX)) / 2.0).round(), w: sheet.w - self.px(28.0), h: self.px(BOX), r: self.px(1.0) }
        } else {
            Shape { x: sheet.x - 1.0, y: sheet.y + sheet.h + self.px(UNDER), w: sheet.w + 2.0, h: self.px(BOX), r: self.px(2.0) }
        };
        self.plate(still, field, WHITE)?.edge(1.0, ink(255, 0xA9B5C6))?;
        let hint = flyout::words(painter, &Text::leaning(painter, self.px(12.0), GREY)?, if cut.band { crate::say("Search programs and settings", "Buscar programas y ajustes") } else { crate::say("Start Search", "Iniciar búsqueda") })?;
        put(still, &hint, field.x + self.px(8.0), field.y + ((field.h - hint.size().1 as f32) / 2.0).round())?;
        let end = |sign: &str, size: f32| -> Result<Surface> {
            let on = flyout::words(painter, &Text::plain_glyphs(painter, self.px(size), BLUE)?, sign)?;
            let (sw, sh) = (on.size().0 as f32, on.size().1 as f32);
            put(still, &on, field.x + field.w - self.px(BOX / 2.0) - (sw / 2.0).round(), field.y + ((field.h - sh) / 2.0).round())?;
            Ok(on)
        };
        let ends = [end("\u{E721}", 13.0)?, end("\u{E711}", 8.0)?];
        ends[1].visual().SetOpacity(0.0)?;
        let line = Surface::new(painter, (field.w - self.px(8.0) - self.px(BOX)) as u32, field.h as u32)?;
        put(still, &line, field.x + self.px(8.0), field.y)?;
        let caret = Plate::new(painter, Shape { x: -self.px(3.0), y: self.px(4.0), w: self.px(1.0), h: field.h - 2.0 * self.px(4.0), r: 0.0 }, INK)?;
        line.visual().Children()?.InsertAtTop(caret.visual())?;
        Ok((field, hint, ends, line, caret))
    }

    /// The button that shuts down, with its arrow in it; or, each by itself, the one that sleeps, the one that locks and the arrow.
    /// On the line of the box.
    fn buttons(&mut self, still: &View, field: Shape, sign: &Text) -> Result<([Shape; 3], Light, Surface)> {
        let (cut, word) = (self.cut, self.word);
        let says_shut = if cut.band { crate::say("Shut down", "Apagar") } else { "" };
        let shut = Shape { x: self.left + self.px(8.0), y: field.y, w: if cut.band { self.px(SHUT).max(word.measure(says_shut)?.0 + self.px(16.0)) } else { self.px(SLEEP) }, h: field.h, r: self.px(3.0) };
        let lock = Shape { x: shut.x + shut.w + self.px(BETWEEN), w: if cut.band { 0.0 } else { shut.w }, ..shut };
        let more = Shape { x: if cut.band { shut.x + shut.w } else { lock.x + lock.w + self.px(BETWEEN) }, w: self.px(ARROW), ..shut };
        let whole = Shape { w: more.x + more.w - shut.x, ..shut };
        for (at, coat) in if cut.band { vec![(whole, &DOOR)] } else { vec![(shut, &AMBER), (lock, &STEEL), (more, &STEEL)] } {
            let button = Plate::new(self.painter, at, CLEAR)?.coated(coat)?;
            still.visual().Children()?.InsertAtTop(button.visual())?;
            self.plates.push(button);
        }
        let pressed = self.lights(still, &PRESS)?;
        if cut.band {
            self.plate(still, Shape { x: more.x, y: more.y + 1.0, w: 1.0, h: more.h - 2.0, r: 0.0 }, ink(170, 0x1E3850))?;
        }
        let on = Surface::new(self.painter, whole.w as u32, whole.h as u32)?;
        on.paint(|dc| {
            let ((sw, sh), side) = (word.measure(says_shut)?, self.px(10.0));
            word.draw(dc, says_shut, ((shut.w - sw) / 2.0).round(), ((shut.h - sh) / 2.0).round(), f32::MAX)?;
            let sign = sign.tinted(WHITE);
            for (at, what) in [(shut, "\u{E7E8}"), (lock, "\u{E72E}")].into_iter().filter(|_| !cut.band) {
                let (gw, gh) = sign.measure(what)?;
                sign.draw(dc, what, at.x - shut.x + ((at.w - gw) / 2.0).round(), ((at.h - gh) / 2.0).round(), f32::MAX)?;
            }
            logo(dc, "M8 5L15 12L8 19z", (more.x - shut.x + ((more.w - side) / 2.0).round(), ((shut.h - side) / 2.0).round()), side, WHITE)
        })?;
        put(still, &on, shut.x, shut.y)?;
        Ok(([shut, more, lock], pressed, on))
    }

    /// The picture, half out of the menu's top: where it is, what it is in, and somebody, till it is read.
    fn portrait(&mut self) -> Result<(Shape, View, Surface)> {
        let (left, painter, side) = (self.left, self.painter, self.px(FACE));
        let framed = Shape { x: left + ((self.w - left - self.px(FRAMED)) / 2.0).round(), y: if self.body.hangs() { self.px(8.0) } else { -self.px(OUT) }, w: self.px(FRAMED), h: self.px(FRAMED), r: self.px(4.0) };
        let over = View::new(painter, framed.w, framed.h)?;
        over.place(framed.x, framed.y)?;
        let glass = Plate::new(painter, Shape { x: 0.0, y: 0.0, ..framed }, CLEAR)?.coated(self.cut.frame)?;
        over.visual().Children()?.InsertAtTop(glass.visual())?;
        self.plates.push(glass);
        let face = Surface::new(painter, side as u32, side as u32)?;
        face.paint(|dc| somebody(dc, side, [ink(255, 0xB4DDF4), ink(255, 0x2F7DBE)]))?;
        put(&over, &face, self.px((FRAMED - FACE) / 2.0), self.px((FRAMED - FACE) / 2.0))?;
        self.body.over(over.visual())?;
        Ok((framed, over, face))
    }
}

impl Bar {
    /// The menu comes. The pins are told, and what there is to find is being read ([`Bar::start`]).
    pub(in crate::bar::start) fn seven_open(&mut self, painter: &Painter, start: &mut Start, begun: Instant) -> Result<()> {
        let (scale, cut) = (self.screen.scale, self.cut());
        let px = move |v: f32| (v * scale).round();
        let word = Text::plain(painter, px(12.0), 400, WHITE)?;
        // As wide as the longest link needs, and as high as the pins.
        let left = px(INSIDE + SHEET);
        let mut w = px(cut.wide);
        for link in &cut.links[1..] {
            w = w.max(left + px(15.0) + word.measure(&link_name(link, ""))?.0 + px(17.0));
        }
        // (With the picture out of its top, that has to be on the screen too.)
        let tallest = self.tallest() - if self.screen.edge == Edge::Top { 0.0 } else { px(OUT) };
        let rest = px(cut.rest);
        let most = ((tallest - rest) / px(ROW)) as usize;
        let h = (rest + px(ROW) * rows(start.pins.len(), cut.rows.min(most), most) as f32).min(tallest);
        let at = Shape { r: px(6.0), ..self.on_foot(self.ten_foot(), 0.0, (w, h), 0.0) };
        let dye = self.flat.as_ref().ok_or(windows::Win32::Foundation::E_UNEXPECTED)?.dye();
        let body = dye.rise(painter, &self.screen, at, cut.ground)?;
        body.flush()?;

        let sheet = Shape { x: px(INSIDE), y: px(INSIDE), w: px(SHEET), h: h - px(INSIDE) - px(if cut.band { INSIDE } else { GLASS }), r: px(3.0) };
        let tall = if cut.band { px(BAND) } else { 0.0 };
        let band = Shape { y: sheet.y + sheet.h - tall.max(1.0), h: (tall - 1.0).max(1.0), x: sheet.x + 1.0, w: sheet.w - 2.0, r: if cut.band { px(2.0) } else { 0.0 } };
        let mut making = Making { painter, scale, cut, w, h, body: &body, left, sheet, band, word: &word, plates: Vec::new() };
        let (side, links, lit) = making.dark()?;
        let names = links.iter().zip(cut.links).map(|(at, link)| self.seven_link(painter, &word, &side, *at, &link_name(link, &start.user))).collect::<Result<Vec<_>>>()?;
        let pane = making.white()?;
        let [home, list, found] = making.columns()?;
        let pens = Pens { name: Text::plain(painter, px(12.0), 400, INK)?, typed: Text::plain(painter, px(12.0), 400, INK)?, sign: Text::plain_glyphs(painter, px(13.0), BLUE)? };
        let (under, turn, turned, says) = making.turn(&pens.name)?;
        let still = making.view()?;
        let (boxed, hint, ends, line, caret) = making.searches(&still)?;
        let (doors, pressed, sign) = making.buttons(&still, boxed, &pens.sign)?;
        let (framed, over, face) = making.portrait()?;
        let plates = making.plates;
        let mut seven = Seven {
            at, scale, cut, user: start.user.clone(), field: Field::default(), hurry: false, near: None, on: None, keyed: false, pens, word, home, list, all: false, open: Vec::new(), found, turn, turned, says, links, names, lit, pane,
            hint, ends, line, caret, boxed, doors, pressed, ways: None, framed, face, _kept: (plates, sign), side, under, over, _still: still, body,
        };
        self.seven_home(start, &mut seven)?;
        self.supply(painter, start, &mut seven.home, &seven.pens, 0.0, false)?;
        self.seven_write(&seven)?;
        self.seven_face(painter, &mut seven, false)?;
        seven.body.come(0.0)?;
        rise(seven.over.visual(), 0.0)?;
        self.seven = Some(seven);
        // (An orb that is out over the bar is over the menu's foot too.)
        if let Some(aero) = self.flat.as_ref().and_then(|f| f.aero.as_ref()) {
            aero.raise()?;
        }
        read_face(start.tell[1], px(FACE) as u32);
        start.opened(begun);
        self.lay()
    }

    /// The menu goes, for `to`, or stays if that is what it is.
    pub(in crate::bar) fn seven_away(&mut self, to: Option<Panel>) -> Result<()> {
        if let Some(seven) = self.seven.take_if(|_| to != Some(Panel::Start)) {
            seven.body.go()?;
            leave(seven.over.visual())?;
            self.bin(seven);
        }
        Ok(())
    }

    /// The words of a link, on `side`.
    pub(super) fn seven_link(&self, painter: &Painter, word: &Text, side: &View, at: Shape, says: &str) -> Result<Surface> {
        let (inset, room) = (self.px(12.0), at.w - self.px(12.0 + 8.0));
        let (w, h) = word.measure(says)?;
        let on = Surface::new(painter, w.min(room) as u32, h as u32)?;
        on.paint(|dc| word.draw(dc, says, 0.0, 0.0, room))?;
        on.place(at.x + inset, at.y + ((at.h - h) / 2.0).round())?;
        side.visual().Children()?.InsertAtTop(on.visual())?;
        Ok(on)
    }

    /// The user's picture as it was last read, over what was there. `late`: it is seen to come, if it is another.
    pub(super) fn seven_face(&mut self, painter: &Painter, seven: &mut Seven, late: bool) -> Result<()> {
        let mut read = FACE_READ.lock().unwrap_or_else(|e| e.into_inner());
        if !std::mem::take(&mut read.new) && late {
            return Ok(());
        }
        let Some(p) = &read.face else { return Ok(()) };
        let side = seven.px(FACE);
        let on = Surface::new(painter, side as u32, side as u32)?;
        on.paint(|dc| picture(dc, &p.bgra, (p.w, p.h), (0.0, 0.0), (side, side)))?;
        let inset = seven.px((FRAMED - FACE) / 2.0);
        on.place(inset, inset)?;
        seven.over.visual().Children()?.InsertAtTop(on.visual())?;
        if late {
            on.enter(0.0, 0.0)?;
        }
        self.bin(std::mem::replace(&mut seven.face, on));
        Ok(())
    }
}
