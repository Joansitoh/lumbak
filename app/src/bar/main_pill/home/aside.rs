//! The panels that are only a part of it: those of a pill of its own, and the blocks.
use super::*;

impl Bar {
    /// What the clock's panel is made of, or that of the notifications' own pill.
    pub(in crate::bar) fn aside_of(&mut self, panel: Panel) -> &mut Pieces {
        if panel == Panel::Month { &mut self.dates } else { &mut self.news.pieces }
    }

    /// The clock's panel, or that of the notifications' own pill, shows what of `home` is there and not in the main pill's: the
    /// notifications, as many as there is room for, and under them the month, which is always as high. Told before it opens,
    /// and while it is open. (Any other panel: nothing.)
    pub fn aside(&mut self, painter: &Painter, panel: Panel, home: &Home, icons: &mut Icons) -> Result<()> {
        if !matches!(panel, Panel::Month | Panel::Widget(Widget::Notes)) {
            return Ok(());
        }
        if self.centered(panel) {
            return self.center(painter, home, icons);
        }
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (edge, air, wide) = (px(EDGE), px(EDGE - 6.0), px(WIDE));
        let (inner, tall, dates) = (wide - 2.0 * edge, self.month_high(), panel == Panel::Month);
        // (Joined, the month is under the quick settings.)
        // The day may be there, over the month in the place of all the rest or under it.
        let day = self.day_in(panel);
        let over = day.filter(|day| !day.under);
        let (news, calendar) = ((!dates || self.news_in() == News::Clock) && over.is_none(), dates && self.month_apart() && !self.joined());
        let (gap, mut piles) = (px(6.0), if news { self.piles(panel, home, MANY) } else { Vec::new() });
        let mut tops = news && self.tops(panel, home, !piles.is_empty());
        let highs: Vec<f32> = piles.iter().map(|p| self.pile_high(p) + gap).collect();
        if self.open != Some(panel) && calendar {
            self.joint.as_left();
        }
        let mut bare = 2.0 * air + day.filter(|day| day.under).map_or(0.0, |day| day.high) + if tops && piles.is_empty() { px(HEADS) } else { 0.0 };
        let one = self.one_whole(&piles, home, inner)?;
        // Folded it leaves its room to the notifications, but where they are over what folds it: it would go from under the pointer.
        let shut = calendar && self.joint.folded();
        let line = if shut { px(MONTH) } else { tall };
        let kept_high = if self.screen.hangs() { tall } else { line };
        let ((some, month), rest) = self.with_rest(panel, gap, |rest| {
            let of = |month: f32| fits(self.tallest(), bare + one + rest, &highs, px(HEADS), month);
            let (some, month) = of(if calendar { tall + px(8.0) } else { 0.0 });
            (if month && kept_high < tall { of(kept_high + px(8.0)).0 } else { some }, month)
        });
        bare += rest;
        piles.truncate(some);
        let month = calendar && (month || some == 0);
        // (Over the month only if there is room for both, and where Windows lets us know.)
        let knows = piles.is_empty() && news && home.quiet.is_some();
        let fits = |more: f32| !month || bare + kept_high + more <= self.tallest();
        let heads = if knows && !tops && fits(px(HEADS)) { px(HEADS) } else { 0.0 };
        let says = piles.is_empty() && (!month || knows && fits(heads + px(NOTE + 8.0)));
        let none = if !says { 0.0 } else { px(if month { NOTE + 8.0 } else { NOTE }) };
        (tops, bare) = (tops || heads > 0.0, bare + heads);
        if dates {
            self.joint.aside = month;
        }
        // How high it is with every stack folded; and the room that leaves is for those that aren't.
        let after = |month: bool| if month { px(8.0) } else { -gap };
        let folded = bare + if month { kept_high } else { 0.0 } + if piles.is_empty() { none } else { px(HEADS) + highs[..some].iter().sum::<f32>() + after(month) };
        let grown = self.pieces(panel).grown;
        // (With the day in their place, the stacks wait as they were.)
        if over.is_none() {
            self.give_room(panel, home, &mut piles, (wide, folded), gap)?;
        }

        let opening = self.open != Some(panel);
        let old = kept(std::mem::take(&mut self.aside_of(panel).parts), opening);
        let mut told = Told { stand: if dates { &self.dates.stand } else { &self.news.pieces.stand }, old, parts: Vec::new() };
        let (mut y, mut can) = (over.map_or(air, |day| day.high), None);
        if tops {
            self.news((edge, y, inner), Top::Day(home.date, home.notes.len()), (home.quiet, piles.iter().any(|p| !p.is_off())), &mut told)?;
            y += px(HEADS);
        }
        if !piles.is_empty() {
            y = self.show_piles((painter, panel), home, &piles, icons, ((edge, y, inner), gap), &mut told)? + after(month);
        } else if says {
            self.no_news((edge, y, inner), home.quiet.filter(|_| !tops), &mut told)?;
            y += none;
        }
        if month {
            // (The day is over the notifications already.)
            self.folding_month(home, (edge, y, inner), px(WEEK), if tops { home.month } else { home.date }, &mut told)?;
            if !shut {
                can = self.day_beside(panel, home, (edge, y, inner), air, !self.screen.hangs(), &mut told)?;
            }
            y += line + day.filter(|day| day.under).map_or(0.0, |day| day.high);
        }
        let Told { old, parts, .. } = told;
        self.day_is(can, home);
        self.aside_is(painter, (panel, home), (old, parts), (piles, grown), (wide, y + air))
    }

