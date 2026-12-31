//! What is under the pointer, and the light that goes with it.
use super::*;

/// The light under the pointer goes to `at`, or appears there if it was out (`was`); and it goes out with nothing under the pointer (`on`).
pub(super) fn follow(light: &Plate, was: bool, on: bool, at: Option<Shape>) -> Result<()> {
    if let Some(at) = at {
        if was { light.go(at)? } else { light.put(at)? }
    }
    if was != on { light.fade(if on { 1.0 } else { 0.0 }) } else { Ok(()) }
}

impl Bar {
    /// What is at that point of the screen's window. While a menu shows, nothing: the pointer is the
    /// menu's (`on_menu`) until it goes.
    pub fn hit(&self, x: f32, y: f32) -> Option<Hit> {
        if self.menu.is_none() { self.beneath(x, y) } else { None }
    }

    /// Whether that point is on the main pill, open or not, and not in the panel it opens: where that is the pill itself, nowhere in it.
    pub fn on_pill(&self, (x, y): (f32, f32)) -> bool {
        let (px, py) = self.in_dock((x, y));
        matches!(self.hit(x, y), Some(Hit::Pill | Hit::Home(_))) && match self.opened() {
            None => true,
            Some(Panel::Home) if !self.own_glass(Panel::Home) => false,
            Some(_) => self.shapes()[Part::Pill as usize].has(px, py),
        }
    }

    /// Whether the wheel there is for how loud the PC is: over the main pill, the status pill and the tray. Not in the panel the main pill
    /// opens: who goes along it doesn't want another volume.
    pub fn is_loud_at(&self, (x, y): (f32, f32)) -> bool {
        match self.hit(x, y).map(|hit| if hit == Hit::Notes && self.joined() && self.opened().is_none() { Hit::System } else { self.meant(hit) }) {
            Some(Hit::Pill) => self.on_pill((x, y)),
            Some(Hit::System | Hit::Sign(_) | Hit::Tray(_) | Hit::Arrow | Hit::Quick(..) | Hit::Flyout) => true,
            _ => false,
        }
    }

