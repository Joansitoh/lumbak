//! The film: what is on the stage, and what each beat of it moves.
use super::*;

/// The apps are nobody's: a sign each.
pub(super) const SIGNS: [&str; MOST] = ["\u{E8B7}", "\u{E774}", "\u{E715}", "\u{E8D6}", "\u{E943}", "\u{E8BD}", "\u{E91B}", "\u{E787}", "\u{E719}", "\u{E722}"];

/// The network, the sound and the battery.
pub(super) const STATUS: [&str; 3] = ["\u{E701}", "\u{E767}", "\u{E83F}"];

/// What the old bar's glass was over what is behind.
pub(super) const PALE: Color = Color { A: 20, ..WHITE };

/// From light to the bar's own glass, by way of the accent.
pub(super) const COOLS: u32 = 850;

pub(super) fn draw_mid(dc: &Context, text: &Text, what: &str, (x, y): Point) -> Result<()> {
    let (w, h) = text.measure(what)?;
    text.draw(dc, what, x - w / 2.0, y - h / 2.0, f32::MAX)
}

/// All that is seen in the window, in its places of before or, if it `rests`, of after.
pub(super) struct Stage {
    /// What holds the rest; and in it, what holds the glasses.
    pub(super) all: Surface,
    pub(super) row: Surface,
    /// The light behind, in the old accent and in the new one; and the one that crosses the window.
    pub(super) halos: [Mote; 2],
    pub(super) flare: Mote,
    /// The old bar, which is the apps' pill after.
    pub(super) bar: Glass,
    pub(super) pills: Vec<Glass>,
    /// All the old bar has but its icons.
    pub(super) face: Mote,
    pub(super) icons: Vec<Mote>,
    /// What each pill says.
    pub(super) told: [Surface; 4],
    pub(super) puppet: Option<Puppet>,
    /// What there is to click, and whether it is there yet: it is painted before the film begins.
    pub(super) leaves: [Frame; PARTS],
    pub(super) _card: Option<Plate>,
    pub(super) offered: bool,
    /// Where everything goes.
    pub(super) size: (f32, f32),
    pub(super) scale: f32,
    pub(super) new: Row,
    pub(super) rest: Row,
}

impl Stage {
    pub(super) fn new(painter: &Painter, window: &Window, old: &Old, lines: Option<&[String]>, rests: bool) -> Result<Stage> {
        let (size, on) = (window.fit(SIZE.0, SIZE.1), window.scale());
        let scale = on * (size.0 / (SIZE.0 * on)).min(size.1 / (SIZE.1 * on)).min(1.0);
        let px = |v: f32| (v * scale).round();
        let (was, new, rest) = (strip(old, size, scale), row(old.pins, size.0, px(HEART), scale), row(old.pins, size.0, px(REST), scale));
        let (all, there) = (Surface::new(painter, 1, 1)?, Surface::new(painter, 1, 1)?);
        let over = all.visual().Children()?;

        // The lights: one small picture each, which only gets bigger.
        let light = |tint: Color, at: Berth| {
            let clear = |part: u8| Color { A: part, ..tint };
            let side = 256.0;
            let mote = Mote::new(painter, (side, side), at, |dc| {
                ball(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: 0.0 }, (0.5, 0.5), &[(0.0, clear(200)), (0.25, clear(130)), (0.55, clear(44)), (0.8, clear(10)), (1.0, clear(0))])
            })?;
            mote.visual().SetOpacity(0.0)?;
            over.InsertAtTop(mote.visual())?;
            Ok::<_, windows::core::Error>(mote)
        };
        let old_light = Berth { mid: middle(was.at), size: (was.at.w.max(px(200.0)) * 1.5, was.at.h.max(px(200.0)) * 1.5) };
        let halos = [light(accent::colour(old.accent), old_light)?, light(accent::now(), if rests { glow(&rest, size) } else { Berth { mid: (size.0 / 2.0, px(HEART)), size: (px(400.0), px(300.0)) } })?];
        halos[rests as usize].visual().SetOpacity(if rests { DUSK } else { DAWN })?;
        over.InsertAtTop(there.visual())?;
        let flare = light(WHITE, Berth { mid: (size.0 / 2.0, px(HEART)), size: (px(260.0), px(120.0)) })?;

        let (at, tint) = if rests { (rest.pills[APPS], painter.dyed(TINT)) } else { (was.at, PALE) };
        let bar = Glass::within(painter, there.visual(), scale, at, tint)?;

