//! All that is painted in the window: its side, the page turned to and the buttons at the top.
use super::*;

/// The page turned to: its name, which stays, and what it holds, which rolls under it.
pub(super) struct Page {
    pub(super) head: Surface,
    pub(super) leaf: Leaf,
    pub(super) roll: Roll,
    /// How far it can roll.
    pub(super) most: f32,
}

/// All that is painted in the window, for its size and its monitor's scale.
pub(super) struct Body {
    pub(super) scale: f32,
    /// As macOS' own settings are, in its look.
    pub(super) mac: bool,
    pub(super) size: (f32, f32),
    pub(super) texts: [Text; 7],
    // In the order they go.
    /// Under the name of the page chosen, and the line beside it.
    pub(super) marks: [Plate; 2],
    /// A new version waits, on the page where it is told.
    pub(super) waits: Plate,
    /// The lights over the pages' names and over the two buttons at the top.
    pub(super) lights: [Light; 2],
    /// Where the page is, when it is longer than its place.
    pub(super) thumb: Plate,
    pub(super) page: Page,
    pub(super) view: View,
    pub(super) tops: Surface,
    /// In macOS' look, the signs in its circles: they come out under the pointer.
    pub(super) signs: Surface,
    /// The side's words, by themselves for [`Sheet::reword`]; and the side, which holds them.
    pub(super) names: Surface,
    pub(super) side: Surface,
    pub(super) seek: seek::Line,
}

/// The ways of writing, in the order of `Pen`, for a monitor of that scale and a title that high.
pub(super) fn pens(painter: &Painter, scale: f32, title: f32) -> Result<[Text; 7]> {
    let px = |v: f32| (v * scale).round();
    Ok([
        Text::new(painter, px(title), 600, WHITE)?,
        Text::new(painter, px(13.0), 600, WHITE)?,
        Text::new(painter, px(12.5), 400, Color { A: 168, ..WHITE })?,
        Text::glyphs(painter, px(GLYPH), WHITE)?,
        Text::new(painter, px(11.5), 600, Color { A: 130, ..WHITE })?,
        Text::new(painter, px(13.0), 600, Color { A: 96, ..WHITE })?,
        Text::new(painter, px(12.5), 400, Color { A: 76, ..WHITE })?,
    ])
}

impl Body {
    pub(super) fn new(painter: &Painter, window: &Window, (tab, picked, doing): (usize, Option<&str>, &Doing), chosen: &Settings) -> Result<Body> {
        let high = if own_icons::PLAYS.load(Relaxed) { TALL } else { SIZE.1 };
        Self::sized(painter, window, (window.fit(SIZE.0, high), window.scale()), (tab, picked, doing), chosen)
    }

