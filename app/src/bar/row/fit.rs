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
pub(in crate::bar) mod tests {
    use super::*;
    use lumbak_core::ai::{Account, Ai, Limit, Usage, WEEK};
    use lumbak_core::pill::Track;
    use lumbak_core::settings::{Load, LoadDisks, Look, Settings};
    use lumbak_platform::wins::Win;

    /// A bar on a monitor that isn't there, 1920 px wide, with all it can tell and a song.
    pub struct Trial {
        pub bar: Bar,
        pub painter: Painter,
        pub icons: Icons,
        pub engine: Engine,
    }

    impl Trial {

        fn of(look: Look, overflow: Overflow) -> Result<Self> {
            Self::with(Settings { look, overflow, ..Settings::default() })
        }

        /// (At the edge that says.)
        pub fn with(chosen: Settings) -> Result<Self> {
            let engine = Engine::new()?;
            let painter = Painter::new(&engine)?;
            let chosen = Settings { widgets: Widget::ALL.map(|w| w.0).to_vec(), load_values: Load::ALL.map(|l| l.0).to_vec(), load_disks: LoadDisks::All, notifications: lumbak_core::settings::News::Own, ..chosen };
            let mut screen = Screen::unseen(&engine, 1920, 1080, 1.0)?;
            screen.edge = chosen.position;
            if screen.edge.stands() {
                // (The main monitor's, with all it can have.)
                screen.rect = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
            }
            let mut bar = Bar::new(&engine, &painter, &Sound::new(&painter)?, screen, 10.0, &chosen)?;
            bar.set(&chosen)?;
            bar.tell("12:34")?;
            bar.busy(&painter, &crate::feeds::load::Loads::made_up(|_| {}).history, &[])?;
            let limits = vec![Limit::new(WEEK, 40.0, None)];
            let plans = [Ai::CLAUDE, Ai::CODEX].map(|ai| (ai, Usage { account: Account::default(), limits: limits.clone(), fail: None }));
            bar.plans(&painter, &plans, &[], None, 0)?;
            bar.devices(&painter, &crate::feeds::devices::made_up())?;
            let mut icons = Icons::new();
            let call = crate::bar::talk::Call { app: String::new(), name: "Made up".into(), began: std::time::Instant::now(), microphone: None, sound: None, heard: false };
            bar.talk(&painter, &mut icons, Some(&call), None)?;
            bar.heard(&painter, &mut icons, &["a", "b"], 2)?;
            bar.lumbi(&crate::lumbi::Lumbi::new(false, false), &painter, true)?;
            let track = Track { title: "A made-up song with quite a long name".into(), artist: "Nobody".into(), app: String::new(), playing: true };
            bar.say(&Face::Media(track), &mut icons, None)?;
            Ok(Trial { bar, painter, icons, engine })
        }

        pub fn apps(&mut self, many: usize, front: usize) -> Result<()> {
            let button = |n: usize| {
                let (app, hwnd) = (format!(r"C:\Made up\{n}.exe"), n as isize + 1);
                Button { app: app.clone(), windows: vec![Win { hwnd, title: String::new(), app, minimized: false }], recent: hwnd }
            };
            self.bar.show(&self.painter, &mut self.icons, &(0..many).map(button).collect::<Vec<_>>(), front as isize + 1)
        }

        /// The pills are glasses where the pointer finds them, and each app that is seen is under the pointer where its
        /// tile is.
        fn agrees(&self) {
            let row = self.bar.shapes();
            for (glass, at) in self.bar.glasses().into_iter().zip(row) {
                assert_eq!(self.bar.run(glass.to()), self.bar.run(at));
            }
            let apps = row[Part::Apps as usize];
            let across = self.bar.pair((apps.x, apps.y)).1 + 5.0;
            for n in 0..self.bar.shown.len() {
                let (x, y) = self.bar.pair((self.bar.middle(Hit::App(n)), across));
                assert!(self.bar.hit(x, y) == Some(Hit::App(n)), "{n}");
            }
        }

        pub fn seen(&self, at: Shape) -> bool {
            let (w, h) = self.bar.screen.size();
            at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= w && at.y + at.h <= h
        }
    }

    #[test]
    fn a_bar_that_compresses_stays_on_its_monitor_while_it_can() -> Result<()> {
        [Look::Islands, Look::Base].into_iter().try_for_each(compresses)
    }

