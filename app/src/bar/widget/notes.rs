//! The notifications on the bar, wherever `Settings::notifications` has them: a pile of the icons of the last apps that sent one,
//! the newest over the other, with how many there are on its corner. It is in the main pill, after what that says; in a pill of
//! their own, there only while there are any; or by the time. The number is lit while some haven't been seen, and quiet after. The
//! panel of the last two is `Bar::aside`'s (`home.rs`).
//!
//! In the main pill the pile is the pill's and not of a face: what the pill says changes before it and nothing of it is painted.
//! What the pill says, with all that goes with it, leans to the near end to leave it room (`Bar::lean`).
use super::*;
use lumbak_core::settings::News;

const OF: Widget = Widget::Notes;
/// An app's icon, how much is seen of the one under it, and how many there are at most.
pub(in crate::bar) const ICON: f32 = 22.0;
const STEP: f32 = 12.0;
const MOST: usize = 2;
/// The number: how high, how big its figures, and the air at their sides; how far past the newest icon it goes, and over it. In a
/// bar that stands it is at the icon's foot, that far under it.
const BADGE: f32 = 15.0;
const FIGURES: f32 = 10.0;
const AIR: f32 = 4.0;
const OUT: f32 = 6.0;
const UP: f32 = 3.0;
const DOWN: f32 = 5.0;
/// How long one takes to go through the one that was in its place, in ms.
const TURNS: u32 = 220;
/// Its colour once all have been seen.
const QUIET: Color = Color { A: 255, R: 92, G: 98, B: 110 };
/// From the pile to the main pill's end; what there is before it if the face ends in keys, which have no air of their own; and
/// from the time to it, also in a bar that stands.
const END: f32 = 8.0;
const KEYS: f32 = 9.0;
const AFTER: (f32, f32) = (9.0, 5.0);

/// The number of them, never of more than three figures.
fn figures(n: usize) -> String {
    if n > 99 { "99+".into() } else { n.to_string() }
}

/// What a pile is on.
#[derive(Clone, Copy, PartialEq)]
enum On {
    Pill,
    Own,
    Clock,
}

const ALL: [On; 3] = [On::Pill, On::Own, On::Clock];

struct Pile {
    pin: Pin,
    /// The newest first.
    icons: Vec<Shows>,
    badge: Badge,
    many: usize,
    /// How long it is, whole and told the short way: the newest icon alone.
    long: (f32, f32),
}

struct Shows {
    app: String,
    surface: Surface,
    /// It is the app's own, and not a bell while that isn't known.
    known: bool,
    /// Where it is in the pile, and whether it is seen; none before it has been in it.
    at: Option<((f32, f32), bool)>,
}

struct Badge {
    /// What holds the rest, which comes and goes.
    on: Surface,
    _ground: Plate,
    count: Digits,
    is: Is,
    at: Option<(f32, f32)>,
}

/// Its ink, whether some haven't been seen, and how many figures it is made for: with others, another takes its place.
type Is = (Color, bool, usize);

pub struct Notes {
    /// The panel of their own pill.
    pub pieces: home::Pieces,
    /// Each at its place in `On`.
    piles: [Option<Pile>; 3],
    /// How far from the middle of the main pill what it says is.
    pub lean: Pin,
    /// The main pill is something else now, and its pile isn't seen.
    out: bool,
    /// The time, on the clock's pill.
    pub day: Pin,
}

impl Notes {
    /// `across`: how big the bar is across it, as a size there.
    pub fn new(painter: &Painter, scale: f32, across: (f32, f32)) -> Result<Self> {
        Ok(Notes { pieces: home::Pieces::new(painter, scale)?, piles: Default::default(), lean: Pin::new(painter, across)?, out: false, day: Pin::new(painter, across)? })
    }
}

impl Bar {
    /// Where the notifications are. (Windows' own bars have panels of their own for them.)
    pub(in crate::bar) fn news_in(&self) -> News {
        if self.flat() || self.is_dock() { News::Pill } else { self.chosen.notifications }
    }

    /// The panel they are in.
    pub fn news_panel(&self) -> Panel {
        match self.news_in() {
            _ if self.flat() => Panel::Notes,
            News::Pill => Panel::Home,
            News::Own => Panel::Widget(OF),
            News::Clock => Panel::Month,
        }
    }