        let ink = |size: f32, weight, tint| Text::new(painter, size, weight, tint);
        let (small, sign) = (ink((13.0 * was.k).round(), 500, WHITE)?, Text::glyphs(painter, (16.0 * was.k).round(), WHITE)?);
        let clock = crate::clock(false, false).0;
        let face = Mote::new(painter, (was.at.w, was.at.h), Berth { mid: middle(was.at), size: (was.at.w, was.at.h) }, |dc| {
            let (x, y) = (was.at.x, was.at.y);
            was.boxes.iter().try_for_each(|(at, tint)| fill(dc, Shape { x: at.x - x, y: at.y - y, ..*at }, *tint))?;
            STATUS.iter().zip(was.signs).try_for_each(|(what, at)| draw_mid(dc, &sign, what, (at.0 - x, at.1 - y)))?;
            draw_mid(dc, &small, &clock, (was.clock.0 - x, was.clock.1 - y))
        })?;
        over.InsertAtTop(face.visual())?;
        if rests {
            face.visual().SetOpacity(0.0)?;
        }

        // Painted as big as they are ever seen: at the end, or as they were if they were bigger.
        let side = was.icon.max(new.icon);
        let mark = Text::glyphs(painter, (side * 0.56).round(), Color { A: 255, R: 30, G: 34, B: 44 })?;
        let icons = (0..=old.pins).map(|n| {
            let (from, to) = (Berth::square(was.icons[n], was.icon), Berth::square(rest.icons[n], rest.icon));
            let mote = Mote::new(painter, (side, side), if rests { to } else { from }, |dc| {
                if n == 0 {
                    return four(dc, side);
                }
                fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: side * 0.24 }, Color { A: 236, ..WHITE })?;
                draw_mid(dc, &mark, SIGNS[n - 1], (side / 2.0, side / 2.0))
            })?;
            over.InsertAtTop(mote.visual())?;
            Ok(mote)
        });
        let icons = icons.collect::<Result<Vec<_>>>()?;

        let told = says(painter, &new, old.pins, &clock)?;
        let (texts, side) = (pens(painter, scale, 24.0)?, rest.pills[0].x.min(px(64.0)));
        let at = part_at(OFFER, scale, size);
        let mut words = plan(OFFER, lines, side, &texts, scale, size)?;
        let card = if lines.is_some_and(|l| !l.is_empty()) {
            words.fills.pop().map(|(at, tint)| Plate::new(painter, at, tint)).transpose()?
        } else { None };
        let left = |y: f32, h| Shape { x: 0.0, y: px(WORDS - UNDER) + px(y), w: card.as_ref().map_or(at.w, |card| card.to().x), h: px(h), r: 0.0 };
        let mut areas = vec![left(-65.0, 40.0), left(-25.0, 32.0)];
        areas.extend(words.spots.iter().map(|(at, _)| *at));
        if let Some(card) = &card {
            let at = card.to();
            for i in 0..lines.map_or(0, |l| l.len().min(LINES)) {
                areas.push(Shape { y: at.y + px(8.0) + px(36.0) * i as f32, h: px(36.0), ..at });
            }
        }
        let offer = Frame::new(painter, words, at, &areas)?;
        if let Some(card) = &card {
            offer.back.visual().Children()?.InsertAtBottom(card.visual())?;
        }
        let at = part_at(1, scale, size);
        let close = Frame::new(painter, plan(1, lines, side, &texts, scale, size)?, at, &[Shape { x: 0.0, y: 0.0, ..at }])?;
        let leaves = [offer, close];
        leaves[OFFER].back.visual().SetOpacity(if rests { 1.0 } else { 0.0 })?;
        for leaf in &leaves {
            over.InsertAtTop(leaf.back.visual())?;
        }
        let mut stage = Stage { all, row: there, halos, flare, bar, pills: Vec::new(), face, icons, told, puppet: None, leaves, _card: card, offered: rests, size, scale, new, rest };
        stage.bar.rest(stage.told[APPS].visual())?;
        stage.bar.hold(stage.told[APPS].visual())?;
        if rests {
            stage.part(painter, None, painter.dyed(TINT))?;
            stage.puppet = Some(tour::character(painter, stage.px(FIGURE), stage.stands(), false)?);
            stage.show_puppet()?;
        } else {
            stage.told.iter().try_for_each(|said| said.visual().SetOpacity(0.0))?;
        }
        window.hold(stage.all.visual())?;
        Ok(stage)
    }

    pub(super) fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// The pills but the apps', all where that is now (`from`) or each in its last place.
    pub(super) fn part(&mut self, painter: &Painter, from: Option<Shape>, tint: Color) -> Result<()> {
        for n in (0..4).filter(|n| *n != APPS) {
            let pill = Glass::within(painter, self.row.visual(), self.scale, from.unwrap_or(self.rest.pills[n]), tint)?;
            pill.rest(self.told[n].visual())?;
            pill.hold(self.told[n].visual())?;
            self.pills.push(pill);
        }
        Ok(())
    }

    /// Where the character stands: on the main pill.
    pub(super) fn stands(&self) -> Foothold {
        let on = self.rest.pills[0];
        Foothold { mid: on.x + on.w / 2.0, foot: on.y, side: self.px(FIGURE) }
    }

    pub(super) fn show_puppet(&self) -> Result<()> {
        self.puppet.iter().try_for_each(|puppet| self.all.visual().Children()?.InsertAtTop(puppet.visual()))
    }

    /// The four glasses go to their places in `row`, and the icons with theirs.
    pub(super) fn settle(&self, row: &Row, swing: Swing) -> Result<()> {
        let others = [0, 2, 3].map(|n| row.pills[n]);
        self.bar.go_as(row.pills[APPS], swing)?;
        self.pills.iter().zip(others).try_for_each(|(pill, at)| pill.go_as(at, swing))?;
        self.icons.iter().zip(&row.icons).try_for_each(|(icon, at)| icon.go(Berth::square(*at, row.icon), swing))
    }

    pub(super) fn beat(&mut self, painter: &Painter, beat: Beat) -> Result<()> {
        let heart = (self.size.0 / 2.0, self.px(HEART));
        let (n, side) = (self.icons.len(), self.new.icon);
        // As wide as its icons in two rows are, and some air.
        let hold = (n.div_ceil(2) as f32 * self.px(44.0) + self.px(84.0), self.px(HEAP));
        let gather = |swing, times: f32, apart: f32| {
            self.icons.iter().zip(heap(n, heart, apart)).try_for_each(|(icon, at)| icon.go(Berth::square(at, side * times), swing))
        };
        match beat {
            Beat::Gather => {
                let swing = Swing::slow(0.082);
                self.bar.go_as(around(heart, hold), swing)?;
                self.face.go(Berth { mid: heart, size: (hold.0 * 0.6, hold.1 * 0.3) }, swing)?;
                self.face.show(0.0, 260)?;
                gather(swing, 0.9, self.px(38.0))?;
                for (i, icon) in self.icons.iter().enumerate() {
                    let bend = if i < n.div_ceil(2) { -30.0 } else { 30.0 };
                    icon.arc(self.px(bend), 350 + 16 * i as u32)?;
                }
                self.halos[0].go(Berth { mid: heart, size: (self.px(560.0), self.px(420.0)) }, swing)?;
                self.halos[0].show(0.7, 700)
            }
            Beat::Wake => {
                let on = Foothold { mid: heart.0, foot: heart.1 - hold.1 / 2.0, side: self.px(FIGURE) };
                let puppet = tour::character(painter, on.side, Foothold { side: 1.0, ..on }, true)?;
                puppet.hop(&[on], 0)?;
                Mood::Wake.say(&puppet, 0)?;
                self.puppet = Some(puppet);
                self.show_puppet()
            }
            Beat::Press => {
                let swing = Swing::slow(0.039);
                let low = around(heart, (hold.0 * 1.2, self.px(PRESSED)));
                self.bar.go_as(low, swing)?;
                self.bar.cool(&[(1.0, accent::now())], 220)?;
                gather(swing, 0.8, self.px(32.0))?;
                if let Some(puppet) = &self.puppet {
                    puppet.ride(Foothold { mid: heart.0, foot: low.y, side: self.px(FIGURE) }, swing)?;
                    Mood::Nod.say(puppet, 0)?;
                }
                self.halos[0].show(0.92, 220)?;
                self.flare.show(0.38, 220)
            }
            Beat::Give => {
                self.part(painter, Some(self.bar.now()), accent::now())?;
                self.settle(&self.new, Swing::grows())?;
                for (i, icon) in self.icons.iter().enumerate() {
                    let spread = (i as f32 - (n - 1) as f32 * 0.5).abs();
                    icon.arc(self.px(-18.0 - spread * 8.0), 380 + 24 * i as u32)?;
                }
                if let Some(puppet) = &self.puppet {
                    puppet.hop(&[Foothold { foot: self.new.pills[0].y, ..self.stands() }], 0)?;
                }
                let cools = [(0.22, accent::now()), (0.50, Color { A: 166, ..accent::now() }), (1.0, painter.dyed(TINT))];
                self.pills.iter().chain([&self.bar]).try_for_each(|pill| pill.cool(&cools, COOLS))?;
                for (i, said) in self.told.iter().enumerate() {
                    said.fade_after(340 + i as u32 * 45, 1.0)?;
                }
                let slow = Swing::slow(0.10);
                self.flare.go(Berth { mid: heart, size: (self.size.0 * 1.8, self.px(20.0)) }, slow)?;
                self.flare.show(0.0, 460)?;
                self.halos[0].show(0.0, 420)?;
                self.halos[1].go(glow(&self.new, self.size), slow)?;
                self.halos[1].show(0.7, 240)
            }
            Beat::Rest => {
                self.settle(&self.rest, Swing::alone())?;
                self.halos[1].go(glow(&self.rest, self.size), Swing::alone())?;
                // (It goes up on its pill, as the pill goes: in a hop of its own it was over the pill's words for a moment.)
                if let Some(puppet) = &self.puppet {
                    puppet.ride(self.stands(), Swing::alone())?;
                    Mood::Delight.say(puppet, 200)?;
                }
                self.halos[1].show(DUSK, 650)
            }
            Beat::Offer => {
                self.offered = true;
                self.leaves[OFFER].back.fade(1.0)?;
                self.leaves[OFFER].enter(self.scale, 0)
            }
        }
    }

    /// Skipping retargets the same glasses and icons from wherever Windows has them.
    pub(super) fn finish(&mut self, painter: &Painter) -> Result<()> {
        if self.pills.is_empty() {
            self.part(painter, Some(self.bar.now()), PALE)?;
        }
        self.face.show(0.0, 100)?;
        self.flare.show(0.0, 100)?;
        self.halos[0].show(0.0, 150)?;
        for icon in &self.icons {
            icon.arc(0.0, 160)?;
        }
        for glass in self.pills.iter().chain([&self.bar]) {
            glass.cool(&[(1.0, painter.dyed(TINT))], 240)?;
        }
        for text in &self.told {
            text.fade_after(180, 1.0)?;
        }
        if self.puppet.is_none() {
            let at = self.stands();
            self.puppet = Some(tour::character(painter, at.side, Foothold { side: 1.0, ..at }, true)?);
            self.show_puppet()?;
        }
        self.beat(painter, Beat::Rest)?;
        self.beat(painter, Beat::Offer)
    }

    /// What can be clicked at that point: the part, and which of its spots.
    pub(super) fn under(&self, (x, y): Point) -> Option<(usize, usize)> {
        (0..PARTS).rev().filter(|&n| n != OFFER || self.offered).find_map(|n| {
            let at = part_at(n, self.scale, self.size);
            self.leaves[n].spots.iter().position(|(spot, _)| inside(spot, x - at.x, y - at.y)).map(|i| (n, i))
        })
    }
}