    fn compresses(look: Look) -> Result<()> {
        let mut trial = Trial::of(look, Overflow::Compress)?;
        let mut before = Given::default();
        let mut forms = 0;
        for many in 1..60 {
            trial.apps(many, 0)?;
            trial.agrees();
            let (fit, most) = (trial.bar.fit, trial.bar.laid().1);
            forms += usize::from(fit != before);
            if most == 0.0 {
                assert!(trial.bar.shapes().into_iter().filter(|s| s.w > 0.0).all(|s| trial.seen(s)), "{many} apps");
            } else {
                assert_eq!(trial.bar.step(), CLOSEST, "{many} apps: nothing is left to give");
            }
            before = fit;
        }
        assert!(forms > 5 && trial.bar.laid().1 > 0.0);
        let stages = [0, 1, 2, 3].map(|stage| trial.bar.room_until(stage));
        assert!(stages.is_sorted_by(|a, b| a < b), "{stages:?}");
        trial.apps(3, 0)?;
        trial.agrees();
        assert_eq!((trial.bar.fit, trial.bar.laid().1), (Given::default(), 0.0));
        Ok(())
    }

    #[test]
    fn a_bar_at_a_side_compresses_and_scrolls_down_it() -> Result<()> {
        for position in [Edge::Left, Edge::Right] {
            let mut trial = Trial::with(Settings { position, ..Settings::default() })?;
            trial.bar.sign(&trial.painter, Default::default(), "\u{E701}\u{E995}\u{E83F}")?;
            for many in [1, 6, 12, 18, 24, 40] {
                trial.apps(many, 0)?;
                trial.agrees();
                if trial.bar.laid().1 == 0.0 {
                    assert!(trial.bar.shapes().into_iter().filter(|s| s.h > 0.0).all(|s| trial.seen(s)), "{many} apps");
                } else {
                    assert_eq!(trial.bar.step(), CLOSEST, "{many} apps: nothing is left to give");
                }
            }
            assert!(trial.bar.laid().1 > 0.0);
            // The app in front is brought into sight; and the wheel goes to both ends.
            for front in [39, 0, 20] {
                trial.apps(40, front)?;
                trial.agrees();
                assert!((40.0..1040.0).contains(&trial.bar.middle(Hit::App(front))), "{front}");
            }
            while trial.bar.wish > 0.0 {
                assert!(trial.bar.travel(-1.0)?);
                trial.agrees();
            }
            assert!(trial.bar.shapes().into_iter().filter(|s| s.h > 0.0).all(|s| s.y >= 0.0));
        }
        Ok(())
    }

    #[test]
    fn a_flat_bar_at_a_side_has_its_apps_in_columns() -> Result<()> {
        for position in [Edge::Left, Edge::Right] {
            let mut trial = Trial::with(Settings { look: Look::Windows10, position, ..Settings::default() })?;
            trial.apps(50, 0)?;
            let (each, at) = (trial.bar.each(), trial.bar.ground());
            assert_eq!((at.y, at.h, at.w), (0.0, 1080.0, 62.0));
            for column in 0..50usize.div_ceil(each) {
                for n in 0..50 {
                    let y = trial.bar.span(Hit::App(n)).unwrap().x + 20.0;
                    assert_eq!(trial.bar.hit(at.x + 5.0, y) == Some(Hit::App(n)), n / each == column, "{n}, column {column}");
                }
                assert_eq!((trial.bar.leads(false), trial.bar.leads(true)), (column > 0, column + 1 < 50usize.div_ceil(each)));
                trial.bar.travel(1.0)?;
            }
            // (The arrows are beside each other, as the columns are.)
            let [back, next] = [false, true].map(|next| trial.bar.turn_at(next).unwrap());
            assert!(back.0 < next.0 && back.1 == next.1);
            assert!(trial.bar.hit(back.0, back.1) == Some(Hit::Turn(false)) && trial.bar.hit(next.0, next.1) == Some(Hit::Turn(true)));
        }
        Ok(())
    }

    /// What a flat bar has under each app of the row in sight is that app; and the row is `row`, of so many.
    fn row_shows(trial: &Trial, row: usize, rows: usize) {
        let (bar, apps) = (&trial.bar, trial.bar.shown.len());
        let (at, each) = (bar.ground(), bar.each());
        let (y, end) = (at.y + 5.0, bar.span(Hit::Widget(Widget::Load)).unwrap().x);
        assert_eq!(apps.div_ceil(each).max(1), rows, "{apps} apps");
        for n in 0..apps {
            let place = bar.span(Hit::App(n)).unwrap();
            assert!(place.end() <= end, "{n} is over what is at the right");
            assert_eq!(bar.hit(place.x + 20.0, y) == Some(Hit::App(n)), n / each == row, "{n} of {apps}, row {row}");
            assert_eq!(bar.marks[n][0].to().y, (n / each) as f32 * 40.0);
        }
        assert_eq!(bar.turn_at(true).is_some(), rows > 1);
        assert_eq!((bar.leads(false), bar.leads(true)), (row > 0, row + 1 < rows));
    }

