//! Where each part of the bar goes, and all of it sent there.
use super::*;

impl Bar {
    /// Where on the screen somebody who comes from outside lands: the main pill, or the end of the bar that Start is at.
    pub(super) fn landing(&self) -> Shape {
        let [_, pill, apps, ..] = self.shapes();
        let side = apps.w.min(apps.h);
        if pill.w.min(pill.h) > 0.0 {
            return pill;
        }
        let (x, y) = self.pair((if self.start_end() == StartSide::End { self.run(apps).1 - side } else { 0.0 }, 0.0));
        Shape { x: apps.x + x, y: apps.y + y, w: side, h: side, ..apps }
    }

    /// How wide the tray's icons and the glyphs are together, with what a flat bar has between them. (All that is "wide" of a
    /// bar is along it.)
    pub(super) fn signs_width(&self) -> f32 {
        self.px(self.cell()) * self.tray.wide().div_ceil(self.abreast()) as f32 + self.system_width() + self.between()
    }

    pub(super) fn system_width(&self) -> f32 {
        // (On a bar of ours they are among the tray's icons.)
        if self.mixed() {
            return 0.0;
        }
        self.px(self.sign_wide()) * self.system.chars().count().div_ceil(self.abreast()) as f32
    }

    /// Where the pills belong now, each at its place in `Part` whatever their order on the screen (`order`).
    pub(super) fn shapes(&self) -> Row {
        let row = self.in_row();
        if self.unrowed() {
            let mut row = row;
            row[Part::Pill as usize] = self.lone(&row).unwrap_or(row[Part::Pill as usize]);
            return row;
        }
        self.beside_row(row)
    }

    /// The same, before a panel leaves its row for the side of a bar that stands.
    pub(super) fn in_row(&self) -> Row {
        let (row, most) = self.laid();
        let (x, y) = self.pair((self.along(&row, most), 0.0));
        row.map(|s| Shape { x: s.x - x, y: s.y - y, ..s })
    }

    /// The same with the row at its start, and how far along it can go: nothing, if the screen has room for all of it.
    /// One row, centred as a whole: when one changes width, its neighbours give way.
    /// Out of the way, as many px under the edge. All of it is worked out for the bottom edge, and turned to the bar's
    /// own at the end (`lumbak_core::edge`): "wide" is along the bar, and "high" from its edge into the screen.
    pub(super) fn laid(&self) -> (Row, f32) {
        if self.floats() {
            let mut row = [Shape { x: 0.0, y: self.screen.deep() + self.px(8.0), w: 0.0, h: 0.0, r: 0.0 }; Part::ALL.len()];
            row[self.free_part() as usize] = self.at();
            return (row, 0.0);
        }
        if let Some(row) = self.tab_row() {
            return (row, 0.0);
        }
        if let Some(flat) = &self.flat {
            return (self.flat_shapes(flat), 0.0);
        }
        let (width, height) = (self.screen.long(), self.screen.deep());
        let (h, foot, gap) = (self.px(self.high()), height - self.px(self.lift) + self.sunk(), self.gap());
        let sizes = self.part_sizes();
        // (What a call's time takes, out of an end of its pill, moves only those on that side of it.)
        let (before, more) = self.time_out().unwrap_or((true, 0.0));
        let mut widths = sizes.map(|s| s.0);
        widths[Part::Talk as usize] -= more;
        let gaps = widths.iter().filter(|w| **w > 0.0).count() as f32 - 1.0;
        let (total, air) = (widths.iter().sum::<f32>() + gaps * gap, self.air());
        let most = (total + 2.0 * air - width).max(0.0).ceil();
        let mut row = widths.map(|w| Shape { x: 0.0, y: foot - h, w, h, r: self.round_part(h) });
        let order = self.order();
        let in_order = order.map(|part| widths[part as usize]);
        let mut places = lumbak_core::order::places(in_order, self.cuts(), width, gap, air);
        if let Some(held) = order.iter().position(|part| *part == Part::Talk).filter(|_| more > 0.0) {
            places = lumbak_core::order::stretch(places, in_order, held, more, before, gap);
            row[Part::Talk as usize].w += more;
        }
        for (part, x) in order.into_iter().zip(places) {
            row[part as usize].x = x;
        }
        for (at, (w, tall)) in row.iter_mut().zip(sizes) {
            *at = match w {
                0.0 => Shape { y: height + self.px(8.0), w: h, ..*at },
                _ => Shape { y: foot - tall, h: tall, r: if tall > h { self.corner(self.px(28.0)) } else { self.round_part(h) }, ..*at },
            };
        }
        if self.joined() {
            row[Part::Clock as usize] = self.clock_in(row[Part::Status as usize], Shape { x: 0.0, y: foot - h, w: h, h, r: self.corner(h / 2.0) });
        }
        (row.map(|s| self.screen.turn(s)), most)
    }

