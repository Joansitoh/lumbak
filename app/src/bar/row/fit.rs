//! A row of pills wider than its monitor (`overflow`). To compress, its parts give up room: what each gives is
//! `lumbak_core::fit`'s, and here is what there is to give and how each part takes it, on the springs it already moves
//! on. What is still too wide scrolls: the pills are in one box that slides (`compose::Slide`), which fades where there
//! is more of them. All that asks where a pill is asks [`Bar::shapes`], which answers in px of the screen with that
//! already counted.
//!
//! How far along it is shown is not kept as it is seen: `Bar::wish` is where the user, or the app in front, left it, and
//! while a panel is open it is as far from there as it takes to see what that came out of.
use crate::bar::*;
use lumbak_core::fit::{self, Fit, into_sight};
use lumbak_core::settings::Overflow;

/// What each part of the row has given up, in px.
pub(in crate::bar) type Given = Fit<{ Widget::ALL.len() }>;

/// The most the air between two pills gives up, and that at each end inside of one, px at 100 %.
const GAP_GIVES: f32 = 4.0;
const END_GIVES: f32 = 5.0;
/// From one app to the next, at the closest: the marks of three windows still have their place, and the icons their size.
pub(in crate::bar) const CLOSEST: f32 = 32.0;
/// What a notch of the wheel goes along the row: two apps and a bit.
const NOTCH: f32 = 96.0;

impl Bar {
    pub(in crate::bar) fn gap(&self) -> f32 {
        if self.held_part().is_some_and(|part| !self.is_free(part)) { self.px(arrange::LOOSE) } else { self.px(self.between_parts()) - self.fit.gap }
    }

    /// From the ends of a short pill to what it says.
    pub(in crate::bar) fn ends(&self) -> f32 {
        self.px(self.end_air()) - self.fit.end
    }

    /// From one app to the next.
    pub(in crate::bar) fn step(&self) -> f32 {
        self.flat.as_ref().map_or_else(|| self.px(self.slot()) - self.fit.app, |f| f.rows.lane.step)
    }

    /// The left of the tile in place `n`, in its pill. (Closer together, the tiles' own air is over the next one's.)
    pub(in crate::bar) fn tile_at(&self, n: usize) -> f32 {
        if let Some(f) = &self.flat {
            return f.rows.lane.at(n).x;
        }
        self.px(self.first()) + self.step() * (n % self.each()) as f32 - (self.fit.app / 2.0).floor()
    }

    /// And its corner. (On a flat bar it may be of a further row.)
    pub(in crate::bar) fn tile_to(&self, n: usize) -> (f32, f32) {
        self.pair((self.tile_at(n), (n / self.each()) as f32 * self.px(self.high())))
    }

    /// What each part gives up, by how wide the row is with its panels closed and nothing given: a pill that is open, or
    /// in the hand, changes nobody's form.
    pub(in crate::bar) fn fitting(&self) -> Given {
        if self.flat() || self.is_tab() || self.chosen.overflow == Overflow::Scroll {
            return Given::default();
        }
        self.fitting_with(self.shown.len())
    }

    fn fitting_with(&self, apps: usize) -> Given {
        if self.is_dock() {
            return self.fitting_dock(apps);
        }
        let (gap, end) = (self.px(self.between_parts()), self.px(self.end_air()));
        let shown: Vec<_> = Widget::ALL.iter().map(|(w, _)| if self.is_gone(w.part()) { (0.0, 0.0) } else { self.widgets[*w as usize].widths() }).collect();
        let (pill, words) = if self.elsewhere(Part::Pill) { (0.0, 0.0) } else { self.pill_wide() };
        let widths = [pill, self.apps_long_of(apps, self.px(self.slot())), self.signs_width() + 2.0 * self.px(self.end_air() - 5.0), self.day_whole() + 2.0 * end];
        let others = shown.iter().filter(|w| w.0 > 0.0).count();
        // (With the clock in the status pill there is one pill less, and one end of it.)
        let (joined, saved) = if self.joined() { (1, gap + self.px(self.end_air() - 5.0) - self.px(joined::JOINT)) } else { (0, 0.0) };
        let gaps = widths.len() - 1 + others - joined;
        // (With the same air between it and the sides of the screen as between two pills.)
        let wanted = widths.iter().sum::<f32>() + shown.iter().filter(|w| w.0 > 0.0).map(|w| w.0 + 2.0 * end).sum::<f32>() + gap * (gaps + 2 + joined) as f32 - saved;
        let mut row = fit::Row { over: wanted - self.screen.long(), gaps: (gaps, self.px(GAP_GIVES).min(gap)), ends: (2 * (2 + others) - joined, self.px(END_GIVES)), widgets: Default::default(), words, apps: (apps, self.px(self.slot()) - self.px(self.closest())) };
        for (saves, (whole, narrow)) in row.widgets.iter_mut().zip(shown) {
            *saves = whole - narrow;
        }
        // (The notifications have the same short way wherever they are.)
        row.widgets[Widget::Notes as usize] += self.pile_saves();
        fit::compress(&row)
    }