    /// Such a panel is those parts now, where it was the `old` ones, and of that size; its stacks had `grown` so much.
    pub(in crate::bar) fn aside_is(&mut self, painter: &Painter, (panel, home): (Panel, &Home), (mut old, mut parts): (Vec<Part>, Vec<Part>), (piles, grown): (Vec<crate::bar::main_pill::stacks::Pile>, (f32, bool)), (wide, high): (f32, f32)) -> Result<()> {
        let (scale, opening) = (self.screen.scale, self.open != Some(panel));
        let px = move |v: f32| (v * scale).round();
        self.boxes(painter, home, &mut parts, opening)?;
        self.day_told(painter, &mut parts)?;

        let spots = spots_of(&parts, self.soft());
        let pieces = self.aside_of(panel);
        let moved = grown != pieces.grown;
        let was = std::mem::replace(&mut pieces.size, (wide, high)).1;
        self.spots = spots;
        if panel != Panel::Month {
            self.widgets[Widget::Notes as usize].size = (wide, high);
        }
        if opening {
            // Nobody sees it: everything is in its place, and what is gone is dropped.
            self.panes(&parts, None)?;
            let spots = std::mem::take(&mut self.spots);
            let pieces = self.aside_of(panel);
            pieces.relight(&parts, &spots, Swing::alone())?;
            (pieces.parts, pieces.piles) = (parts, piles);
            pieces.stand.tall(high, None)?;
            pieces.parts.iter().try_for_each(|p| p.piece.put(p.x, high - p.y))?;
            self.spots = spots;
            let parts = std::mem::take(&mut self.aside_of(panel).parts);
            let turned = self.unfolds(&parts, &[], true);
            self.aside_of(panel).parts = parts;
            return turned;
        }
        // (With the glass as it was, its last swing is one of long ago: what is moved by that would begin again from where it was then.)
        let swing = if was != high || moved {
            self.lay()?;
            self.glass_of(panel).swing()
        } else {
            Swing::alone()
        };
        let (swing, way) = (swing, crate::bar::row::joined::turns(&old, &parts, home.shown, px(40.0)));
        self.slides(&piles, &mut parts, &mut old, high, swing)?;
        self.panes(&parts, Some(swing))?;
        let after = self.edgeward(if high > was { px(10.0) } else { -px(10.0) });
        let spots = std::mem::take(&mut self.spots);
        let pieces = self.aside_of(panel);
        pieces.relight(&parts, &spots, swing)?;
        pieces.stand.tall(high, Some(swing))?;
        self.spots = spots;
        comes(&parts, &old, high, (swing, after, way), px)?;
        self.unfolds(&parts, &old, false)?;
        let writes = parts.iter().any(|p| p.key == Key::Write);
        let pieces = self.aside_of(panel);
        (pieces.parts, pieces.piles) = (parts, piles);
        for p in old {
            goes(&p, false, false, way, px)?;
            self.bin(p);
        }
        self.keep_draft(painter, |id| id == TODO && writes || home.notes.iter().any(|n| n.0 == id))
    }