    /// How big each part is, shut or open, along the bar and off its edge. (Of no width: it isn't in the row.)
    pub(super) fn part_sizes(&self) -> [(f32, f32); Part::ALL.len()] {
        let h = self.px(self.high());
        let apps_w = self.apps_long(self.step());
        // (A tray icon and a glyph have some air of their own in their cells.)
        let status_w = self.status_long();
        // Open, the pill is its panel: the same glass, its foot where it was. (At a side it leaves its row: `beside_row`. On one bar it
        // stays as it is, and so it does with the Start menu in the middle.)
        let open = self.open.filter(|panel| !self.stands() && !self.own_glass(*panel));
        let (pill_w, pill_h) = if open == Some(Panel::Home) { self.home_size() } else if self.unrowed() { (0.0, h) } else if let Some(card) = self.notice_size().filter(|_| !self.stands() && !self.apart()) { card } else { (self.pill_long(), h) };
        let (status_w, status_h) = match open {
            Some(Panel::Quick) => self.quick_size(),
            Some(Panel::Month) if self.joined() => self.dates_size(),
            _ => (status_w, h),
        };
        // (In the status pill it takes no place of its own: it is at the end of that one.)
        let clock = if self.joined() { (0.0, h) } else if open == Some(Panel::Month) { self.dates_size() } else { (self.clock_long(), h) };
        // With nothing to tell yet, a widget's pill takes no place: it waits under the edge of the screen.
        let [load, ai, devices, talk, notes] = Widget::ALL.map(|(widget, _)| self.widget_size(widget));
        let mut sizes = [load, (pill_w, pill_h), (apps_w, h), (status_w, status_h), clock, ai, devices, talk, notes];
        for (part, _) in Part::ALL.into_iter().filter(|(part, _)| self.is_gone(*part)) {
            sizes[part as usize] = (0.0, h);
        }
        sizes
    }

    /// From the ends of the screen to the first pill and the last.
    // (One bar goes to the very ends of its edge, and so do the parts there: the corners of the screen are theirs.)
    pub(super) fn air(&self) -> f32 {
        match self.mac_strip() {
            Some(_) => self.px(mac::AIR),
            None if self.base.is_some() => 0.0,
            None => self.px(GAP),
        }
    }

    /// So many px towards what a panel stands on: its foot, or its top in one that hangs.
    pub(super) fn edgeward(&self, by: f32) -> f32 {
        if self.screen.hangs() { -by } else { by }
    }

    /// The top of the pills' row in a pill that may be open: its foot, or its top in a bar at the top. (Its left, in one
    /// that stands.)
    pub(super) fn row_in(&self, pill: Shape) -> f32 {
        match self.screen.edge {
            Edge::Bottom => pill.y + pill.h - self.px(self.high()),
            Edge::Top => pill.y,
            Edge::Left | Edge::Right => pill.x,
        }
    }

    /// Whether that point of the screen's window is as deep as the pills' row, or between it and the edge: of an open
    /// panel, where its pill was.
    pub fn on_row(&self, at: (f32, f32)) -> bool {
        if let Some(on) = self.on_tab(at) {
            return on;
        }
        self.screen.point(at).1 >= self.screen.deep() - self.px(self.lift) + self.sunk() - self.px(self.high())
    }

    /// What takes the pointer, with the pills there.
    pub(super) fn take_pointer(&self, row: &Row) {
        let [load, pill, apps, status, clock, ai, devices, talk, notes] = *row;
        let [line, ground] = self.edge(row);
        let reach = |s: Shape| RECT { left: s.x as i32, top: s.y as i32, right: (s.x + s.w) as i32, bottom: (s.y + s.h) as i32 };
        let peek = self.peek.as_ref().filter(|p| !p.windows.is_empty()).map_or(pill, |p| p.at);
        let menu = |n| self.menu.iter().flat_map(|menu| menu.both()).nth(n).map_or(pill, |m| m.at);
        let start = self.start_at().unwrap_or(pill);
        let drawer = self.tray.at().or(self.folder_at()).unwrap_or(pill); // (one panel at a time)
        // (With the switcher on it, or a pill that can leave the bar in the hand, all of the monitor takes the pointer, for the switcher.)
        let whole = Shape::of(self.screen.size().0, self.screen.size().1, 0.0);
        let line = if self.lent || self.gripped() { reach(whole) } else { line };
        let flat = if self.apart() { self.flat_reach() } else { [pill; 3] };
        self.screen.reach(&[reach(flat[0]), reach(flat[1]), reach(flat[2]), reach(load), reach(ai), reach(devices), reach(talk), reach(notes), reach(pill), reach(if self.is_dock() { self.dock_box(self.above()) } else { apps }), reach(status), reach(clock), reach(self.hole().unwrap_or(pill)), reach(peek), reach(menu(0)), reach(menu(1)), reach(start), reach(drawer), reach(self.offer_reach().unwrap_or(pill)), line, ground]);
    }