    /// Work out what each gives, and have the song's words painted for the room they have now: that much before the pills
    /// are laid out. Whether they were.
    pub(in crate::bar) fn refit(&mut self) -> Result<bool> {
        self.fit = self.fitting();
        self.retrack()
    }

    /// The pills are on their way to other widths: what is in each goes to its place there. `was`: what they gave before.
    pub(in crate::bar) fn give(&mut self, was: Given) -> Result<()> {
        if was.app != self.fit.app {
            let carried = self.carried();
            for (n, tile) in self.tiles.iter().enumerate().filter(|(n, _)| Some(*n) != carried) {
                let (x, y) = self.tile_to(n);
                tile.slide(x, y)?;
            }
            for (n, (_, marks)) in self.shown.iter().enumerate() {
                for (mark, at) in self.marks.get(n).into_iter().flatten().zip(self.mark_places(n, *marks)) {
                    mark.go(at)?;
                }
            }
            if let Some(hot) = self.hot {
                self.glide(&self.light, self.light_at(hot), self.px(4.0))?;
            }
            self.ring_off()?;
        }
        for (widget, _) in Widget::ALL {
            if was.narrow[widget as usize] != self.fit.narrow[widget as usize] {
                self.narrow(widget)?;
            }
        }
        Ok(())
    }

    /// How far along it is, with its pills in `row` when it is at its start: what a panel came out of is seen.
    pub(in crate::bar) fn along(&self, row: &Row, most: f32) -> f32 {
        let Some(slide) = self.slide.as_ref().filter(|_| most > 0.0) else { return 0.0 };
        let span = |part: Part| {
            let (from, long) = self.run(row[part as usize]);
            (from, from + long)
        };
        let from = match self.open {
            None if self.noticed() && !self.apart() && !self.unrowed() => span(Part::Pill),
            Some(panel @ (Panel::Home | Panel::Quick | Panel::Month | Panel::Widget(_))) => span(self.part_of(panel)),
            Some(Panel::Drawer) => span(Part::Status),
            // (With the end of the pill it is at.)
            Some(Panel::Start) if self.start_end() == StartSide::End => (span(Part::Apps).1 - self.px(self.pad() + self.slot()), span(Part::Apps).1),
            Some(Panel::Start) => (span(Part::Apps).0, span(Part::Apps).0 + self.px(self.pad() + self.slot())),
            // (For a folder it was before it opened: `bring`.)
            _ => return self.wish.clamp(0.0, most),
        };
        into_sight(self.wish, most, from, self.screen.long(), slide.fade())
    }

    /// Send the row as far along as it has to be now, and have it fade while it is wider than the screen.
    pub(in crate::bar) fn go_along(&mut self) -> Result<()> {
        let (row, most) = self.laid();
        let to = self.along(&row, most);
        let Some(slide) = &self.slide else { return Ok(()) };
        slide.go(to, most)?;
        if most > 0.0 {
            self.veiled = true;
            // (A panel that is beside the row, at a side of the screen, is all seen.)
            // (And a card that is by itself.)
            let panel = if self.unrowed() { Some(Part::Pill as usize) } else { self.panel_of_row().map(|(part, _)| part as usize) };
            return self.glasses().into_iter().enumerate().try_for_each(|(n, glass)| glass.veil(panel != Some(n)));
        }
        if self.veiled {
            tidy_soon(); // once it is at rest
        }
        Ok(())
    }