    /// What is at that point, whether a menu shows or not.
    pub fn beneath(&self, x: f32, y: f32) -> Option<Hit> {
        // With something in the hand there is nothing under it to rest on.
        if self.carrying() {
            return None;
        }
        let (x, y) = self.in_dock((x, y));
        let row @ [_, pill, apps, status, clock, ..] = self.shapes();
        let within = |s: Shape| x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h;
        if self.on_offer((x, y)) {
            return Some(Hit::Far);
        }
        // (With a folder of the Start menu open, all of the menu is its card's.)
        if let Some(hit) = self.hit_card(x, y) {
            return Some(hit);
        }
        if let (Some(start), Some(at)) = (&self.start, self.start_at().filter(|at| within(*at))) {
            if start.grid().is_some() {
                return Some(match start.over(at, x, y) {
                    None if start.panel() == Panel::Home && self.on_row((x, y)) && !self.on_field(at, x, y) => Hit::Pill,
                    hit => hit.unwrap_or(Hit::Found(None)),
                });
            }
            match start.pick(at, x, y) {
                // (In a bar at the top the field is in the row the pill was in: a click on it isn't one on the pill.)
                None if start.panel() == Panel::Home && self.on_row((x, y)) && self.on_field(at, x, y) => return Some(Hit::Found(None)),
                // In the pill, what isn't the menu's is its panel's; and in its foot, the pill's.
                None if start.panel() == Panel::Home && start.instead().is_none() => {}
                None if start.panel() == Panel::Home && self.on_row((x, y)) => return Some(Hit::Pill),
                pick => return Some(Hit::Found(pick)),
            }
        }
        // (What is over an app of an open folder may have had room nowhere but on it.)
        if let Some(hit) = self.hit_peek(x, y).filter(|_| self.peek.as_ref().is_some_and(|p| matches!(p.on, Hit::Inside(_)))) {
            return Some(hit);
        }
        if self.hole().is_some_and(within) {
            return Some(Hit::Pill);
        }
        if let Some(hit) = self.hit_ten(x, y).or_else(|| self.hit_eight(x, y)).or_else(|| self.hit_seven(x, y)).or_else(|| self.hit_pad(x, y)).or_else(|| self.hit_drawer(x, y)).or_else(|| self.hit_folder(x, y)) {
            return Some(hit);
        }
        if let Some(key) = self.talk_at(x, y) {
            return Some(Hit::Talk(key));
        }
        if let Some((widget, _)) = self.head_button().filter(|(_, at)| within(*at)) {
            return Some(widget::button_of(widget).0);
        }
        if let Some(next) = self.page_button(x, y) {
            return Some(Hit::Page(next));
        }
        if let Some((widget, _)) = Widget::ALL.into_iter().find(|(widget, _)| within(row[widget.part() as usize]) && !self.flat()) {
            // (Open, the notifications' is its panel: one of its spots, or nothing in particular.)
            let at = row[widget.part() as usize];
            return Some(if self.open == Some(Panel::Widget(Widget::Notes)) && widget == Widget::Notes && !self.apart() { self.note_at(x - at.x, y - at.y) } else { Hit::Widget(widget) });
        }
        if let Some(hit) = self.hit_peek(x, y) {
            return Some(hit);
        }
        if let Some(flat) = &self.flat {
            return self.flat_hit(flat, x, y);
        }
        if let Some(hit) = self.hit_board(x, y).or_else(|| self.hit_notice(x, y)) {
            return Some(hit);
        }
        if within(clock) && !self.under_panel() {
            // Open, it is its panel: one of its spots, or nothing in particular.
            let spot = home::spot_at(&self.spots, x - clock.x, y - clock.y).filter(|_| self.open == Some(Panel::Month) && !self.apart());
            let shut = if self.on_day_pile(self.along_at(x, y)) { Hit::Notes } else { Hit::Clock };
            return Some(spot.map_or(shut, |(spot, _)| Hit::Home(spot)));
        }
        if within(pill) {
            // The player's buttons, while the pointer has them out.
            if let Some(key) = self.music_key(x, pill).or_else(|| self.resume_key(x, y, pill)) {
                return Some(Hit::Home(key));
            }
            // Open, it is the panel: one of its spots, or nothing in particular.
            let spot = home::spot_at(&self.spots, x - pill.x, y - pill.y).filter(|_| self.unfaced());
            return Some(spot.map_or(Hit::Pill, |(spot, _)| Hit::Home(spot)));
        }
        if within(status) && self.open == Some(Panel::Quick) && !self.apart() {
            // Open, it is its panel: one of its spots, or nothing in particular.
            return Some(home::spot_at(&self.quick.spots, x - status.x, y - status.y).map_or(Hit::System, |(spot, part)| Hit::Quick(spot, part)));
        }
        if within(status) && self.under_panel() {
            return Some(home::spot_at(&self.spots, x - status.x, y - status.y).map_or(Hit::Notes, |(spot, _)| Hit::Home(spot)));
        }
        let along = self.along_at(x, y);
        if within(status) {
            if self.on_seek(x, y) {
                return Some(Hit::Seek);
            }
            if let Some(hit) = self.writes_at(x, y) {
                return Some(hit);
            }
            return Some(self.hit_tray((along - self.run(status).0, 0.0)).unwrap_or(Hit::System));
        }
        // (The pill's end is the tile's too; where there is no tile, that app's.)
        if self.is_menu() {
            return self.word_at(x, y).map(Hit::Word);
        }
        let i = ((along - self.run(apps).0 - self.px(self.first())) / self.step()).floor();
        let on_tile = if self.start_end() == StartSide::End { i >= self.shown.len() as f32 } else { i < 0.0 };
        if within(apps) && on_tile && !self.start_in_pill() {
            return Some(Hit::Start);
        }
        (within(apps) && (i as usize) < self.shown.len()).then_some(Hit::App(i as usize))
    }

    /// The button went down there, or came up.
    pub fn press(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        let menu = self.press_menu(at)?;
        if self.flat() {
            return self.press_flat(at.is_some() && !menu);
        }
        let pressed = at.filter(|_| !menu).and_then(|(x, y)| self.shapes().iter().position(|s| x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h));
        if pressed == self.pressed {
            return Ok(());
        }
        self.pressed = pressed;
        self.press_base(at.is_some() && !menu)?;
        self.lay()
    }