    /// These apps have sent one, the newest first (an app as many times as it has), and so many haven't been seen.
    pub fn heard(&mut self, painter: &Painter, icons: &mut Icons, from: &[&str], new: usize) -> Result<()> {
        if self.flat() {
            return Ok(());
        }
        for on in ALL {
            let there = match on {
                On::Pill => self.news_in() == News::Pill && self.chosen.pill_notifications,
                On::Own => self.news_in() == News::Own,
                On::Clock => self.news_in() == News::Clock,
            };
            let there = there && self.holds_part(match on {
                On::Pill => Part::Pill,
                On::Own => Part::Notes,
                On::Clock => Part::Clock,
            });
            if there && !from.is_empty() { self.pile(painter, icons, on, from, new > 0)? } else { self.unpile(on)? }
        }
        Ok(())
    }

    // ---- The pile

    fn piled(&self, on: On) -> Option<&Pile> {
        self.news.piles[on as usize].as_ref()
    }

    /// How long it is as it is told now.
    fn pile_long(&self, on: On) -> f32 {
        self.piled(on).map_or(0.0, |pile| if self.fit.narrow[OF as usize] { pile.long.1 } else { pile.long.0 })
    }

    /// What those in the main pill and by the time save told the short way. (Their own pill is a widget as any other.)
    pub(in crate::bar) fn pile_saves(&self) -> f32 {
        [On::Pill, On::Clock].into_iter().filter_map(|on| self.piled(on)).map(|pile| pile.long.0 - pile.long.1).sum()
    }

    fn holds_pile(&self, on: On) -> &Glass {
        match on {
            On::Pill => &self.pill,
            On::Own => &self.widgets[OF as usize].glass,
            On::Clock => &self.clock,
        }
    }

    /// Where it is there is a panel now, or a card.
    fn covers_pile(&self, on: On) -> bool {
        match on {
            On::Pill => self.unfaced(),
            _ if self.apart() => false,
            On::Own => self.grown(OF),
            On::Clock => self.open == Some(Panel::Month) || self.under_panel(),
        }
    }

    /// Where it starts, from the middle of what it is on.
    fn pile_at(&self, on: On) -> f32 {
        match on {
            On::Pill => self.pill_long() / 2.0 - self.px(END) - self.pile_long(on),
            On::Own => -self.widget_wide(OF) / 2.0,
            On::Clock => self.day_long() / 2.0 - self.pile_long(on),
        }
    }

    /// And where it comes from and goes: the end of what is there, with none.
    fn pile_from(&self, on: On) -> f32 {
        match on {
            On::Pill => self.pill_long() / 2.0,
            On::Own => 0.0,
            On::Clock => self.day_long() / 2.0,
        }
    }

    /// The corner of the icon in place `n` of so many, in the pile.
    fn icon_in(&self, n: usize, many: usize, short: bool) -> (f32, f32) {
        let along = if short { 0.0 } else { self.px(STEP) * (many - 1 - n) as f32 };
        self.pair((along, ((self.px(self.high()) - self.px(ICON)) / 2.0).round()))
    }

    /// And of the number, so wide. (A longer one goes as far back over the icon as past it.)
    fn badge_in(&self, wide: f32, many: usize, short: bool) -> (f32, f32) {
        let ((x, y), side, high) = (self.icon_in(0, many, short), self.px(ICON), self.px(BADGE));
        let left = x + side + self.px(OUT) - high - ((wide - high) / 2.0).round();
        if self.stands() { (left.min(self.px(self.high()) - self.px(UP) - wide), y + side + self.px(DOWN) - high) } else { (left, y - self.px(UP)) }
    }