    /// Send the pills where they belong, and take the pointer there.
    pub fn lay(&mut self) -> Result<()> {
        if self.floats() {
            return self.lay_afloat();
        }
        if self.open == Some(Panel::Home) {
            self.settle_home()?;
        }
        self.turn_off()?;
        self.lay_rows()?;
        let was = self.fit;
        let words = self.refit()?;
        self.seat_start(true)?;
        self.go_along()?;
        let row = self.shapes();
        self.take_pointer(&row);
        // Pressed, a pill (not a panel) gives a little around its middle, and swings back when let
        // go. What takes the pointer stays where it was. (On one bar it is the light under it that tells.)
        let risen = |i: usize, s: Shape| {
            if self.pair((s.w, s.h)).1 > self.px(self.high()) || self.pressed != Some(i) || self.apart() || self.is_dock() {
                return s;
            }
            let give = ((s.w * 0.0225).round(), (s.h * 0.0225).round());
            if self.is_tab() {
                // (Its foot stays on the edge.)
                let (s, give) = (self.screen.lay(s), self.pair(give));
                return self.screen.turn(Shape { x: s.x + give.0, y: s.y + give.1, w: s.w - 2.0 * give.0, h: s.h - give.1, ..s });
            }
            Shape { x: s.x + give.0, y: s.y + give.1, w: s.w - 2.0 * give.0, h: s.h - 2.0 * give.1, r: s.r - self.pair(give).1 }
        };
        self.glasses().into_iter().zip(row).enumerate().try_for_each(|(i, (glass, place))| match self.rides(i, place) {
            _ if self.is_off(i) => Ok(()), // (its tab has it, and where it waits: `gives`)
            _ if !self.holds_part(Part::ALL[i].0) && self.is_tab() => Ok(()),
            // (Not by a spring that is over at once: one so short had the compositor draw nothing of the bar any more.)
            _ if self.joint.cuts => glass.be(self.lifted(i, place).unwrap_or(place)),
            // (As one with the pill it is in, or beside.)
            Some((place, swing)) => glass.go_as(place, swing),
            None => glass.go(self.lifted(i, place).unwrap_or_else(|| risen(i, place))),
        })?;
        self.lay_tab()?;
        self.flow()?;
        self.lay_flat()?;
        self.lay_base()?;
        if let Some(panel) = self.board().filter(|_| self.apart()) {
            self.glass_of(panel).go(self.panel_at(panel))?;
        }
        self.lay_risen()?;
        self.lay_notice()?;
        self.lay_hud()?;
        if self.fit != was {
            self.give(was)?;
        }
        if words {
            self.stage()?;
        }
        self.tray.follow(&self.status, self.before_tray() - self.status_long() / 2.0, (self.signs_width(), self.px(self.cell()) * self.tray.before() as f32), self.system_width())?;
        self.part_line()?;
        if self.has_here(Part::Status) {
            crate::acts::signs::placed(self.screen.input(), || self.tray_places());
        }
        Ok(())
    }

    /// The middle of what the pointer can rest on, along the bar.
    pub(super) fn middle(&self, on: Hit) -> f32 {
        if let Some(at) = self.span(on) {
            return at.x + at.w / 2.0;
        }
        let row @ [_, pill, apps, status, clock, ..] = self.shapes();
        let (tray, apps) = (self.run(status).0 + self.before_tray(), self.run(apps).0);
        let half = |s: Shape| {
            let (from, long) = self.run(s);
            from + long / 2.0
        };
        match on {
            Hit::App(n) => apps + self.tile_at(n) + self.px(self.slot()) / 2.0,
            Hit::Inside(n) => half(self.folder_cell(n).unwrap_or(row[2])),
            Hit::Start => half(self.start_tile()),
            Hit::Tray(n) => half(self.tray_cell(n)),
            Hit::Arrow => tray + self.px(self.cell()) * (self.tray.before() as f32 + 0.5),
            // (Of those before the magnifier, where there is one.)
            Hit::System if self.mixed() => {
                let of = |name| self.mixed_box(|c| flyout::kind(c) == name);
                half(of("network").or_else(|| of("sound")).unwrap_or(status))
            }
            Hit::System => tray + self.signs_width() - self.system_width() / 2.0 - self.seek_box().map_or(0.0, |at| at.w),
            Hit::Sign(n) => half(self.sign_box(|c| self.system.chars().nth(n) == Some(c)).unwrap_or(status)),
            Hit::Seek => half(self.seek_box().unwrap_or(status)),
            Hit::Clock => half(clock),
            Hit::Notes => {
                let (from, long) = self.day_pile();
                from + long / 2.0
            }
            Hit::Widget(widget) => half(row[widget.part() as usize]),
            Hit::Tasks | Hit::Again | Hit::Bluetooth => self.head_button().map_or(0.0, |(_, b)| half(b)),
            Hit::Talk(key) => self.talk_foot(key).map_or(0.0, |at| self.pair(at).0),
            Hit::Home(Spot::Own) => self.own_place().map_or(0.0, half),
            Hit::Home(spot) => half(self.block_spot(spot).or_else(|| self.home_spot(spot)).unwrap_or(pill)),
            Hit::Quick(..) | Hit::Found(_) | Hit::Choose(_) => half(self.sign_at(on).unwrap_or(pill)),
            Hit::Choice(_) => half(self.drawer_box(on).unwrap_or(status)),
            _ => half(pill),
        }
    }
}