    /// The pointer is there, or gone: the light goes under that app.
    pub fn point(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        if self.nears(at) {
            self.lay()?;
        }
        self.pointer = at;
        self.over_talk(at)?;
        if self.menu.is_some() {
            return self.point_menu(at);
        }
        self.point_offer(at)?;
        self.point_start(at)?;
        self.point_base(at)?;
        self.point_dock(at)?;
        let pill = self.shapes()[1];
        self.over(self.held_part().is_none() && at.is_some_and(|(x, y)| x >= pill.x && x < pill.x + pill.w && y >= pill.y && y < pill.y + pill.h))?;
        let hit = at.and_then(|(x, y)| self.hit(x, y));
        // Among the live pictures, a light goes under the card.
        let card = match hit {
            Some(Hit::Peek(n)) => Some(n),
            _ => None,
        };
        let (size, around) = self.cards();
        if let Some(p) = self.peek.as_mut().filter(|p| p.hot != card) {
            let at = card.map(|n| Shape { x: around + size.0 * (n % 4) as f32, y: around + size.1 * (n / 4) as f32, w: size.0, h: size.1, r: p.held.light.to().r });
            follow(&p.held.light, p.hot.is_some(), card.is_some(), at)?;
            p.hot = card;
        }
        self.point_controls(at)?;
        // In the drawer, under the icon.
        self.point_drawer(hit)?;
        self.point_folder(hit)?;
        self.point_button(hit)?;
        self.point_talk(hit)?;
        self.point_page(match hit {
            Some(Hit::Page(next)) => Some(next),
            _ => None,
        })?;
        self.point_flyout(at)?;
        self.point_notice(hit)?;
        self.point_song(hit == Some(Hit::Home(Spot::Seek)))?;
        self.light_key(if let Some(Hit::Home(Spot::Resume(yes))) = hit { Some(yes) } else { None })?;
        // In the pill's panel, or the clock's, over what can be clicked.
        let on = |panel| match hit {
            // (A block of the open Start menu's lights what is under the pointer by itself: `point_grid`.)
            Some(Hit::Home(spot)) if self.open == Some(panel) && !(self.start.is_some() && self.in_blocks()) => Some(spot),
            _ => None,
        };
        let (spot, day, note) = (on(Panel::Home), on(Panel::Month), on(Panel::Widget(Widget::Notes)));
        self.home.point(&self.spots, spot)?;
        self.dates.point(&self.spots, day)?;
        self.news.pieces.point(&self.spots, note)?;
        // And in the quick settings, over what can be clicked.
        self.quick.point(match hit {
            Some(Hit::Quick(spot, _)) if self.open == Some(Panel::Quick) => Some(spot),
            _ => None,
        })?;
        if self.flat() {
            if let Some((x, _)) = at {
                self.trail(x)?;
            }
            let down = self.pushed() && !self.carrying();
            return self.glow(self.carried().map(Hit::App).or(hit), down);
        }
        let hot = match hit {
            Some(Hit::Start) => Some(0),
            Some(Hit::App(i)) => Some(i + 1),
            _ => None,
        };
        // (Under an app that is dragged, or the tile, where it would be let go.)
        self.shine(self.carried().map(|i| i + 1).or(self.start_carried().then_some(0)).or(hot))
    }

    pub(super) fn light_at(&self, tile: usize) -> f32 {
        tile.checked_sub(1).map_or(self.start_from(), |n| self.tile_at(n)) + self.px(2.0)
    }

    /// The light goes under that tile (0 is the Start menu's, and the apps' follow), or out.
    pub(super) fn shine(&mut self, hot: Option<usize>) -> Result<()> {
        if self.flat() {
            return self.glow(hot.map(|i| if i == 0 { Hit::Start } else { Hit::App(i - 1) }), false);
        }
        let hot = self.besides(hot);
        // (On the Dock it is the icon that tells, which grows.)
        if hot == self.hot || self.is_dock() {
            return Ok(());
        }
        if let Some(i) = hot {
            let (x, y) = self.pair((self.light_at(i), self.px(4.0)));
            match self.hot {
                Some(_) => self.glide(&self.light, self.light_at(i), self.px(4.0))?,
                None => self.light.place(x, y)?, // it was out: it appears there
            }
        }
        if hot.is_some() != self.hot.is_some() {
            self.light.fade(if hot.is_some() { 1.0 } else { 0.0 })?;
        }
        self.hot = hot;
        Ok(())
    }
}