/// How much is seen of the light behind the old bar, and of the one the new bar keeps.
pub(super) const DAWN: f32 = 0.4;

pub(super) const DUSK: f32 = 0.42;

/// The light behind the new bar: from side to side, and low.
pub(super) fn glow(row: &Row, size: (f32, f32)) -> Berth {
    Berth { mid: (size.0 / 2.0, row.icons[0].1), size: (size.0 * 1.3, size.1 * 0.62) }
}

/// The old button of Start, which the new one has too: four squares.
pub(super) fn four(dc: &Context, side: f32) -> Result<()> {
    let u = side * 0.88 / 24.0;
    let at = |n: f32| side * 0.06 + (3.0 + n * 10.0) * u;
    [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].into_iter().try_for_each(|(x, y)| fill(dc, Shape { x: at(x), y: at(y), w: 8.0 * u, h: 8.0 * u, r: 2.2 * u }, Color { A: 235, ..WHITE }))
}

/// What the pills say, each as big as its pill.
pub(super) fn says(painter: &Painter, new: &Row, pins: usize, clock: &str) -> Result<[Surface; 4]> {
    let px = |v: f32| (v * new.k).round();
    let (text, sign) = (Text::new(painter, px(13.0), 600, WHITE)?, Text::glyphs(painter, px(GLYPH), WHITE)?);
    let paint = |n: usize| {
        let (w, h) = (new.pills[n].w, new.pills[n].h);
        let there = Surface::new(painter, w as u32, h as u32)?;
        there.paint(|dc| match n {
            0 => draw_mid(dc, &text, crate::greeting_now(), (w / 2.0, h / 2.0)),
            APPS => [(1, 14.0, accent::now()), (2, 5.0, Color { A: 153, ..WHITE }), (4, 5.0, Color { A: 153, ..WHITE })].into_iter().filter(|mark| mark.0 <= pins).try_for_each(|(n, wide, tint)| {
                let mid = new.icons[n].0 - new.pills[APPS].x;
                fill(dc, Shape { x: mid - (px(wide) / 2.0).round(), y: h - px(5.5), w: px(wide), h: px(3.0), r: px(1.5) }, tint)
            }),
            2 => STATUS.iter().enumerate().try_for_each(|(n, what)| draw_mid(dc, &sign, what, (w / 2.0 + (n as f32 - 1.0) * px(SIGN), h / 2.0))),
            _ => draw_mid(dc, &text, clock, (w / 2.0, h / 2.0)),
        })?;
        Ok::<_, windows::core::Error>(there)
    };
    Ok([paint(0)?, paint(1)?, paint(2)?, paint(3)?])
}
