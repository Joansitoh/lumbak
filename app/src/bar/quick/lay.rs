//! The quick settings laid out: what there is of each section, where it goes, and the pieces it is made of.
use super::tiles::{hint, hollow};
use super::*;

/// The panel while it is laid out: what all its parts go by, and the pieces so far.
pub(super) struct Layout<'a> {
    pub bar: &'a Bar,
    pub painter: &'a Painter,
    pub q: &'a Quick<'a>,
    pub style: Rc<Style>,
    pub laying: Laying<'a>,
    /// How round corners are: on a flat bar every one is square.
    pub soft: f32,
    pub loose: bool,
    /// The tiles are being edited; and whether they can be.
    pub editing: bool,
    pub edits: bool,
    /// What a new version has to say, and the button it has.
    pub offer: Option<(String, Option<&'static str>)>,
    /// The tiles, wide and small, and those there are to add.
    mine: &'a [Vec<Tile>; 2],
    more: Vec<Tile>,
    /// The one in the hand: how far it is from its place, and what part of it is held.
    hand: Option<(Tile, (f32, f32), (f32, f32))>,
}

impl Bar {
    /// The panel shows this. Open, what is new comes in, what is gone fades out, and the rest slide as
    /// the glass takes the new height, on the glass's own springs.
    pub fn quick(&mut self, painter: &Painter, q: &Quick) -> Result<()> {
        // (One this PC no longer has what it is about of is left.)
        self.quick.view = self.quick.view.filter(|tile| !self.quick.editing && q.state.views(*tile));
        if self.quick.view != Some(Tile::Mail) {
            self.quick.mail.shut();
        }
        if self.quick.view != Some(Tile::Vault) {
            self.quick.vault.shut();
        }
        if let Some(tile) = self.quick.view {
            return self.subview(painter, q, tile);
        }
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        self.restyle(painter)?;
        let style = self.quick.style.clone();
        let theme = style.theme;
        // Closed, nobody sees it: everything is in its place at once.
        let shows = self.open == Some(Panel::Quick);

        // What there is, and where it all goes.
        let chosen = &self.chosen.quick_sections;
        let edits = chosen.contains(&Section::Wide) || chosen.contains(&Section::Small);
        let editing = self.quick.editing && edits;
        let ordered = theme.ordered(chosen);
        // (In the edit mode the tiles are where they were, among the sliders; and there is the foot, for the way out.)
        let sections: Vec<Section> = if editing { ordered.into_iter().filter(|s| *s != Section::Foot).chain([Section::Foot]).collect() } else { ordered };
        let mut mine = [&self.chosen.quick_wide, &self.chosen.quick_small].map(|all| q.state.there(all));
        // One in the hand has its place among the rest. (If they are others by now, it is let go.)
        _ = self.quick.taken.take_if(|taken| !editing || taken.was != mine);
        let mut more = if editing { q.state.spare(chosen, &self.chosen.quick_wide, &self.chosen.quick_small) } else { Vec::new() };
        let mut many = [mine[0].len(), mine[1].len(), more.len()];
        if let Some(taken) = &mut self.quick.taken {
            mine = taken.lists();
            more.retain(|tile| !mine.iter().any(|all| all.contains(tile)));
            // (What it leaves is as long as it was until it is let go: shorter, all would go from under the pointer, and it would be
            // over another place, and then over this one again.)
            for (of, now) in mine.iter().enumerate() {
                taken.most[of] = taken.most[of].max(now.len());
                many[of] = if now.is_empty() { 0 } else { taken.most[of] };
            }
        }
        let hand = self.quick.taken.as_ref().filter(|taken| taken.moves).map(|taken| (taken.tile, taken.off, taken.grip));
        // (Screens are told apart by name when there are several.)
        let named = q.screens.len() > 1;
        let sliders: Vec<bool> = q.sound.iter().map(|_| false).chain(q.screens.iter().map(|_| named)).collect();
        let room = self.quick.low.map_or(f32::MAX, px).min(self.tallest());
        // (Not while the tiles are edited: then it is about them.)
        let offer = crate::program::update::row().filter(|_| !editing);
        let asked = Asked {
            sections: &sections,
            offer: offer.is_some(),
            wide: many[0],
            sliders: &sliders,
            small: many[1],
            page: self.quick.page,
            edits: editing,
            more: many[2],
            shelf: self.quick.shelf,
            most: room,
        };
        let lay = |asked: &Asked| panel::lay(theme, px(WIDE), scale, asked);
        // (With the clock in the pill, the month is under it all.)
        // (How high they are at the least, and by themselves.)
        let own = |sections: &[Section]| [0.0, f32::MAX].map(|most| lay(&Asked { sections, most, ..asked }).high).into();
        // (In a screen too low for both the small tiles make room for it.)
        let short: Vec<Section> = sections.iter().copied().filter(|section| *section != Section::Small || editing).collect();
        let without = self.joint.fits([own(&sections), own(&short)], (self.month_rest(), room), shows, px);
        let (month, left) = self.month_under();
        let asked = if without && month > 0.0 && (self.screen.hangs() || !self.joint.folded()) { Asked { sections: &short, ..asked } } else { asked };
        let laid = lay(&Asked { most: room - left, ..asked });
        // The small ones of another page come from its side.
        let turned = if self.quick.parts.iter().any(|p| matches!(&p.key, Key::Tile(tile, Form::Small) if mine[1].iter().skip(laid.page * laid.each).take(laid.each).any(|t| t == tile))) { 0.0 } else { laid.page as f32 - self.quick.shown as f32 };
        let turned = turned.clamp(-1.0, 1.0) * px(24.0);
        let racked = (laid.shelf as f32 - self.quick.racked as f32).clamp(-1.0, 1.0) * px(24.0);
        (self.quick.page, self.quick.shown) = (laid.page, laid.page);
        (self.quick.editing, self.quick.shelf, self.quick.racked) = (editing, laid.shelf, laid.shelf);

        let old = std::mem::take(&mut self.quick.parts);
        let laying = Laying { stand: &self.quick.stand, old, parts: Vec::new(), signs: Vec::new(), spots: Vec::new() };
        let mut layout = Layout { bar: self, painter, q, style, laying, soft: self.soft(), loose: self.is_loose(), editing, edits, offer, mine: &mine, more, hand };
        for (what, at) in laid.places.iter().copied().chain(layout.held_away(&laid.places)) {
            match what {
                What::Offer => layout.offer(at)?,
                What::Wide(_) | What::Small(_) | What::More(_) => layout.tile(what, at)?,
                What::Hint => layout.line(Key::Hint, at, hint())?,
                What::Name(n) => layout.name(n, at)?,
                What::Playing => {
                    let at = layout.shape(at, 0.0);
                    self.disc(painter, &mut layout.laying, at)?;
                }
                What::Slider(n) => layout.slider(n, at, (shows, named))?,
                What::Empty(section) => layout.empty(section, at)?,
                What::Add => layout.line(Key::Add, at, crate::say("Add", "Añadir"))?,
                What::Pages => layout.dots(Key::Pages(laid.pages), at, (laid.pages, laid.page), Spot::Page)?,
                What::Shelves => layout.dots(Key::Shelves(laid.shelves), at, (laid.shelves, laid.shelf), Spot::Shelf)?,
                What::Foot => layout.foot(at.y)?,
            }
        }
        let Laying { old, parts, signs, spots, .. } = layout.laying;
        if editing {
            (self.quick.mine, self.quick.cells) = (mine, laid.places);
        }
        self.body_away();
        self.cloud(painter, &parts, laid.high + month)?;
        self.quick_settle(Told { old, parts, signs, spots, own: laid.high, high: laid.high + month, turned, racked, busy: q.leaving || editing })
    }
}