    fn pile(&mut self, painter: &Painter, icons: &mut Icons, on: On, from: &[&str], new: bool) -> Result<()> {
        let (text, accent, side) = (figures(from.len()), self.accent(false), self.px(ICON));
        let (mut apps, mut bell): (Vec<&str>, bool) = (Vec::new(), false);
        for app in from {
            // (Of those with no icon, one: two bells say no more.)
            if apps.len() < MOST && !apps.contains(app) && (icons.get(app, side as u32).is_some() || !std::mem::replace(&mut bell, true)) {
                apps.push(app);
            }
        }
        let is = (if new { accent::ink(accent, accent::SIGNS) } else { WHITE }, new, text.len());
        let (mut pile, first) = match self.news.piles[on as usize].take() {
            Some(pile) => (pile, false),
            None => {
                let pin = Pin::new(painter, self.pair((1.0, self.px(self.high()))))?;
                if self.covers_pile(on) {
                    pin.visual().SetOpacity(0.0)?;
                }
                pin.on(self.holds_pile(on), self.px(self.high()))?;
                pin.put(self.pile_from(on))?;
                (Pile { pin, icons: Vec::new(), badge: self.new_badge(painter, is)?, many: 0, long: (0.0, 0.0) }, true)
            }
        };

        // Only what is another is painted.
        let mut old = std::mem::take(&mut pile.icons);
        let mut others = !old.iter().map(|icon| &icon.app[..]).eq(apps.iter().copied());
        for app in &apps {
            let was = old.iter().position(|icon| icon.app == *app).map(|at| old.remove(at));
            let picture = if was.as_ref().is_some_and(|was| was.known) { None } else { icons.get(app, side as u32) };
            if let (Some(_), None) = (&was, picture) {
                pile.icons.extend(was);
                continue;
            }
            let surface = Surface::new(painter, side as u32, side as u32)?;
            surface.paint(|dc| match picture {
                Some(icon) => home::image(dc, icon, 0.0, 0.0, side),
                None => {
                    let (w, h) = self.glyph.measure("\u{EA8F}")?;
                    self.glyph.draw(dc, "\u{EA8F}", ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX)
                }
            })?;
            others = true;
            let mut new = Shows { app: app.to_string(), surface, known: picture.is_some(), at: None };
            // (The bell it had is seen until it is under it.)
            if let Some((bell, (at, true))) = was.and_then(|bell| bell.at.map(|at| (bell.surface, at))) {
                pile.pin.visual().Children()?.InsertAtTop(new.surface.visual())?;
                new.surface.place(at.0, at.1)?;
                new.surface.cross(&bell, TURNS)?;
                new.at = Some((at, true));
                self.bin(bell);
            }
            pile.icons.push(new);
        }
        let last = if pile.badge.is == is { None } else { Some(std::mem::replace(&mut pile.badge, self.new_badge(painter, is)?)) };
        let badge = &mut pile.badge;
        if let Some((last, at)) = last.as_ref().and_then(|last| Some((last, last.at?))) {
            pile.pin.visual().Children()?.InsertAtTop(badge.on.visual())?;
            badge.on.place(at.0, at.1)?;
            badge.on.cross(&last.on, TURNS)?;
            badge.at = Some(at);
        }
        let (w, h) = (badge.on.size().0 as f32, badge.on.size().1 as f32);
        badge.count.place(((w - badge.count.wide(&text)) / 2.0).round(), ((h - badge.count.high()) / 2.0).round())?;
        badge.count.show(&text)?;
        if std::mem::replace(&mut pile.many, from.len()) < from.len() && last.is_none() && !first {
            badge.on.bounce(0)?;
        }
        if others || last.is_some() || first {
            let all = pile.pin.visual().Children()?;
            for visual in pile.icons.iter().rev().map(|icon| icon.surface.visual()).chain([badge.on.visual()]) {
                if visual.Parent().is_ok() {
                    all.Remove(visual)?;
                }
                all.InsertAtTop(visual)?;
            }
        }

        let long = |short: bool| self.pair(self.badge_in(w, apps.len(), short)).0 + self.pair((w, h)).0;
        let long = (long(false), long(true));
        let turns = std::mem::replace(&mut pile.long, long) != long || first;
        self.news.piles[on as usize] = Some(pile);
        if on == On::Own {
            (self.widgets[OF as usize].own, self.widgets[OF as usize].shows) = (Some(long), true);
        }
        if turns {
            self.lay()?;
        }
        self.seat_pile(on, on != On::Own || !first)?;
        if turns {
            self.lead_pile(on, on == On::Own && first)?;
        }
        old.iter().try_for_each(|icon| icon.surface.shrink())?;
        if !old.is_empty() || last.is_some() {
            self.bin((old, last));
        }
        Ok(())
    }

    /// With none there is no pile. (That of their own pill goes with the pill.)
    fn unpile(&mut self, on: On) -> Result<()> {
        if on == On::Own {
            self.idle(OF)?;
        }
        let Some(pile) = self.news.piles[on as usize].take() else { return Ok(()) };
        if on != On::Own {
            pile.icons.iter().map(|icon| &icon.surface).chain([&pile.badge.on]).try_for_each(Surface::shrink)?;
            self.lay()?;
            self.lead_pile(on, false)?;
            pile.pin.go(self.pile_from(on), self.holds_pile(on).swing())?;
        }
        self.bin(pile);
        Ok(())
    }