    /// A block of the Start menu shows that much of `home`, on pieces of its own in `held`, painted as the panel's are: so wide, from
    /// the block's top down, and in the middle of `room` px if it is lower. How high it is, and what a click on it can land on.
    pub(in crate::bar) fn home_block(&mut self, kind: Kind, (wide, room): (f32, f32), held: &mut Pieces, painter: &Painter, home: &Home, icons: &mut Icons) -> Result<(f32, Spots)> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let opening = held.parts.is_empty();
        let mut deck = held.deck.take();
        let mut told = Told { stand: &held.stand, old: std::mem::take(&mut held.parts), parts: Vec::new() };
        let mid = |high: f32| ((room - high) / 2.0).round().max(0.0);
        let nothing = |told: &mut Told, what: &'static str| -> Result<f32> {
            let (w, h) = self.dim.measure(what)?;
            let w = w.ceil().min(wide);
            told.show(Key::Nothing(what), (((wide - w) / 2.0).round(), mid(h)), (w + 1.0, h.ceil()), String::new(), &mut |dc, _| self.dim.draw(dc, what, 0.0, 0.0, w + 1.0))?;
            Ok(h)
        };
        let high = match kind {
            Kind::Date => {
                let (big, title, dim) = (&self.big, &self.title, &self.dim);
                let ((tw, th), (_, gh), (_, dh)) = (big.measure(home.time)?, title.measure(home.greeting)?, dim.measure(home.date)?);
                // (Narrow, only the time and the day under it.)
                if wide >= px(BOTH) {
                    let (left, high) = (wide - tw - px(16.0), gh + px(4.0) + dh);
                    told.show(Key::Greets, (0.0, mid(high)), (left, high.ceil()), format!("{}\n{}", home.greeting, home.date), &mut |dc, _| {
                        title.draw(dc, home.greeting, 0.0, 0.0, left)?;
                        dim.draw(dc, home.date, 0.0, gh + px(4.0), left)
                    })?;
                    told.show(Key::Head, (wide - tw.ceil(), mid(th)), (tw.ceil() + 1.0, th.ceil()), home.time.to_string(), &mut |dc, _| big.draw(dc, home.time, 0.0, 0.0, f32::MAX))?;
                } else {
                    let top = mid(th + dh);
                    told.show(Key::Head, (0.0, top), (tw.ceil() + 1.0, th.ceil()), home.time.to_string(), &mut |dc, _| big.draw(dc, home.time, 0.0, 0.0, f32::MAX))?;
                    told.show(Key::Greets, (0.0, top + th), (wide, dh.ceil()), home.date.to_string(), &mut |dc, _| dim.draw(dc, home.date, 0.0, 0.0, wide))?;
                }
                room
            }
            Kind::Calendar => {
                let week = ((room - px(MONTH + DAYS)) / 6.0).floor().clamp(px(20.0), px(WEEK));
                self.month(home, (0.0, 0.0, wide), week, None, &mut told)?;
                px(MONTH + DAYS) + 6.0 * week
            }
            Kind::Playing if home.track.is_none() => nothing(&mut told, crate::say("Nothing is playing", "No suena nada"))?,
            Kind::Playing => {
                self.song_card(painter, home, icons, (0.0, mid(px(PLAYING)), wide), (true, !opening), (&mut told, &mut deck))?;
                px(PLAYING)
            }
            Kind::Timer if room >= px(DIAL.0) => {
                self.dial(painter, home, (wide, room), &mut told)?;
                room
            }
            Kind::Week => {
                let high = room.min(px(60.0));
                self.week(home, (mid(high), wide, high), &mut told)?;
                high
            }
            Kind::Todo => self.todo(home, wide, &mut told)?,
            Kind::Timer => {
                self.timers(home, (0.0, mid(px(ROW)), wide), &mut told)?;
                px(ROW)
            }
            Kind::Notes if home.notes.is_empty() => nothing(&mut told, crate::say("No new notifications", "No hay notificaciones nuevas"))?,
            Kind::Notes => {
                self.news((0.0, 0.0, wide), Top::Block, (None, true), &mut told)?;
                home.notes.iter().take(MANY).try_fold(px(NEWS), |y, note| {
                    let card = Card { cross: Spot::Dismiss(note.0), open: true, up: false, near: true, block: true, keyed: false };
                    self.note(painter, note, card, icons, (0.0, y, wide), &mut told).map(|high| y + high + px(4.0))
                })?
            }
            _ => 0.0,
        };
        let Told { old, mut parts, .. } = told;
        self.boxes(painter, home, &mut parts, opening)?;
        self.moves(painter, home, &mut parts, opening)?;
        let (spots, way, stays) = (spots_of(&parts, self.soft()), turned(&old, home.shown, px(40.0)), home.track.is_some());
        deck.iter_mut().try_for_each(|deck| deck.rides(0.0, None))?;
        held.deck = deck;
        if opening {
            parts.iter().try_for_each(|p| p.piece.put(p.x, -p.y))?;
        } else {
            comes(&parts, &old, 0.0, (Swing::alone(), px(10.0), way), px)?;
        }
        held.parts = parts;
        held.count();
        let card = held.parts.iter().any(|p| p.new && p.key == Key::Card);
        for p in old {
            goes(&p, card, stays, way, px)?;
            self.bin(p);
        }
        Ok((high, spots))
    }
}