    /// Of that size and scale, which are the window's.
    pub(super) fn sized(painter: &Painter, window: &Window, (size, scale): ((f32, f32), f32), (tab, picked, doing): (usize, Option<&str>, &Doing), chosen: &Settings) -> Result<Body> {
        let px = |v: f32| (v * scale).round();
        let ((w, h), side, mac) = (size, px(SIDE), chosen.look == settings::Look::Macos);
        let texts = pens(painter, scale, 19.0)?;
        let side_there = Surface::new(painter, side as u32, h as u32)?;
        side_there.paint(|dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, w: side, h, r: 0.0 }, Color { A: 70, R: 0, G: 0, B: 0 })?;
            fill(dc, seek::place(scale, mac), Color { A: 26, ..WHITE })
        })?;
        window.hold(side_there.visual())?;
        let names = names(painter, &texts, (scale, mac), &side_there)?;
        // (macOS' is full of the accent, under the words, and has no line.)
        let marks = [Plate::new(painter, item(tab, scale, mac), if mac { accent::faint(macos::CHOSEN) } else { Color { A: 28, ..WHITE }.into() })?, Plate::new(painter, line(tab, scale, mac), if mac { Color::default().into() } else { accent::LIVE })?];
        for mark in &marks {
            let all = side_there.visual().Children()?;
            if mac { all.InsertAtBottom(mark.visual())? } else { all.InsertAtTop(mark.visual())? }
            if tab == Sheet::FOUND { mark.visual().SetOpacity(0.0)?; }
        }
        let waits = Plate::new(painter, sign_of_new(scale, mac), accent::LIVE)?.hidden()?;
        waits.show(if crate::program::update::waits().is_some() { 1.0 } else { 0.0 }, 1)?;
        side_there.visual().Children()?.InsertAtTop(waits.visual())?;
        let seek = seek::Line::new(painter, &side_there, scale, mac)?;

        let view = View::new(painter, w - side, h - px(HEAD))?;
        view.place(side, px(HEAD))?;
        window.hold(view.visual())?;
        let thumb = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: px(2.0) }, Color { A: 90, ..WHITE })?;
        thumb.visual().SetOpacity(0.0)?;
        window.hold(thumb.visual())?;
        // The buttons at the top, which stay while the pages turn.
        let (tops, signs) = if mac { macos::circles(painter, scale)? } else {
            let (tops, signs) = (Surface::new(painter, px(2.0 * TOP.0) as u32, px(TOP.1) as u32)?, Text::glyphs(painter, px(10.0), WHITE)?);
            tops.paint(|dc| {
                ["\u{E921}", "\u{E8BB}"].iter().enumerate().try_for_each(|(n, sign)| {
                    let (gw, gh) = signs.measure(sign)?;
                    signs.draw(dc, sign, (px(TOP.0) * n as f32 + (px(TOP.0) - gw) / 2.0).round(), ((px(TOP.1) - gh) / 2.0).round(), f32::MAX)
                })
            })?;
            tops.place(w - px(CORNER + 2.0 * TOP.0), px(CORNER))?;
            (tops, Surface::new(painter, 1, 1)?)
        };
        window.hold(tops.visual())?;
        let lights = [Light::new(painter, &side_there)?, Light::new(painter, &tops)?];
        let page = Page::new(painter, window, &view, &texts, (scale, size), (tab, picked, doing), chosen)?;
        let body = Body { scale, mac, size, texts, marks, waits, lights, thumb, page, view, tops, signs, names, side: side_there, seek };
        body.fades()?;
        body.show_thumb()?;
        Ok(body)
    }

    /// All that is seen of it but the page's thumb.
    pub(super) fn parts(&self) -> [&Surface; 4] {
        [&self.side, &self.tops, &self.page.head, &self.page.leaf.back]
    }

    pub(super) fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// Where one of the two buttons at the top is, in the window.
    pub(super) fn top(&self, n: usize) -> Shape {
        if self.mac {
            return macos::circle(1 - n, self.scale);
        }
        Shape { x: self.size.0 - self.px(CORNER + 2.0 * TOP.0) + self.px(TOP.0) * n as f32, y: self.px(CORNER), w: self.px(TOP.0), h: self.px(TOP.1), r: self.px(10.0) }
    }

    /// What can be clicked at that point.
    pub(super) fn at(&self, x: f32, y: f32) -> Option<Place> {
        // (A circle is small: what is around it is its own too.)
        let more = if self.mac { self.px(4.0) } else { 0.0 };
        let around = |s: Shape| Shape { x: s.x - more, y: s.y - more, w: s.w + 2.0 * more, h: s.h + 2.0 * more, r: 0.0 };
        if let Some(n) = (0..2).find(|n| around(self.top(*n)).has(x, y)) {
            return Some(Place::Top(n));
        }
        if seek::place(self.scale, self.mac).has(x, y) {
            return Some(Place::Seek);
        }
        if x < self.px(SIDE) {
            return (0..entries().len()).find(|n| item(*n, self.scale, self.mac).has(x, y)).map(Place::Side);
        }
        let (x, down) = (x - self.px(SIDE), y - self.px(HEAD));
        (down >= 0.0).then(|| self.page.leaf.spots.iter().position(|(s, _)| s.has(x, down + self.page.roll.to())).map(Place::Page))?
    }

    /// Around the knob of the slider at `track`. (No other knob is as big, and that one is on its track.)
    pub(super) fn halo(&self, track: Shape) -> Shape {
        let leaf = &self.page.leaf;
        let knob = leaf.plates.iter().map(|p| p.0.to()).chain(leaf.cards.iter().flat_map(icons::Card::plates)).chain(leaf.widgets.iter().flat_map(widgets::Card::plates)).find(|at| at.w == self.px(KNOB) && at.y >= track.y && at.y < track.y + track.h).unwrap_or(track);
        let more = self.px(6.0);
        Shape { x: knob.x - more, y: knob.y - more, w: knob.w + 2.0 * more, h: knob.h + 2.0 * more, r: knob.r + more }
    }

    /// The light is over that place, pressed or not, and over no other.
    pub(super) fn shine(&mut self, on: Option<(Place, bool)>) -> Result<()> {
        let at = |n| match on {
            Some((Place::Seek, pressed)) if n == 0 => Some((seek::place(self.scale, self.mac), pressed)),
            Some((Place::Side(i), pressed)) if n == 0 => Some((item(i, self.scale, self.mac), pressed)),
            Some((Place::Top(i), pressed)) if n == 1 => {
                let (at, first) = (self.top(i), self.top(if self.mac { 1 } else { 0 }));
                Some((Shape { x: at.x - first.x, y: 0.0, ..at }, pressed))
            }
            // (The slider's is a ring around its knob.)
            Some((Place::Page(i), pressed)) if n == 2 => self.page.leaf.spots.get(i).map(|(at, act)| (if matches!(act, Act::Slide(_)) { self.halo(*at) } else { *at }, pressed)),
            _ => None,
        };
        let (side, top, page) = (at(0), at(1), at(2));
        let held = matches!(on, Some((Place::Page(i), true)) if matches!(self.page.leaf.spots.get(i), Some((_, Act::Slide(_)))));
        if self.mac {
            self.signs.fade(top.is_some() as u8 as f32)?;
        }
        self.lights[0].go(side, self.scale, false)?;
        self.lights[1].go(top, self.scale, false)?;
        self.page.leaf.light.go(page, self.scale, held)
    }

    /// Where the page is, at the window's edge: nothing if all of it shows.
    pub(super) fn show_thumb(&self) -> Result<()> {
        let (most, high) = (self.page.most, self.size.1 - self.px(HEAD) - self.px(12.0));
        if most > 0.0 {
            let h = (high * high / (high + most)).round();
            let y = self.px(HEAD) + ((high - h) * self.page.roll.to() / most).round();
            self.thumb.go(Shape { x: self.size.0 - self.px(9.0), y, w: self.px(3.0), h, r: self.px(1.5) })?;
        }
        self.thumb.fade(if most > 0.0 { 1.0 } else { 0.0 })
    }

    /// Roll to have `down` px of the page over its place's top, as far as there is page.
    /// What goes on past the window's foot, or under its head, fades there.
    pub(super) fn fades(&self) -> Result<()> {
        let shown = self.size.1 - self.px(HEAD);
        self.view.fades(&self.page.roll, self.page.most + shown, shown, self.px(SOFT))
    }

    pub(super) fn roll(&mut self, down: f32) -> Result<()> {
        self.page.roll.go(down.clamp(0.0, self.page.most).round())?;
        self.show_thumb()
    }
}