impl Layout<'_> {
    pub fn px(&self, v: f32) -> f32 {
        (v * self.bar.screen.scale).round()
    }

    /// From edge to edge of what is in it.
    pub fn inner(&self) -> f32 {
        self.px(WIDE) - 2.0 * self.px(EDGE)
    }

    fn shape(&self, at: Place, r: f32) -> Shape {
        Shape { x: at.x, y: at.y, w: at.w, h: at.h, r: self.px(r).min(at.w / 2.0).min(at.h / 2.0) * self.soft }
    }

    /// The tile that goes there, and its form. Of none: the room one in the hand has left.
    fn of(&self, what: What) -> Option<(Tile, Form)> {
        let (all, n, form) = match what {
            What::Wide(n) => (&self.mine[0], n, Form::Wide),
            What::Small(n) => (&self.mine[1], n, Form::Small),
            What::More(n) => (&self.more, n, Form::More),
            _ => return None,
        };
        all.get(n).map(|tile| (*tile, form))
    }

    fn is_held(&self, what: What) -> bool {
        self.hand.is_some_and(|(tile, ..)| self.of(what).is_some_and(|(one, _)| one == tile))
    }

    /// One in the hand is there even if its place is in a page that doesn't show.
    fn held_away(&self, places: &[(What, Place)]) -> Option<(What, Place)> {
        if places.iter().any(|(what, _)| self.is_held(*what)) {
            return None;
        }
        let [cards, small] = self.mine;
        let what = (0..cards.len()).map(What::Wide).chain((0..small.len()).map(What::Small)).chain((0..self.more.len()).map(What::More)).find(|what| self.is_held(*what))?;
        let theme = self.style.theme;
        Some((what, Place { x: 0.0, y: 0.0, w: 0.0, h: self.px(if matches!(what, What::Wide(_)) { theme.wide.high } else { theme.small.high }) }))
    }

    /// A line in small letters.
    fn line(&mut self, key: Key, at: Place, what: &str) -> Result<()> {
        let at = Shape { h: self.px(NAMED + 2.0), ..self.shape(at, 0.0) };
        self.laying.piece(key, at, |dc| self.style.state.draw(dc, what, 0.0, 0.0, at.w)).map(drop)
    }

    /// The new version there is, with its button.
    fn offer(&mut self, at: Place) -> Result<()> {
        let Some((said, button)) = &self.offer else { return Ok(()) };
        let (style, soft) = (self.style.clone(), self.soft);
        let face = &style.name;
        let at = self.shape(at, if self.loose { 22.0 } else { 14.0 });
        if self.loose {
            self.bar.slab(self.painter, &mut self.laying, loose::FEET, at)?;
        }
        let (pad, high, air) = (self.px(14.0), self.px(30.0), self.px(8.0));
        let ink = face.tinted(style.on);
        let (_, th) = face.measure(said)?;
        let key = match button {
            Some(what) => {
                let (w, h) = ink.measure(what)?;
                let wide = w.ceil() + 2.0 * pad;
                let edge = ((at.h - high) / 2.0).round();
                Some((*what, (w, h), Shape { x: at.w - edge - wide, y: edge, w: wide, h: high, r: high / 2.0 * soft }))
            }
            None => None,
        };
        // (Anywhere else on it leads to where more is told of it.)
        self.laying.spots.push((at, Spot::Updates));
        if let Some((.., key)) = key {
            self.laying.spots.push((Shape { x: at.x + key.x, y: at.y + key.y, ..key }, Spot::Update));
        }
        let end = key.map_or(at.w, |(.., key)| key.x) - air;
        self.laying.piece(Key::Offer(said.clone(), *button), at, |dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, ..at }, Color { A: 64, ..style.shade })?;
            face.draw(dc, said, pad, ((at.h - th) / 2.0).round(), end - pad)?;
            let Some((what, (w, h), key)) = key else { return Ok(()) };
            fill(dc, key, style.shade)?;
            ink.draw(dc, what, key.x + ((key.w - w) / 2.0).round(), key.y + ((key.h - h) / 2.0).round(), f32::MAX)
        }).map(drop)
    }

    /// In the hand a tile is as big as one of its kind (one alone in its row is as two), and held by the same point of it, whatever its
    /// shape. The second: how far that leaves its corner from where it was held. (Where it is goes by the panel: `quick_settle`.)
    fn placed(&self, tile: Tile, at: Shape, across: usize) -> (Shape, (f32, f32)) {
        match self.hand {
            Some((of, off, grip)) if of == tile => {
                let gap = self.px(GAP);
                let w = ((self.inner() + gap) / across as f32).round() - gap;
                (Shape { x: 0.0, y: 0.0, w, ..at }, ((off.0 - grip.0 * w).round(), (off.1 - grip.1 * at.h).round()))
            }
            _ => (at, (0.0, 0.0)),
        }
    }

    fn tile(&mut self, what: What, at: Place) -> Result<()> {
        let Some((one, form)) = self.of(what) else { return Ok(()) };
        let (style, soft, loose, q) = (self.style.clone(), self.soft, self.loose, self.q);
        let scale = self.bar.screen.scale;
        let px = |v: f32| (v * scale).round();
        let tiles = style.tiles(form);
        let round = tiles.round;
        let (at, by) = self.placed(one, self.shape(at, round), tiles.columns);
        if loose {
            self.bar.slab_of(self.painter, &mut self.laying, one, at)?;
        }
        self.bar.tile_as(self.painter, &mut self.laying, q, (one, form), at, by)?;
        if self.is_held(what) {
            return Ok(());
        }
        let views = q.state.views(one);
        let spot = match q.state.does(one) {
            _ if form == Form::More => Spot::Add(one),
            _ if self.editing => Spot::Hold(one),
            // (It has no room for an arrow: what switches it is in its subview.)
            Does::Switch(_) if views && !tiles.tells() => Spot::View(one),
            _ => Spot::Tile(one),
        };
        let spots = &mut self.laying.spots;
        if tiles.form == theme::Form::Under {
            // (The light goes over its box, and its name answers too.)
            let high = at.h - px(style::NAMED);
            spots.push((Shape { h: high, r: px(round).min(high / 2.0) * soft, ..at }, spot));
            spots.push((Shape { y: at.y + high, h: at.h - high, ..at }, spot));
        } else if loose && views && tiles.tells() {
            // (Its circle switches it, and the rest of it tells more.)
            let (circle, pad) = (px(tiles.circle), px(tiles.pad));
            spots.push((at, Spot::View(one)));
            spots.push((Shape { x: at.x + pad, y: at.y + ((at.h - circle) / 2.0).round(), w: circle, h: circle, r: circle / 2.0 * soft }, spot));
        } else {
            spots.push((at, spot));
        }
        if self.editing && form != Form::More {
            self.cross(one, at)?;
        } else if form != Form::More && views && tiles.tells() && !loose {
            // (Over the tile, around its arrow.)
            let (x, _) = style::arrow_at(&style, tiles, at);
            let (side, high) = ((2.0 * (at.x + at.w - px(4.0) - x)).round(), if tiles.form == theme::Form::Above { px(OPENS) } else { at.h - px(8.0) });
            spots.push((Shape { x: at.x + at.w - px(4.0) - side, y: at.y + px(4.0), w: side, h: high, r: (at.r - px(4.0)).clamp(0.0, side / 2.0) }, Spot::View(one)));
        }
        Ok(())
    }

    /// The cross at a tile's corner: dark on light, on whatever the tile is.
    fn cross(&mut self, one: Tile, tile: Shape) -> Result<()> {
        let (out, round, side, soft) = (self.px(OUT), self.px(ROUND), self.px(CROSS), self.soft);
        // (Never out of the panel, however near its edge the tile is.)
        let at = Shape { x: (tile.x - out).max(round), y: tile.y - out, w: side, h: side, r: self.px(CROSS / 2.0) * soft };
        self.laying.spots.push((Shape { x: at.x - round, y: at.y - round, w: at.w + 2.0 * round, h: at.h + 2.0 * round, r: (at.w / 2.0 + round) * soft }, Spot::Away(one)));
        self.laying.piece(Key::Cross(one), at, |dc| {
            let mark = self.bar.quick.cross();
            // (macOS' is a line.)
            let what = if self.style.theme.loose { "\u{E738}" } else { "\u{E711}" };
            let (w, h) = mark.measure(what)?;
            fill(dc, Shape { x: 0.0, y: 0.0, ..at }, Color { A: 235, ..WHITE })?;
            mark.draw(dc, what, ((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round(), f32::MAX)
        }).map(drop)
    }

    /// The name of a screen, over its slider.
    fn name(&mut self, n: usize, at: Place) -> Result<()> {
        let Some(&(id, name, _)) = n.checked_sub(self.q.sound.iter().len()).and_then(|n| self.q.screens.get(n)) else { return Ok(()) };
        // (It starts where the sun under it does.)
        let sun = at.x - self.px(6.0) + ((self.px(34.0) - self.style.glyph.measure("\u{E706}")?.0) / 2.0).round();
        self.line(Key::Name(id.into(), name.into()), Place { x: sun, w: at.x + at.w - sun, ..at }, name)
    }

    /// The slider of the sound, or of a screen. (With its name in it where the theme has each in a box.)
    fn slider(&mut self, n: usize, at: Place, (shows, named): (bool, bool)) -> Result<()> {
        let (q, at) = (self.q, (self.shape(at, 0.0), shows));
        let boxed = self.style.theme.sliders.form == Slide::Module;
        match (q.sound, n.checked_sub(q.sound.iter().len())) {
            (Some((what, level)), None) => {
                let told = (what, Spot::Volume, level);
                if boxed {
                    self.bar.module(self.painter, &mut self.laying, n, ("", crate::say("Sound", "Sonido")), at, told, q.state.views(Tile::Sound))
                } else {
                    self.bar.slide(self.painter, &mut self.laying, "", at, told)
                }
            }
            (_, Some(n)) => {
                let Some(&(id, name, percent)) = q.screens.get(n) else { return Ok(()) };
                let told = ('\u{E706}', Spot::Bright(n), percent);
                if boxed {
                    let name = if named { name } else { crate::say("Display", "Pantalla") };
                    self.bar.module(self.painter, &mut self.laying, n + 1, (id, name), at, told, false)
                } else {
                    self.bar.slide(self.painter, &mut self.laying, id, at, told)
                }
            }
            (None, None) => Ok(()),
        }
    }

    /// Where the tiles of a section would be, with none.
    fn empty(&mut self, section: Section, at: Place) -> Result<()> {
        let at = self.shape(Place { h: at.h.min(self.px(CARD)), ..at }, self.style.theme.tiles(section == Section::Wide).round);
        let (dim, what) = (&self.style.state, hollow(section));
        let (w, h) = dim.measure(what)?;
        self.laying.piece(Key::Empty(section), at, |dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, ..at }, HOLLOW)?;
            dim.draw(dc, what, ((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round(), f32::MAX)
        }).map(drop)
    }

    /// A dot for each page, and a longer one over that of the page there is.
    fn dots(&mut self, key: Key, at: Place, (pages, page): (usize, usize), spot: fn(usize) -> Spot) -> Result<()> {
        let (dot, gap, soft) = (self.px(DOT), self.px(PAGES), self.soft);
        let from = ((at.w - gap * pages as f32) / 2.0).round();
        let of = |n: usize, w: f32| Shape { x: from + gap * n as f32 + ((gap - w) / 2.0).round(), y: ((gap - dot) / 2.0).round(), w, h: dot, r: dot / 2.0 * soft };
        self.laying.spots.extend((0..pages).map(|n| (Shape { x: at.x + from + gap * n as f32, y: at.y, w: gap, h: gap, r: gap / 2.0 * soft }, spot(n))));
        let at = self.shape(at, 0.0);
        let part = self.laying.piece(key, at, |dc| (0..pages).try_for_each(|n| fill(dc, of(n, dot), Color { A: 70, ..WHITE })))?;
        match &part.inside {
            Inside::Dots(now) => now.go(of(page, 2.0 * dot)),
            _ => {
                let now = Plate::new(self.painter, of(page, 2.0 * dot), Color { A: 230, ..WHITE })?;
                part.piece.surface.visual().Children()?.InsertAtTop(now.visual())?;
                part.inside = Inside::Dots(now);
                Ok(())
            }
        }
    }
}
