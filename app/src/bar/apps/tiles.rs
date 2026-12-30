//! The apps' tiles: one for each, its icon and what is open of it.
use crate::bar::*;

impl Bar {
    /// The size tray icons are wanted at here, px.
    pub fn small(&self) -> u32 {
        self.px(SMALL) as u32
    }

    /// [`Bar::show`], but for what the apps say. Paints only if a tile changed.
    pub(in crate::bar) fn show_apps(&mut self, painter: &Painter, icons: &mut Icons, apps: &[Button], front: isize) -> Result<()> {
        let asking = lumbak_platform::calls::asking();
        let marks = |b: &Button| {
            let windows: Vec<isize> = b.windows.iter().map(|w| w.hwnd).collect();
            // (A flat look has its own way for several windows, a folder's too; ours has one mark under a folder.)
            let each = self.flat() || self.chosen.window_marks && !folding::is(&b.app) && !self.is_dock();
            let marks = lumbak_core::wins::marks(&windows, front, each);
            Marks { asks: asking.iter().any(|w| windows.contains(w)), window: if self.titled() && windows.len() == 1 { windows[0] } else { 0 }, ..marks }
        };
        let now: Vec<(String, Marks)> = apps.iter().map(|b| (b.app.clone(), marks(b))).collect();
        if now == self.shown {
            return Ok(());
        }
        self.room_for(&now)?;
        self.reseat(&now)?;
        let (wide, h, icon) = (self.px(self.tile_wide()), self.px(self.high()), self.px(self.icon()));
        self.mark(painter, &now)?;
        self.line_dock(&now)?;
        // The same apps: only their marks changed, and those are not painted.
        if now.len() == self.shown.len() && now.iter().zip(&self.shown).all(|(a, b)| arrange::same(a, b)) {
            self.shown = now;
            self.began()?;
            return if self.follow() { self.lay() } else { Ok(()) };
        }
        // The tiles there are, and where.
        let (carried, resized) = (self.carried(), now.len() != self.shown.len());
        let mut before: Vec<(usize, (String, Marks), Surface)> = std::mem::take(&mut self.shown).into_iter().zip(std::mem::take(&mut self.tiles)).enumerate().map(|(n, (shown, tile))| (n, shown, tile)).collect();
        // (Not the first apps of a new bar, nor all of them painted again because an icon came: those are just there.)
        let seen = before.iter().any(|b| !b.1.0.is_empty());
        if let Some(f) = &mut self.flat {
            let small = (SMALL * self.screen.scale).round() as u32;
            // (A folder has no pictures over it but those of the apps in it.)
            f.icons = now.iter().map(|(app, _)| if folding::is(app) { None } else { icons.copy(app, small) }).collect();
            if f.aero.is_some() {
                let hue = |app: &str, icons: &mut Icons| icons.dressed(app, icon as u32).map_or(lumbak_core::aero::PALE, |p| lumbak_core::aero::dominant(&p.bgra));
                f.hues = now.iter().map(|(app, _)| hue(app, icons)).collect();
            }
        }
        let (mut tiles, mut gone) = (Vec::new(), Vec::new());
        for (i, one @ (app, _)) in now.iter().enumerate() {
            // One that stays goes to its place. (The one in the hand is where the pointer has it. And an icon that opens is the button of
            // its window from then on, as this is the icon again when it closes.)
            let there = before.iter().position(|b| arrange::same(&b.1, one)).or_else(|| before.iter().position(|b| b.1.0 == *app && !now.iter().any(|n| arrange::same(n, &b.1))));
            if let Some(n) = there {
                let (was, _, tile) = before.swap_remove(n);
                if was != i && carried != Some(was) {
                    gone.extend(self.reseat_tile(&tile, self.tile_to(was), self.tile_to(i))?);
                }
                tiles.push(tile);
                continue;
            }
            let (tw, th) = self.pair((wide, h));
            let tile = Surface::new(painter, tw as u32, th as u32)?;
            let at = self.icon_at(app);
            tile.paint(|dc| if app == COMING { Ok(()) } else { self.app_icon(dc, icons.dressed(app, icon as u32), app, at, icon) })?;
            self.hold_tile(tile.visual())?;
            self.grow_tile(painter, icons, &tile, app)?;
            let (x, y) = self.tile_to(i);
            match before.iter().find(|b| folding::is(&b.1.0) && folding::kin(&b.1.0, app)) {
                // Out of a folder that was there: from its place. Or it is that one, with other apps in it.
                Some((was, _, old)) => {
                    let from = if self.stands() { (x, self.tile_at(*was)) } else { (self.tile_at(*was), y) };
                    tile.place(from.0, from.1)?;
                    tile.slide(x, y)?;
                    if folding::is(app) { tile.cross(old, 200)? } else { tile.enter(0.0, 0.0)? }
                }
                None => {
                    tile.place(x, y)?;
                    if seen {
                        tile.enter(0.0, 0.0)?;
                    }
                }
            }
            tiles.push(tile);
        }
        // Those that are no more go: into the folder that has them now, or where they are.
        for (was, (app, _), tile) in before.into_iter().filter(|b| !b.1.0.is_empty()) {
            match now.iter().position(|(key, _)| folding::is(key) && folding::kin(key, &app)) {
                Some(n) if !folding::is(&app) => {
                    let (x, y) = self.tile_to(n);
                    tile.sink(x, y)?
                }
                Some(_) => {} // (the same folder: its new face is fading in over it)
                // (It is squeezed out by those that close the gap.)
                None => {
                    let (x, y) = self.tile_to(was);
                    tile.sink(x, y)?
                }
            }
            gone.push(tile);
        }
        self.waits = now.iter().any(|(app, _)| icons.waits(app, icon as u32, true) || icons.waits(app, self.px(SMALL) as u32, false));
        self.tiles = tiles;
        if !gone.is_empty() {
            self.bin(gone);
        }
        self.shown = now;
        self.began()?;
        if self.skin().is_some_and(|s| s.aero()) {
            // (The new tiles stand where the frames under them ask.)
            (0..self.shown.len()).try_for_each(|i| self.underline(i, self.shown[i].1))?;
        }
        // (After the first apps of a new bar, the tile is just there too.)
        self.seat_start(seen)?;
        if self.follow() | resized { self.lay() } else { Ok(()) }
    }

    /// An icon came: paint the tiles again, if any was without its own.
    pub fn refresh(&mut self, painter: &Painter, icons: &mut Icons, apps: &[Button], front: isize) -> Result<()> {
        if self.is_tab() {
            return self.start_picture(icons);
        }
        self.folder_icons(icons)?;
        self.start_picture(icons)?;
        if !std::mem::take(&mut self.waits) {
            return Ok(());
        }
        self.shown.iter_mut().for_each(|t| t.0.clear());
        self.show(painter, icons, apps, front)
    }
}