    fn new_badge(&self, painter: &Painter, is: Is) -> Result<Badge> {
        let count = Digits::new(painter, &Text::new(painter, FIGURES * self.screen.scale, 700, is.0)?, "0123456789+", 3)?;
        let h = self.px(BADGE);
        let w = (count.wide(["", "0", "00", "00+"][is.2.min(3)]) + 2.0 * self.px(AIR)).ceil().max(h);
        let on = Surface::new(painter, w as u32, h as u32)?;
        let ground = Plate::new(painter, Shape { x: 0.0, y: 0.0, w, h, r: h / 2.0 }, if is.1 { self.lit(false) } else { QUIET.into() })?;
        let inside = on.visual().Children()?;
        inside.InsertAtTop(ground.visual())?;
        inside.InsertAtTop(count.visual())?;
        Ok(Badge { on, _ground: ground, count, is, at: None })
    }

    /// Each thing of it goes to its place in it, and a new one comes there; or, not `seen`, is just there.
    fn seat_pile(&mut self, on: On, seen: bool) -> Result<()> {
        let short = self.fit.narrow[OF as usize];
        let Some(mut pile) = self.news.piles[on as usize].take() else { return Ok(()) };
        let many = pile.icons.len();
        for (n, icon) in pile.icons.iter_mut().enumerate() {
            // (Told the short way, the one under the newest goes behind it.)
            let (at, shows) = (self.icon_in(n, many, short), n == 0 || !short);
            match icon.at.replace((at, shows)) {
                None => {
                    icon.surface.place(at.0, at.1)?;
                    if !shows {
                        icon.surface.visual().SetOpacity(0.0)?;
                    } else if seen {
                        icon.surface.pop()?;
                    }
                }
                Some((was, showed)) => {
                    if was != at {
                        icon.surface.slide(at.0, at.1)?;
                    }
                    if showed != shows {
                        icon.surface.fade(if shows { 1.0 } else { 0.0 })?;
                    }
                }
            }
        }
        let (x, y) = self.badge_in(pile.badge.on.size().0 as f32, many, short);
        let badge = &mut pile.badge;
        match badge.at.replace((x, y)) {
            None => {
                badge.on.place(x, y)?;
                if seen {
                    badge.on.pop()?;
                }
            }
            Some(was) if was != (x, y) => badge.on.slide(x, y)?,
            Some(_) => {}
        }
        self.news.piles[on as usize] = Some(pile);
        Ok(())
    }

    /// It goes to its place on what it is on, which is on its way to another length, and so does what is there with it.
    fn lead_pile(&mut self, on: On, there: bool) -> Result<()> {
        match on {
            On::Pill => self.stage(),
            On::Clock => self.set_day(false),
            On::Own => {
                let Some(pile) = self.piled(on) else { return Ok(()) };
                if there { pile.pin.put(self.pile_at(on)) } else { pile.pin.go(self.pile_at(on), self.holds_pile(on).swing()) }
            }
        }
    }

    /// They are told the short way from now on, or whole again.
    pub(super) fn fold_notes(&mut self) -> Result<()> {
        ALL.into_iter().try_for_each(|on| self.seat_pile(on, true).and_then(|()| self.lead_pile(on, false)))
    }

    // ---- In the main pill

    /// How much longer the pill is for its pile, whole or as it is told now.
    pub(in crate::bar) fn tail_long(&self, whole: bool) -> f32 {
        let Some(pile) = self.piled(On::Pill) else { return 0.0 };
        self.px(END) + if whole { pile.long.0 } else { self.pile_long(On::Pill) } + if self.asks() { self.px(KEYS) } else { 0.0 }
    }

    /// How long the pill is, shut.
    pub(in crate::bar) fn pill_long(&self) -> f32 {
        self.pair(self.faces[0].size()).0 as f32 + self.tail_long(false)
    }

    /// How far from the pill's middle that of what it says is.
    pub(in crate::bar) fn lean(&self) -> f32 {
        self.tail_long(false) / -2.0
    }

