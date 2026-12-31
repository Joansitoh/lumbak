//! The tile of the bar the menu comes out of: its place among the apps, and its mark.
use super::*;

/// The tile under lumbak's own mark, and its rim.
const MASCOT_TILE: Color = Color { A: 255, R: 58, G: 60, B: 70 };
const MASCOT_RIM: Color = Color { A: 255, R: 92, G: 95, B: 110 };

/// What each mark is, for who rests on it.
pub(in crate::bar) fn called(icon: StartIcon, flat: bool) -> &'static str {
    match icon {
        StartIcon::Tiles if flat => crate::say("This style's own", "El de este estilo"),
        StartIcon::Tiles => crate::say("Rounded panes", "Ventanas redondeadas"),
        StartIcon::Windows => crate::say("Windows", "Windows"),
        StartIcon::Dots => crate::say("Dots", "Puntos"),
        StartIcon::Lumbak => "lumbak",
        StartIcon::Circle => crate::say("Circle", "Círculo"),
        StartIcon::Own => crate::say("Choose a picture…", "Elegir una imagen…"),
    }
}

/// The tile's mark in a square of `side` px: the boxes it is made of, to be filled.
pub(in crate::bar) fn mark(icon: StartIcon, x: f32, y: f32, side: f32, scale: f32) -> Vec<(Shape, Color)> {
    // So many boxes a line, as big as they fit with `gap` between them; in the middle of the square, but the first
    // mark, which stands where it always has.
    let grid = |n: usize, gap: f32, r: f32| {
        let one = ((side - gap * (n - 1) as f32) / n as f32).floor();
        let over = if icon == StartIcon::Tiles { 0.0 } else { ((side - one * n as f32 - gap * (n - 1) as f32) / 2.0).round() };
        (0..n * n).map(move |i| Shape { x: x + over + (i % n) as f32 * (one + gap), y: y + over + (i / n) as f32 * (one + gap), w: one, h: one, r })
    };
    let px = |v: f32| (v * scale).round().max(1.0);
    match icon {
        StartIcon::Tiles => grid(2, px(1.5), (1.5 * scale).round()).map(|at| (at, WHITE)).collect(),
        StartIcon::Windows => grid(2, px(1.0), 0.0).map(|at| (at, WHITE)).collect(),
        StartIcon::Dots => grid(3, px(2.5), side).map(|at| (at, WHITE)).collect(),
        // The L's foot is the last line of three; its first box is the foot of the L's stem.
        // lumbak's own (`assets/brand`): a bar with two eyes, and a line under where it looks, on a tile as big as an
        // app's icon, which has the square in its middle. The drawing is 24 across; the tile 32, and its rim shows it
        // on dark glass. (`scripts/icon.ps1` draws the same for the file.)
        StartIcon::Lumbak => {
            let big = (side * ICON / GLYPH).round();
            let (x, y, rim) = (x - ((big - side) / 2.0).round(), y - ((big - side) / 2.0).round(), px(1.0));
            let (k, left) = (big * 26.0 / 32.0 / 24.0, big * 3.0 / 32.0);
            let top = y + (big - 12.9 * k) / 2.0;
            let eye = |at: f32| (Shape { x: x + left + at * k, y: top + 2.9 * k, w: 2.0 * k, h: 4.2 * k, r: k }, MASCOT_TILE);
            vec![
                (Shape { x, y, w: big, h: big, r: big * 0.225 }, MASCOT_RIM),
                (Shape { x: x + rim, y: y + rim, w: big - 2.0 * rim, h: big - 2.0 * rim, r: big * 0.225 - rim }, MASCOT_TILE),
                (Shape { x: x + left, y: top, w: 24.0 * k, h: 10.0 * k, r: 2.7 * k }, WHITE),
                eye(12.5),
                eye(17.5),
                (Shape { x: x + left + 12.0 * k, y: top + 11.4 * k, w: 8.0 * k, h: 1.5 * k, r: 0.75 * k }, WHITE),
            ]
        }
        StartIcon::Circle => vec![(Shape { x, y, w: side, h: side, r: side / 2.0 }, WHITE)],
        // (A picture, not boxes: [`Bar::paint_flag`]. Until it is here, or if it is gone, the first mark is.)
        StartIcon::Own => mark(StartIcon::Tiles, x, y, side, scale),
    }
}