    #[test]
    fn a_flat_bar_has_its_apps_in_rows() -> Result<()> {
        for look in [Look::Windows10, Look::Windows7] {
            let mut trial = Trial::of(look, Overflow::Compress)?;
            for many in [1, 5, 40, 12, 47, 90, 33] {
                trial.apps(many, 0)?;
                let rows = many.div_ceil(trial.bar.each());
                row_shows(&trial, 0, rows);
                for row in 1..rows {
                    assert!(trial.bar.travel(1.0)?);
                    row_shows(&trial, row, rows);
                }
                // Past the last one there is nothing, and it is not far back from there.
                trial.bar.travel(5.0)?;
                row_shows(&trial, rows - 1, rows);
                assert_eq!(trial.bar.travel(-9.0)?, rows > 1);
                row_shows(&trial, 0, rows);
            }
        }
        Ok(())
    }

    /// With its wider buttons, and what is before the first of them another width than a button.
    #[test]
    fn windows_81_has_its_apps_in_rows_too() -> Result<()> {
        let mut trial = Trial::of(Look::Windows81, Overflow::Compress)?;
        for many in [1, 26, 60, 7] {
            trial.apps(many, 0)?;
            let rows = many.div_ceil(trial.bar.each());
            row_shows(&trial, 0, rows);
            trial.bar.travel(9.0)?;
            row_shows(&trial, rows - 1, rows);
            trial.bar.travel(-9.0)?;
        }
        Ok(())
    }

    /// No place of it is dead, and each answers for itself.
    #[test]
    fn a_windows_81_bar_is_hit_from_end_to_end() -> Result<()> {
        let mut trial = Trial::of(Look::Windows81, Overflow::Compress)?;
        trial.apps(4, 0)?;
        let (bar, y) = (&trial.bar, trial.bar.ground().y + 39.0);
        assert!(bar.hit(0.0, y) == Some(Hit::Start) && bar.hit(50.0, y) == Some(Hit::Start) && bar.hit(51.0, y) == Some(Hit::App(0)));
        assert!(bar.hit(112.0, y) == Some(Hit::App(0)) && bar.hit(113.0, y) == Some(Hit::App(1)) && bar.hit(1919.0, y) == Some(Hit::Desktop));
        Ok(())
    }

    #[test]
    fn a_bar_suits_only_its_own_look() -> Result<()> {
        let all = [Look::Windows81, Look::Windows10, Look::Islands, Look::Base];
        for own in all {
            let trial = Trial::of(own, Overflow::Compress)?;
            assert_eq!(all.map(|look| trial.bar.suits(&Settings { look, ..Settings::default() })), all.map(|look| look == own));
        }
        Ok(())
    }

    #[test]
    fn a_flat_bar_shows_the_row_of_the_app_in_front() -> Result<()> {
        for look in [Look::Windows10, Look::Windows7] {
            let mut trial = Trial::of(look, Overflow::Compress)?;
            trial.apps(50, 0)?;
            let each = trial.bar.each();
            for front in [49, each, each - 1, 49] {
                trial.apps(50, front)?;
                row_shows(&trial, front / each, 50usize.div_ceil(each));
            }
            // The last one closes, and with it others: the row in sight is no more.
            trial.apps(3, 0)?;
            row_shows(&trial, 0, 1);
            // The room is another: the load goes, and there is a longer row.
            trial.apps(50, 49)?;
            trial.bar.busy(&trial.painter, &Default::default(), &[])?;
            assert!(trial.bar.each() > each);
        }
        Ok(())
    }

    #[test]
    fn the_arrows_of_a_flat_bar_are_one_over_the_other() -> Result<()> {
        for look in [Look::Windows10, Look::Windows7] {
            let mut trial = Trial::of(look, Overflow::Compress)?;
            trial.apps(50, 0)?;
            for next in [false, true] {
                let (x, y) = trial.bar.turn_at(next).unwrap();
                assert!(trial.bar.hit(x, y) == Some(Hit::Turn(next)) && trial.bar.on_rows(x, y));
            }
            // One is lit while it leads somewhere.
            let lit = |trial: &Trial| trial.bar.flat.as_ref().unwrap().lit.0;
            trial.bar.point(trial.bar.turn_at(true))?;
            assert!(lit(&trial) == Some(Hit::Turn(true)));
            trial.bar.travel(9.0)?;
            assert!(lit(&trial).is_none());
            trial.bar.travel(-9.0)?;
            // Small steps of a wheel add up to a notch, and begin again the other way.
            trial.bar.travel(0.6)?;
            trial.bar.travel(-0.6)?;
            trial.bar.travel(0.6)?;
            assert!(!trial.bar.leads(false));
            trial.bar.travel(0.4)?;
            assert!(trial.bar.leads(false));
        }
        Ok(())
    }