impl Page {
    pub(super) fn new(painter: &Painter, window: &Window, view: &View, texts: &[Text; 7], (scale, size): (f32, (f32, f32)), (tab, picked, doing): (usize, Option<&str>, &Doing), chosen: &Settings) -> Result<Page> {
        let px = |v: f32| (v * scale).round();
        let (wide, high) = (size.0 - px(SIDE), size.1 - px(HEAD));
        let entry = entry(tab);
        let mac = chosen.look == settings::Look::Macos;
        let head = Surface::new(painter, (wide - if mac { 0.0 } else { px(CORNER + 2.0 * TOP.0) }) as u32, px(HEAD) as u32)?;
        let mut plan = Plan::new(texts, scale);
        // (macOS has the page's sign beside its name.)
        let badge = (mac && entry.tab != Tab::Found).then(|| Shape { x: px(EDGE), y: px(30.0), w: px(42.0), h: px(42.0), r: px(10.0) });
        let from = badge.map_or(px(EDGE), |at| at.x + at.w + px(14.0));
        plan.word(Pen::Title, entry.name, from, px(if mac { 41.0 } else { 38.0 }), f32::MAX)?;
        plan.word(Pen::Dim, entry.about, from, px(64.0), head.size().0 as f32 - from)?;
        let big = Text::glyphs(painter, px(22.0), WHITE)?;
        head.paint(|dc| {
            badge.map_or(Ok(()), |at| macos::badge(dc, &big, &entry, at))?;
            plan.paint_words(dc)?;
            if entry.tab != Tab::Lumbi { return Ok(()) }
            super::widget::lumbi::alpha(dc, &texts[Pen::Small as usize], (from + plan.wide(Pen::Title, entry.name)?, px(if mac { 41.0 } else { 38.0 })), scale)
        })?;
        head.place(px(SIDE), 0.0)?;
        window.hold(head.visual())?;

        let mut plan = Plan { picked: picked.map(str::to_string), doing: Some(doing), ..Plan::new(texts, scale) };
        let end = plan.page(entry.tab, chosen, wide)?.max(high);
        let paper = paper(&plan, end);
        let leaf = Leaf::new(painter, plan, wide, paper)?;
        let roll = view.roll()?;
        roll.hold(leaf.back.visual())?;
        Ok(Page { head, leaf, roll, most: end - high })
    }
}

/// How high what the page itself paints is, of all that ends at `end`: what is on cards is painted on them.
pub(super) fn paper(plan: &Plan, end: f32) -> f32 {
    plan.icons.as_ref().map_or(end, |icons| icons.paper.min(end))
}
