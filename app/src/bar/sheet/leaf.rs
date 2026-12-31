//! What a page holds, as it shows: a [`Leaf`], made of a [`Plan`]. When the settings are others only what changed is touched.
use super::*;

/// The light under the pointer: it goes from one thing to the next, and gives a little when it is pressed.
pub(super) struct Light {
    pub(super) plate: Plate,
    pub(super) on: Option<(Shape, bool)>,
}

impl Light {
    /// Out, over all that `under` holds.
    pub(super) fn new(painter: &Painter, under: &Surface) -> Result<Light> {
        let plate = Plate::new(painter, Shape::default(), Color { A: 46, ..WHITE })?;
        plate.visual().SetOpacity(0.0)?;
        under.visual().hold(plate.visual())?;
        Ok(Light { plate, on: None })
    }

    /// (`at_once`: with no spring, for the ring around a knob that is under the hand.)
    pub(super) fn go(&mut self, on: Option<(Shape, bool)>, scale: f32, at_once: bool) -> Result<()> {
        if on == self.on {
            return Ok(());
        }
        if let Some((at, pressed)) = on {
            let give = if pressed { (2.0 * scale).round() } else { 0.0 };
            let at = Shape { x: at.x + give, y: at.y + give, w: at.w - 2.0 * give, h: at.h - 2.0 * give, r: at.r };
            // (It was out: it appears there.)
            if self.on.is_some() && !at_once { self.plate.go(at)? } else { self.plate.put(at)? }
        }
        let seen = |on: Option<(Shape, bool)>| on.map_or(0.0, |(_, pressed)| if pressed { 1.0 } else { 0.5 });
        if seen(on) != seen(self.on) {
            self.plate.fade(seen(on))?;
        }
        self.on = on;
        Ok(())
    }
}

/// `Plan::news`, as it shows.
pub(super) struct News {
    pub(super) at: Shape,
    pub(super) fills: Vec<(Shape, Color)>,
    pub(super) words: Vec<(Pen, String, f32, f32, f32)>,
    pub(super) there: Surface,
}

impl News {
    pub(super) fn new(painter: &Painter, (at, plan): (Shape, Box<Plan>), under: &Surface) -> Result<News> {
        let there = Surface::new(painter, at.w as u32, at.h as u32)?;
        there.paint(|dc| plan.paint_fills(dc).and_then(|_| plan.paint_words(dc)))?;
        there.place(at.x, at.y)?;
        // (Under the plates: a switch on it is lit over its groove, as any other.)
        under.visual().Children()?.InsertAtBottom(there.visual())?;
        Ok(News { at, fills: plan.fills, words: plan.words, there })
    }
}

/// What a page holds, as it shows: what is under the words (with the plates of what is chosen, and the
/// light), the words, and over them the knobs.
pub(super) struct Leaf {
    /// Each with how much of it is seen, and whether it is a knob.
    pub(super) plates: Vec<(Plate, f32, bool)>,
    /// (And its colour.)
    pub(super) dots: Vec<(Plate, Tint, f32)>,
    /// (And how much of it is seen.)
    pub(super) numbers: Vec<(Digits, f32)>,
    pub(super) news: Option<News>,
    pub(super) desks: Vec<desks::Desk>,
    pub(super) update: Option<updates::Card>,
    pub(super) usage: Option<Usage>,
    /// Of the Icons page: where its icons go, and their pictures there (`Sheet::dress`).
    pub(super) icons: Option<icons::Places>,
    pub(super) faces: Option<[Surface; 2]>,
    pub(super) cards: Vec<icons::Card>,
    pub(super) boards: Vec<board::Board>,
    /// The Widgets page's cards.
    pub(super) widgets: Vec<widgets::Card>,
    pub(super) light: Light,
    /// The words. What has changed in the page since it was painted is on others beside it and `back`: the boxes, the words.
    pub(super) front: Surface,
    pub(super) changed: [Option<Surface>; 2],
    /// As painted, to know when it has to be again.
    pub(super) fills: Vec<(Shape, Color)>,
    pub(super) words: Vec<(Pen, String, f32, f32, f32)>,
    pub(super) logos: Vec<(Emblem, (f32, f32), f32, f32)>,
    /// What of it is written in dark, and whether the accent asked for that.
    pub(super) inked: Vec<Shape>,
    pub(super) light_accent: bool,
    pub(super) over: Vec<(Shape, Color)>,
    pub(super) flags: Vec<(Shape, &'static str)>,
    pub(super) spots: Vec<(Shape, Act)>,
    pub(super) tips: Vec<(Shape, String)>,
    pub(super) back: Surface,
}

/// A knob on a light accent has a line around it: it is white, and so may be what is under it.
pub(in crate::bar) fn edge_knob(knob: &Plate, scale: f32) -> Result<()> {
    knob.edge(scale.round(), Color { A: if accent::is_light() { 90 } else { 0 }, R: 0, G: 0, B: 0 })
}

/// A line of a page: how, what, where and the room it has.
pub(super) type Word = (Pen, String, f32, f32, f32);

impl Leaf {
    pub(super) fn new(painter: &Painter, mut plan: Plan, w: f32, h: f32) -> Result<Leaf> {
        plan.ink();
        Self::made(painter, plan, w, h)
    }