impl Bar {
    /// The tile it comes out of and goes back into.
    pub(in crate::bar) fn start_tile(&self) -> Shape {
        let apps = self.shapes()[2];
        let from = self.run(apps).0;
        self.with_run(apps, if self.flat() { (from, self.span(Hit::Start).map_or(0.0, |s| s.w)) } else { (from + self.start_from(), self.px(self.slot())) })
    }

    /// Whether the Start menu is part of the pill's panel.
    pub fn start_in_pill(&self) -> bool {
        self.chosen.start_menu == StartMenu::Pill && !self.ten_look()
    }

    /// The end of the apps the tile is at: as chosen, or as it would be let go now. (Windows' looks have it where that Windows had it.)
    pub(in crate::bar) fn start_end(&self) -> StartSide {
        if self.flat() { StartSide::Start } else { self.start_held().unwrap_or(self.chosen.start_side) }
    }

    /// From the side of the apps' pill to the first app, and from the last one to the other side: the tile goes there, at its end.
    pub(in crate::bar) fn first(&self) -> f32 {
        self.skin().map_or_else(|| self.beyond(StartSide::Start), |skin| skin.sizes.first)
    }

    pub(in crate::bar) fn last(&self) -> f32 {
        self.beyond(StartSide::End)
    }

    fn beyond(&self, side: StartSide) -> f32 {
        self.pad() + if self.start_end() == side && !self.start_in_pill() && !self.is_menu() { self.slot() } else { 0.0 }
    }

    /// From the side of the apps' pill to the tile.
    pub(in crate::bar) fn start_from(&self) -> f32 {
        self.px(self.pad()) + if self.start_end() == StartSide::End { self.step() * self.shown.len() as f32 } else { 0.0 }
    }

    /// The tile goes to its place, if that is another: it moves to the other end, or with the last of the apps before it. What is lit
    /// on it goes along. (In the hand, it is where the pointer has it.)
    pub(in crate::bar) fn seat_start(&mut self, slides: bool) -> Result<()> {
        let to = self.start_from();
        if self.flat() || self.start_in_pill() || self.seat == to {
            return Ok(());
        }
        self.seat = to;
        if !self.start_carried() {
            let (x, y) = self.pair((to, 0.0));
            self.flags.iter().try_for_each(|flag| if slides { flag.slide(x, y) } else { flag.put(x, y) })?;
        }
        let lit = [(&self.light, self.hot == Some(0)), (&self.held, self.holds.is_some())];
        lit.into_iter().filter(|(_, on)| *on).try_for_each(|(light, _)| self.glide(light, self.light_at(0), self.px(4.0)))
    }

    /// The options are others; the first app was at `had`, and there was a tile or not: it comes, goes or changes ends, and the apps
    /// make room.
    pub(in crate::bar) fn start_set(&mut self, had: f32, tile: bool) -> Result<()> {
        WIDEST.fetch_max(self.cells().1 as u8, Relaxed);
        let shows = !self.start_in_pill();
        if self.flat() || (self.first(), shows) == (had, tile) {
            return Ok(());
        }
        self.shine(None)?;
        self.hold_start(false)?;
        if shows != tile {
            self.seat_start(false)?; // (it comes in its place, not from where it last was)
            self.flags[0].fade(if shows { 1.0 } else { 0.0 })?;
        }
        self.apps_shift(had)
    }

    /// The first app was at `had`: they all go to their places.
    pub(in crate::bar) fn apps_shift(&mut self, had: f32) -> Result<()> {
        let by = self.px(self.first()) - self.px(had);
        for (i, tile) in self.tiles.iter().enumerate() {
            self.glide(tile, self.tile_at(i), 0.0)?;
        }
        for mark in self.marks.iter().flatten() {
            let (from, long) = self.run(mark.to());
            mark.go(self.with_run(mark.to(), (from + by, long)))?;
        }
        self.lay()
    }

    /// Which mark it has. (In Windows' looks the first is that Windows' own, which the bar already has: [`Bar::start_own_mark`].)
    fn start_face(&self) -> StartIcon {
        if self.flat() { self.chosen.start_icon_windows } else { self.chosen.start_icon }
    }