    #[test]
    fn an_app_dragged_on_a_flat_bar_stays_in_its_row() -> Result<()> {
        let mut trial = Trial::of(Look::Windows10, Overflow::Compress)?;
        trial.apps(50, 0)?;
        trial.bar.travel(1.0)?;
        let (each, y) = (trial.bar.each(), trial.bar.ground().y + 5.0);
        let x = trial.bar.span(Hit::App(each + 2)).unwrap().x + 20.0;
        trial.bar.grasp(x, y);
        // (Over the middle of the next it would wait, to be a folder with it.)
        assert_eq!(trial.bar.haul(&trial.painter, x + 48.0)?, None);
        assert_eq!(trial.bar.haul(&trial.painter, x + 75.0)?, Some((each + 2, each + 3)));
        assert_eq!(trial.bar.haul(&trial.painter, 1900.0)?, Some((each + 2, 2 * each - 1)));
        assert_eq!(trial.bar.haul(&trial.painter, 0.0)?, Some((each + 2, each)));
        Ok(())
    }

    /// The wheel takes it to another row, and only to the places of that one.
    #[test]
    fn an_app_dragged_on_a_flat_bar_goes_to_the_row_that_comes() -> Result<()> {
        let mut trial = Trial::of(Look::Windows10, Overflow::Compress)?;
        trial.apps(50, 0)?;
        let (each, y) = (trial.bar.each(), trial.bar.ground().y + 5.0);
        let x = trial.bar.span(Hit::App(2)).unwrap().x + 20.0;
        trial.bar.grasp(x, y);
        trial.bar.haul(&trial.painter, x + 30.0)?;
        assert!(trial.bar.travel(1.0)?);
        assert_eq!(trial.bar.haul(&trial.painter, 0.0)?, Some((2, each)));
        assert_eq!(trial.bar.haul(&trial.painter, 1900.0)?, Some((2, 2 * each - 1)));
        assert!(trial.bar.travel(-1.0)?);
        assert_eq!(trial.bar.haul(&trial.painter, 1900.0)?, Some((2, each - 1)));
        assert!(matches!(trial.bar.let_go()?, Some(Dropped::App)));
        // And the one that makes room for it in the row before takes its marks there.
        let mut now = trial.bar.shown.clone();
        let one = now.remove(2);
        now.insert(each, one);
        trial.bar.reseat(&now)?;
        for i in [each - 1, each] {
            assert_eq!(trial.bar.marks[i][0].to().y, trial.bar.tile_to(i).1, "{i} of {each}");
        }
        Ok(())
    }

    #[test]
    fn all_is_found_where_it_is_along_the_row() -> Result<()> {
        [Look::Islands, Look::Base].into_iter().try_for_each(found)
    }

    fn found(look: Look) -> Result<()> {
        let mut trial = Trial::of(look, Overflow::Scroll)?;
        trial.apps(40, 0)?;
        assert_eq!(trial.bar.fit, Given::default());
        let most = trial.bar.laid().1;
        assert!(most > 0.0);
        // The app in front is brought into sight, past the fade; then the wheel, to both ends.
        for front in [39, 0, 20] {
            trial.apps(40, front)?;
            trial.agrees();
            let x = trial.bar.middle(Hit::App(front));
            assert!((40.0..1880.0).contains(&x), "{front} at {x}");
        }
        let first = trial.bar.shapes().map(|s| s.x).into_iter().fold(f32::MAX, f32::min);
        while trial.bar.wish > 0.0 {
            assert!(trial.bar.travel(-1.0)?);
            trial.agrees();
        }
        assert!(trial.bar.shapes()[0].x >= 0.0 && first < 0.0);
        // A panel out of sight is seen while it is open, and the row goes back after.
        let clock = |trial: &Trial| trial.bar.shapes()[Part::Clock as usize].x;
        let was = clock(&trial);
        trial.bar.open(Some(Panel::Quick))?;
        let status = trial.bar.shapes()[Part::Status as usize];
        assert!(trial.seen(status), "{} {}", status.x, status.w);
        assert!(!trial.bar.travel(1.0)?);
        trial.bar.open(None)?;
        assert_eq!(clock(&trial), was);
        trial.agrees();
        // It fits: there is nowhere to go.
        trial.apps(2, 0)?;
        assert!(!trial.bar.travel(1.0)?);
        trial.agrees();
        Ok(())
    }
}