    pub(super) fn made(painter: &Painter, plan: Plan, w: f32, h: f32) -> Result<Leaf> {
        let (texts, scale) = (plan.texts, plan.scale);
        let (back, front) = (Surface::new(painter, w as u32, h as u32)?, Surface::new(painter, w as u32, h as u32)?);
        back.paint(|dc| plan.paint_fills(dc))?;
        front.paint(|dc| plan.paint_words(dc))?;
        let inside = back.visual().Children()?;
        let light = Light::new(painter, &back)?;
        inside.InsertAtTop(front.visual())?;
        let mut plates = Vec::new();
        for moving in &plan.moving {
            let plate = Plate::new(painter, moving.at, if moving.knob { WHITE.into() } else { accent::LIVE })?;
            if moving.knob {
                edge_knob(&plate, scale)?;
            }
            plate.visual().SetOpacity(moving.opacity)?;
            if moving.knob { inside.InsertAtTop(plate.visual())? } else { inside.InsertAtBottom(plate.visual())? }
            plates.push((plate, moving.opacity, moving.knob));
        }
        let mut dots = Vec::new();
        for dot in &plan.dots {
            let plate = Plate::new(painter, dot.at, dot.tint)?;
            plate.edge(scale.round(), Color { A: 130, ..WHITE })?;
            plate.visual().SetOpacity(dot.opacity)?;
            inside.InsertAtTop(plate.visual())?;
            dots.push((plate, dot.tint, dot.opacity));
        }
        let mut numbers = Vec::new();
        for (x, y, seen, what) in &plan.numbers {
            let number = Digits::new(painter, &plan.texts[Pen::Face as usize], "0123456789 %", 5)?;
            number.place(*x, *y)?;
            number.show(what)?;
            number.visual().SetOpacity(*seen)?;
            inside.InsertAtTop(number.visual())?;
            numbers.push((number, *seen));
        }
        let desks = plan.desks.into_iter().map(|laid| desks::Desk::new(painter, laid, &back)).collect::<Result<_>>()?;
        let news = plan.news.map(|news| News::new(painter, news, &back)).transpose()?;
        let update = plan.update.map(|laid| updates::Card::new(painter, laid, texts, scale, &back)).transpose()?;
        let usage = plan.usage.map(|places| Usage::new(painter, places, texts, scale, &back)).transpose()?;
        let widgets = plan.widgets.into_iter().map(|card| widgets::Card::new(painter, card, &back)).collect::<Result<_>>()?;
        let boards = plan.boards.into_iter().map(|laid| board::Board::new(painter, laid, scale, &back)).collect::<Result<_>>()?;
        let cards = plan.cards.into_iter().map(|card| icons::Card::new(painter, card, &back)).collect::<Result<_>>()?;
        Ok(Leaf { plates, dots, numbers, news, desks, update, usage, icons: plan.icons, faces: None, boards, cards, widgets, light, front, changed: [None, None], over: plan.over, flags: plan.flags, fills: plan.fills, words: plan.words, logos: plan.logos, inked: plan.inked, light_accent: accent::is_light(), spots: plan.spots, tips: plan.tips, back })
    }