    fn start_own_mark(&self) -> bool {
        self.flat() && self.start_face() == StartIcon::Tiles
    }

    /// How big a picture of the user's is there: as an app's icon or, on a flat bar, as those of its look are with big buttons.
    fn start_big(&self) -> f32 {
        self.skin().and_then(|s| skin::Skin::of(s.look, Default::default())).map_or(self.icon(), |s| s.icon.max(ICON))
    }

    /// The tile's mark, on the surface that shows.
    pub(in crate::bar) fn paint_flag(&self) -> Result<()> {
        if self.is_menu() || self.start_own_mark() {
            return Ok(()); // (Start is on the Dock)
        }
        let (flag, icon) = (&self.flags[0], self.start_face());
        let side = self.px((GLYPH * self.start_big() / ICON).max(12.0));
        let (w, h) = self.pair((self.span(Hit::Start).map_or(self.px(self.slot()), |s| s.w), self.px(self.high())));
        flag.resize(w as u32, h as u32)?;
        let ink = self.chosen.start_tint.colour(accent::rgb()).map_or(WHITE, |[r, g, b]| Color { A: 255, R: r, G: g, B: b });
        if let Some(own) = self.start_own.as_ref().filter(|_| icon == StartIcon::Own) {
            let at = (((w - own.w as f32) / 2.0).round(), ((h - own.h as f32) / 2.0).round());
            let size = (own.w as f32, own.h as f32);
            if self.chosen.start_tint == Tinted::Own {
                return flag.paint(|dc| picture(dc, &own.bgra, (own.w, own.h), at, size));
            }
            let bgra = buttons::inked(&Picture { w: own.w, h: own.h, bgra: own.bgra.clone() }, [ink.R, ink.G, ink.B, 255]);
            return flag.paint(|dc| picture(dc, &bgra, (own.w, own.h), at, size));
        }
        if self.is_dock() {
            return self.dock_flag(flag, icon, ink);
        }
        let (x, y) = (((w - side) / 2.0).round(), ((h - side) / 2.0).round());
        flag.paint(|dc| mark(icon, x, y, side, self.screen.scale).into_iter().try_for_each(|(at, tint)| fill(dc, at, if tint == WHITE { ink } else { tint })))
    }

    /// The user's own picture for the tile, asked for if it is their choice; once it is here, or it is known not to be, the tile
    /// has it.
    pub(in crate::bar) fn start_picture(&mut self, icons: &mut Icons) -> Result<()> {
        if self.start_face() != StartIcon::Own || self.chosen.start_image.is_empty() {
            return Ok(());
        }
        let (of, px) = (format!("{}{}", own_icons::PICTURE, self.chosen.start_image), self.px(self.start_big()) as u32);
        let got = icons.get(&of, px).map(|i| Icon { w: i.w, h: i.h, bgra: i.bgra.clone() });
        if (got.is_none() && icons.waits(&of, px, false)) || own_icons::same(got.as_ref(), self.start_own.as_ref()) {
            return Ok(());
        }
        self.start_own = got;
        self.start_sign(!self.start_in_pill())
    }

    /// The tile has another mark: one comes through the other. (`shown`: there is a tile; else nobody sees it.)
    pub(in crate::bar) fn start_sign(&mut self, shown: bool) -> Result<()> {
        if self.is_menu() {
            return Ok(());
        }
        let own = self.start_own_mark();
        if let Some(f) = &mut self.flat {
            f.replace(!own)?;
        }
        if own {
            return self.flags.iter().try_for_each(|flag| flag.fade(0.0));
        }
        if !shown {
            return self.paint_flag();
        }
        // (One that is still coming is only painted: under a hand that picks a colour each would start anew, and none be seen.)
        if self.signed.replace(Instant::now()).is_some_and(|last| last.elapsed().as_millis() < 300) {
            return self.paint_flag();
        }
        self.flags.swap(0, 1);
        if let Some(mac) = &mut self.mac {
            mac.flags.swap(0, 1);
        }
        self.paint_flag()?;
        self.flags[0].cross(&self.flags[1], 220)
    }
}