    /// The pile stays at the end of the pill as it is told to be now, and comes and goes with what that says.
    pub(in crate::bar) fn stage_pile(&mut self) -> Result<()> {
        let (out, swing) = (self.unfaced(), self.pill.swing());
        let was = std::mem::replace(&mut self.news.out, out);
        self.news.lean.go(self.lean(), swing)?;
        let Some(pile) = self.piled(On::Pill) else { return Ok(()) };
        if was { pile.pin.put(self.pile_at(On::Pill))? } else { pile.pin.go(self.pile_at(On::Pill), swing)? }
        match (was, out) {
            (false, true) => leave(pile.pin.visual()),
            (true, false) => arrive(pile.pin.visual()),
            _ => Ok(()),
        }
    }

    /// Where the icon of that app is, from the pill's middle and its foot, if it is the newest: what shows it bigger may go there.
    pub(in crate::bar) fn newest_at(&self, app: &str) -> Option<(f32, f32)> {
        let newest = self.piled(On::Pill)?.icons.first().filter(|icon| icon.known && icon.app == app)?;
        let ((x, y), _) = newest.at?;
        Some((self.pile_at(On::Pill) + x, self.px(self.high()) - y))
    }

    /// It has gone there: the pile's own, and the number on it, come under it that many ms from now.
    pub(in crate::bar) fn newest_after(&self, wait: u32) -> Result<()> {
        let Some(pile) = self.piled(On::Pill) else { return Ok(()) };
        pile.icons.first().map(|icon| &icon.surface).into_iter().chain([&pile.badge.on]).try_for_each(|what| what.enter_after(wait, 0.0, 0.0))
    }

    // ---- In their own

    /// The pill grows into its panel, or is back.
    pub(super) fn turn_notes(&self, open: bool) -> Result<()> {
        self.piled(On::Own).map_or(Ok(()), |pile| if open { leave(pile.pin.visual()) } else { arrive(pile.pin.visual()) })
    }

    /// What of its panel is at that point of it.
    pub(in crate::bar) fn note_at(&self, x: f32, y: f32) -> Hit {
        home::spot_at(&self.spots, x, y).map_or(Hit::Widget(OF), |(spot, _)| Hit::Home(spot))
    }

    // ---- By the time

    /// How long what the clock's pill says is, with the pile `by` long.
    fn day_with(&self, by: f32) -> f32 {
        let after = self.px(if self.stands() { AFTER.1 } else { AFTER.0 });
        self.pair(self.time.size()).0 as f32 + if by > 0.0 { after + by } else { 0.0 }
    }

    pub(in crate::bar) fn day_long(&self) -> f32 {
        self.day_with(self.pile_long(On::Clock))
    }

    /// And with nothing given up.
    pub(in crate::bar) fn day_whole(&self) -> f32 {
        self.day_with(self.piled(On::Clock).map_or(0.0, |pile| pile.long.0))
    }

    /// That point along the bar is on the pile by the time, or past it: joined, that is a thing of its own to a click.
    pub(in crate::bar) fn on_day_pile(&self, along: f32) -> bool {
        self.joined() && self.piled(On::Clock).is_some() && along >= self.day_pile().0 - self.px(if self.stands() { AFTER.1 } else { AFTER.0 } / 2.0)
    }

    /// Where that pile starts along the bar, and how long it is.
    pub(in crate::bar) fn day_pile(&self) -> (f32, f32) {
        let (from, long) = self.run(self.shapes()[Part::Clock as usize]);
        (from + long / 2.0 + self.pile_at(On::Clock), self.pile_long(On::Clock))
    }

    /// What is on the clock's pill, for when it is a panel instead.
    pub(in crate::bar) fn day_ends(&self) -> Vec<&windows::UI::Composition::SpriteVisual> {
        std::iter::once(&self.news.day).chain(self.piled(On::Clock).map(|pile| &pile.pin)).map(Pin::visual).collect()
    }

    /// The time and the pile after it are in the middle of their pill. `there`: the time at once.
    pub(in crate::bar) fn set_day(&self, there: bool) -> Result<()> {
        if self.flat() {
            return Ok(());
        }
        let (x, swing) = (-self.day_long() / 2.0, self.clock.swing());
        self.piled(On::Clock).map_or(Ok(()), |pile| pile.pin.go(self.pile_at(On::Clock), swing))?;
        if there { self.news.day.put(x) } else { self.news.day.go(x, swing) }
    }
}

#[cfg(test)]
mod tests;