    /// It is as `plan` says from now on, `high` px of it: what shows a choice goes to its place (at once under a slider
    /// that is `held`: a spring would lag behind the hand), and if the words are others another comes through it. What
    /// leaves, to be kept until it has gone.
    pub(super) fn tell(&mut self, painter: &Painter, mut plan: Plan, high: f32, held: bool) -> Result<Vec<Box<dyn Any>>> {
        plan.ink();
        let (moving, mut gone) = (std::mem::take(&mut plan.moving), Vec::<Box<dyn Any>>::new());
        for ((number, seen), (_, _, now, what)) in self.numbers.iter_mut().zip(&plan.numbers) {
            number.show(what)?;
            if std::mem::replace(seen, *now) != *now {
                number.fade(*now)?;
            }
        }
        // (With anything in another place it is another page.)
        let rest = plan.logos == self.logos && plan.flags == self.flags && plan.desks.len() == self.desks.len() && self.desks.iter().zip(&plan.desks).all(|(desk, laid)| desk.is(laid));
        let same = plan.fills == self.fills && plan.words == self.words && plan.inked == self.inked;
        let laid = plan.fills.iter().map(|f| f.0).eq(self.fills.iter().map(|f| f.0)) && moving.len() == self.plates.len() && plan.dots.len() == self.dots.len() && plan.numbers.len() == self.numbers.len();
        if rest && (same || laid) {
            if !same {
                self.rewrite(painter, &mut plan, high, &mut gone)?;
            }
            (self.spots, self.tips, self.icons) = (plan.spots, plan.tips, plan.icons);
            if std::mem::replace(&mut self.light_accent, accent::is_light()) != accent::is_light() {
                self.plates.iter().filter(|plate| plate.2).try_for_each(|plate| edge_knob(&plate.0, plan.scale))?;
            }
            self.tune(&moving, held)?;
            for ((plate, tint, seen), dot) in self.dots.iter_mut().zip(&plan.dots) {
                // (One of the accent follows it by itself.)
                if let (true, Tint::Is(colour)) = (std::mem::replace(tint, dot.tint) != dot.tint, dot.tint) {
                    plate.tint(colour)?;
                }
                if std::mem::replace(seen, dot.opacity) != dot.opacity {
                    plate.fade(dot.opacity)?;
                }
            }
            // Only this row says something else: it comes through itself, and the rest is not touched.
            if let (Some(new), Some(old)) = (plan.news, self.news.take()) {
                if new.0 == old.at && new.1.fills == old.fills && new.1.words == old.words {
                    self.news = Some(old);
                } else {
                    let new = News::new(painter, new, &self.back)?;
                    new.there.cross(&old.there, 220)?;
                    self.news = Some(new);
                    gone.push(Box::new(old));
                }
            }
            for (desk, laid) in self.desks.iter_mut().zip(plan.desks) {
                gone.extend(desk.tell(painter, laid)?.map(|was| Box::new(was) as Box<dyn Any>));
            }
            if let (Some(card), Some(laid)) = (&mut self.update, plan.update) {
                gone.extend(card.tell(painter, laid, plan.texts)?);
            }
            let hand = plan.doing.and_then(|doing| doing.board.held.as_ref());
            for (n, (board, laid)) in self.boards.iter_mut().zip(plan.boards).enumerate() {
                gone.extend(board.tell(painter, laid, hand.filter(|hand| hand.0 == n).map(|hand| &hand.1[..]))?);
            }
            for (card, laid) in self.widgets.iter_mut().zip(plan.widgets) {
                gone.extend(card.tell(painter, laid)?);
            }
            // (One that comes or goes, with the first app or the last, has the page's own parts be others too.)
            for (card, laid) in self.cards.iter_mut().zip(plan.cards) {
                gone.extend(card.tell(painter, laid, held)?);
            }
        } else {
            // The new plates start where the old ones are, and go from there. (Those of a row that wasn't there come in
            // their place.)
            let old = self.plates.iter().map(Some).chain(std::iter::repeat(None));
            plan.moving = moving.iter().zip(old).map(|(m, old)| old.map_or(Moving { opacity: 0.0, ..*m }, |(plate, seen, _)| Moving { at: plate.to(), opacity: *seen, ..*m })).collect();
            let mut new = Leaf::made(painter, plan, self.back.size().0 as f32, high)?;
            let (there, here) = (new.back.visual(), self.back.visual());
            there.SetOffset(here.Offset()?)?;
            here.Parent()?.hold(there)?;
            new.back.cross(&self.back, 220)?;
            // (Both together, or for a moment there would be two knobs.)
            new.tune(&moving, false)?;
            self.tune(&moving, false)?;
            gone.push(Box::new(std::mem::replace(self, new)));
        }
        Ok(gone)
    }