    /// A row that fits needs no masks.
    pub(in crate::bar) fn unveil(&mut self) {
        if self.veiled && self.laid().1 == 0.0 {
            self.veiled = false;
            _ = self.glasses().into_iter().try_for_each(|glass| glass.veil(false));
        }
    }

    /// Another app is in front than when this was last asked: its tile is brought into sight. Whether the row has to move.
    pub(in crate::bar) fn follow(&mut self) -> bool {
        let n = self.shown.iter().position(|(_, marks)| marks.front.is_some());
        let app = n.map(|n| self.shown[n].0.clone());
        // (A flat bar's row stays while the user is at a menu or the previews of an app of it.)
        if app == self.front || self.flat() && (self.menu.is_some() || self.peek.as_ref().is_some_and(|p| !p.windows.is_empty())) {
            return false;
        }
        self.front = app;
        n.filter(|_| !self.carrying()).is_some_and(|n| self.bring(n))
    }

    /// The row goes, when it is laid out again, where that app's tile is in sight. Whether it has to move for that.
    pub(in crate::bar) fn bring(&mut self, n: usize) -> bool {
        if let Some(f) = &mut self.flat {
            return f.bring(n);
        }
        let (row, most) = self.laid();
        let Some(slide) = self.slide.as_ref().filter(|_| most > 0.0) else { return false };
        let left = self.run(row[Part::Apps as usize]).0 + self.tile_at(n);
        let to = into_sight(self.wish.clamp(0.0, most), most, (left, left + self.px(self.slot())), self.screen.long(), slide.fade());
        std::mem::replace(&mut self.wish, to) != to
    }

    /// So many notches along the row, to its end if more than none. False if there is nowhere to go: it all fits, or
    /// something is in the hand, or out of the bar.
    /// ponytail: an app dragged to an edge doesn't push the row along; a timer while it is held there would.
    pub fn travel(&mut self, notches: f32) -> Result<bool> {
        if self.flat() {
            return self.turn_rows(notches);
        }
        let most = self.laid().1;
        if most == 0.0 || self.carrying() || self.tray.dragging() || self.menu.is_some() || self.open.is_some() {
            return Ok(false);
        }
        let was = self.wish.clamp(0.0, most);
        self.wish = (was + (notches * self.px(NOTCH)).round()).clamp(0.0, most);
        if self.wish != was {
            self.lay()?;
        }
        Ok(true)
    }
}

/// For a trial (`crate::overflow`).
impl Bar {
    /// The most apps there can be while, to compress, the row gives up nothing but its air (0); its widgets' marks too
    /// (1); the song's words too (2); and before the apps are as close as they get (3).
    /// (On a flat bar, whatever the stage: what fits in one row.)
    pub fn room_until(&self, stage: usize) -> usize {
        if let Some(f) = &self.flat {
            return self.one_row(f);
        }
        let within = |fit: Given| match stage {
            0 => !fit.narrow.contains(&true),
            1 => fit.words == 0.0,
            2 => fit.app == 0.0,
            _ => fit.app < self.px(self.slot()) - self.px(self.closest()),
        };
        (1..500).take_while(|apps| within(self.fitting_with(*apps))).last().unwrap_or(1)
    }

    /// The app nearest to the middle of the screen, in px of the desktop.
    pub fn central(&self) -> Option<(f32, f32)> {
        let off = |n: &usize| (self.middle(Hit::App(*n)) - self.screen.long() / 2.0).abs();
        let (x, y) = self.tile((0..self.shown.len()).min_by(|a, b| off(a).total_cmp(&off(b)))?);
        Some((x + self.screen.rect.left as f32, y + self.screen.rect.top as f32))
    }

    /// What its parts give up, and how far along it is.
    pub fn fitted(&self) -> String {
        if let Some(f) = &self.flat {
            return format!("{} apps; {}", self.shown.len(), f.turned());
        }
        let (row, most) = self.laid();
        format!("{} apps; {:?}; {} of {most} px along", self.shown.len(), self.fit, self.along(&row, most))
    }
}

#[cfg(test)]
pub(in crate::bar) mod tests;