    /// Nothing is in another place, and some of it says something else, or in another colour: only that comes through what was
    /// there. The rest is painted as it was, and isn't seen to be.
    // (One page through the other, whole, is seen as a blink of all of it: two half clear greys make a lighter one.)
    pub(super) fn rewrite(&mut self, painter: &Painter, plan: &mut Plan, high: f32, gone: &mut Vec<Box<dyn Any>>) -> Result<()> {
        let dark = |inked: &[Shape], x: f32, y: f32| inked.iter().any(|at| at.has(x, y));
        let words = |all: &[Word], inked: &[Shape]| all.iter().map(|word| (word.clone(), dark(inked, word.2, word.3))).collect::<Vec<_>>();
        let (old, new) = (words(&self.words, &self.inked), words(&plan.words, &plan.inked));
        let part = |all: &[(Word, bool)], of: &[(Word, bool)], in_both: bool| all.iter().filter(|word| of.contains(word) == in_both).map(|word| word.0.clone()).collect::<Vec<_>>();
        let boxes = |all: &[(Shape, Color)], of: &[(Shape, Color)], in_both: bool| all.iter().filter(|one| of.contains(one) == in_both).copied().collect::<Vec<_>>();
        let (wide, all) = (self.back.size().0, std::mem::take(&mut plan.words));
        let over = std::mem::take(&mut plan.over);
        // A piece of the page with those boxes and words, as deep as they are.
        let piece = |fills: Vec<(Shape, Color)>, words: Vec<Word>, inked: &[Shape]| -> Result<Option<Surface>> {
            let mut tall = fills.iter().map(|(at, _)| (at.y, at.y + at.h)).collect::<Vec<_>>();
            for (pen, what, _, y, _) in &words {
                tall.push((*y, y + plan.texts[*pen as usize].measure(what)?.1));
            }
            let (top, end) = tall.iter().fold((f32::MAX, 0.0f32), |(top, end), (a, b)| (top.min(a.floor()), end.max(b.ceil())));
            if top >= end {
                return Ok(None);
            }
            let up = |at: Shape| Shape { y: at.y - top, ..at };
            let mut some = Plan::new(plan.texts, plan.scale);
            some.over = fills.into_iter().map(|(at, tint)| (up(at), tint)).collect();
            some.words = words.into_iter().map(|(pen, what, x, y, room)| (pen, what, x, y - top, room)).collect();
            some.inked = inked.iter().map(|at| up(*at)).collect();
            let piece = Surface::new(painter, wide, (end - top) as u32)?;
            piece.paint(|dc| some.paint_words(dc))?;
            piece.place(0.0, top)?;
            Ok(Some(piece))
        };
        let boxes_now = [piece(boxes(&self.fills, &plan.fills, false), Vec::new(), &[])?, piece(boxes(&plan.fills, &self.fills, false), Vec::new(), &[])?];
        let words_now = [piece(boxes(&self.over, &over, false), part(&old, &new, false), &self.inked)?, piece(boxes(&over, &self.over, false), part(&new, &old, false), &plan.inked)?];
        // What stays is painted without them.
        for surface in [&self.back, &self.front] {
            if surface.size().1 != high as u32 {
                surface.resize(wide, high as u32)?;
            }
        }
        self.back.paint(|dc| boxes(&plan.fills, &self.fills, true).iter().try_for_each(|(at, tint)| fill(dc, *at, *tint)))?;
        (plan.words, plan.over) = (part(&new, &old, true), boxes(&over, &self.over, true));
        self.front.paint(|dc| plan.paint_words(dc))?;
        let inside = self.back.visual().Children()?;
        self.changed = [None, None];
        for (n, [was, now]) in [boxes_now, words_now].into_iter().enumerate() {
            for piece in was.iter().chain(&now) {
                if n == 0 { inside.InsertAtBottom(piece.visual())? } else { inside.InsertAbove(piece.visual(), self.front.visual())? }
            }
            if let Some(was) = was {
                was.leave()?;
                gone.push(Box::new(was));
            }
            if let Some(now) = &now {
                now.enter(0.0, 0.0)?;
            }
            self.changed[n] = now;
        }
        (self.fills, self.words, self.over, self.inked) = (std::mem::take(&mut plan.fills), all, over, std::mem::take(&mut plan.inked));
        Ok(())
    }

    /// The plates go to where the settings have them now.
    pub(super) fn tune(&mut self, moving: &[Moving], at_once: bool) -> Result<()> {
        for ((plate, seen, _), moving) in self.plates.iter_mut().zip(moving) {
            if plate.to() != moving.at {
                if at_once { plate.put(moving.at)? } else { plate.go(moving.at)? }
            }
            if *seen != moving.opacity {
                *seen = moving.opacity;
                plate.fade(moving.opacity)?;
            }
        }
        Ok(())
    }
}
