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
mod tests {
    use super::super::super::row::joined::tests::{day, tell};
    use super::super::super::seen::{SIZE, Seen, looked_at};
    use super::*;
    use lumbak_core::month::Date;
    use lumbak_core::settings::{Look, Settings};
    use lumbak_core::toast::{Button, Extra, Go, Reply, Tone};

    fn extra(n: usize) -> Extra {
        match n {
            0 => Extra { reply: Some(Reply { input: "box".into(), hint: "Type a reply".into(), go: Go::App("answer".into()) }), ..Extra::default() },
            1 => Extra { buttons: vec![Button { label: "Mark as read".into(), go: Go::App("read".into()), tone: Tone::Plain }], ..Extra::default() },
            _ => Extra::default(),
        }
    }

    /// The pile there.
    fn pile(t: &Seen, on: On) -> &Pile {
        t.bar.piled(on).unwrap()
    }

    /// So many made-up notifications, each app's in turn, are what there is: on the pills, and in that panel.
    fn hold(t: &mut Seen, many: usize, new: usize, panel: Option<Panel>) -> Result<()> {
        let apps: Vec<String> = (0..many).map(|n| Seen::app(n % 5)).collect();
        let extras: Vec<Extra> = (0..many).map(extra).collect();
        let notes: Vec<_> = (0..many).map(|n| (n as u32 + 1, &apps[n][..], "Somebody", "This is a made-up message, long enough to be cut before its end by the cross of its card", &extras[n], &apps[n][..], std::time::SystemTime::now())).collect();
        let from: Vec<&str> = apps.iter().map(|app| &app[..]).collect();
        t.bar.heard(&t.painter, &mut t.icons, &from, new)?;
        let home = Home { among: None, greeting: "Hello", date: "Today", time: "12:34", today: Date { year: 2026, month: 12, day: 26 }, shown: (2026, 12), month: "December 2026", days: ["M", "T", "W", "T", "F", "S", "S"], track: None, cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &notes, quiet: None, off: None, volume: None };
        match panel {
            Some(Panel::Home) => t.bar.head(&t.painter, &home, &mut t.icons),
            Some(panel) => t.bar.aside(&t.painter, panel, &home, &mut t.icons),
            None => Ok(()),
        }
    }

    fn trial(look: Look, position: Edge, notifications: News, calendar_on_clock: bool) -> Result<Seen> {
        scaled(Settings { look, position, notifications, calendar_on_clock, ..Settings::default() }, 1.0)
    }

    fn scaled(chosen: Settings, scale: f32) -> Result<Seen> {
        let mut t = Seen::on(chosen, scale, ((SIZE.0 as f32 * scale) as i32, (SIZE.1 as f32 * scale) as i32))?;
        t.bar.say(&Face::Idle(lumbak_core::pill::Greeting::Morning), &mut t.icons, None)?;
        t.painter.recolour(accent::follow(lumbak_core::accent::Accent::Own, true))?;
        Ok(t)
    }

    fn all() -> impl Iterator<Item = (Look, Edge)> {
        [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge)))
    }

    fn has(t: &Seen, is: impl Fn(Spot) -> bool) -> usize {
        t.bar.spots.iter().filter(|(_, spot)| is(*spot)).count()
    }

    fn whole(at: Shape) -> bool {
        at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= SIZE.0 as f32 && at.y + at.h <= SIZE.1 as f32
    }

    /// Each option has them in one place, and no other shows them or says how many there are; also with the clock in the status pill.
    #[test]
    fn they_are_in_one_place() -> Result<()> {
        for (news, place) in [(News::Pill, Panel::Home), (News::Own, Panel::Widget(OF)), (News::Clock, Panel::Month)] {
            let mut t = trial(Look::Islands, Edge::Bottom, news, true)?;
            assert!(t.bar.news_panel() == place);
            for panel in [Panel::Home, Panel::Month] {
                hold(&mut t, 2, 2, Some(panel))?;
                assert_eq!(has(&t, |spot| matches!(spot, Spot::Note(_))), if panel == place { 2 } else { 0 }, "{news:?}");
            }
            assert_eq!(ALL.map(|on| t.bar.piled(on).is_some()), [news == News::Pill, news == News::Own, news == News::Clock], "{news:?}");
            assert_eq!(t.bar.has(Part::Notes), news == News::Own);
            // From one place to another.
            let to = if news == News::Pill { News::Clock } else { News::Pill };
            let chosen = Settings { notifications: to, ..t.bar.chosen().clone() };
            t.bar.set(&chosen)?;
            hold(&mut t, 2, 2, None)?;
            assert_eq!(ALL.map(|on| t.bar.piled(on).is_some()), [to == News::Pill, false, to == News::Clock], "{news:?}");
        }
        // (One engine to a thread.)
        let mut t = scaled(Settings { notifications: News::Clock, clock_in_status: true, ..Settings::default() }, 1.0)?;
        hold(&mut t, 2, 2, None)?;
        assert_eq!(ALL.map(|on| t.bar.piled(on).is_some()), [false, false, true]);
        // Turned off in the pill, they aren't there.
        let chosen = Settings { pill_notifications: false, notifications: News::Pill, ..t.bar.chosen().clone() };
        t.bar.set(&chosen)?;
        hold(&mut t, 2, 2, None)?;
        assert!(t.bar.piled(On::Pill).is_none() && t.bar.tail_long(true) == 0.0);
        drop(t);
        // Windows' own bars have panels of theirs, whatever is chosen.
        let mut t = trial(Look::Windows10, Edge::Bottom, News::Own, true)?;
        hold(&mut t, 2, 2, None)?;
        assert!(t.bar.news_panel() == Panel::Notes && !t.bar.has(Part::Notes) && ALL.iter().all(|on| t.bar.piled(*on).is_none()));
        Ok(())
    }

    /// Their own pill is there only with them, beside the status one, and nothing else moves for good; its panel comes out of
    /// it whole on the screen, with all its cards do; and with the last of them both go.
    #[test]
    fn their_own_pill_comes_opens_and_goes() -> Result<()> {
        for (look, edge) in all() {
            let mut t = trial(look, edge, News::Own, false)?;
            hold(&mut t, 0, 0, None)?;
            let none = t.bar.shapes();
            assert!(!t.bar.has(Part::Notes));
            hold(&mut t, 7, 7, None)?;
            let row = t.bar.shapes();
            let (at, status) = (t.bar.run(row[Part::Notes as usize]), t.bar.run(row[Part::Status as usize]));
            assert!(whole(row[Part::Notes as usize]) && at.0 + at.1 <= status.0, "{look:?} {edge:?} {at:?}");
            assert_eq!((pile(&t, On::Own).icons.len(), at.1), (MOST, pile(&t, On::Own).long.0 + 2.0 * t.bar.ends()));
            assert!(t.bar.flyout_of(Hit::Widget(OF)) == Some(Panel::Widget(OF)));
            let middle = |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0);
            let on = middle(row[Part::Notes as usize]);
            assert!(t.bar.beneath(on.0, on.1) == Some(Hit::Widget(OF)));
            looked_at(&t, &format!("notes-pill-{look:?}-{edge:?}"))?;

            hold(&mut t, 7, 7, Some(Panel::Widget(OF)))?;
            t.bar.open(Some(Panel::Widget(OF)))?;
            assert_eq!(has(&t, |spot| matches!(spot, Spot::Group(1) | Spot::Answer(_) | Spot::Act(..))), 1, "{look:?} {edge:?}");
            t.bar.unfold_app(1);
            hold(&mut t, 7, 0, Some(Panel::Widget(OF)))?;
            hold(&mut t, 7, 0, Some(Panel::Widget(OF)))?;
            assert!(t.bar.news.pieces.parts.iter().all(|part| !part.new), "{look:?} {edge:?}: nothing is painted for what is there");
            let panel = t.bar.panel_at(Panel::Widget(OF));
            assert!(whole(panel) && t.bar.glass_of(Panel::Widget(OF)).to() == panel, "{look:?} {edge:?} {panel:?}");
            assert!(has(&t, |spot| matches!(spot, Spot::Note(_))) >= 5 && has(&t, |spot| matches!(spot, Spot::Clear | Spot::Answer(1) | Spot::Send(1))) == 3);
            // (The first and the sixth are of one app: a stack, unfolded.)
            for wanted in [Spot::Clear, Spot::Dismiss(1), Spot::Dismiss(3), Spot::Answer(1)] {
                let (x, y) = t.bar.spots.iter().find(|s| s.1 == wanted).map(|s| middle(s.0)).unwrap();
                assert!(t.bar.beneath(panel.x + x, panel.y + y) == Some(Hit::Home(wanted)), "{look:?} {edge:?} {wanted:?}");
            }
            t.bar.answer(&t.painter, 1)?;
            t.bar.answer_typed(&t.painter, "Hi".encode_utf16())?;
            assert!(t.bar.answer_sent(&t.painter, 1)?.as_deref() == Some("Hi"));
            looked_at(&t, &format!("notes-panel-{look:?}-{edge:?}"))?;
            // One goes: the panel is lower, and the rest are the same cards.
            hold(&mut t, 2, 0, Some(Panel::Widget(OF)))?;
            assert!(t.bar.panel_at(Panel::Widget(OF)).h < panel.h, "{look:?} {edge:?} {} {}", t.bar.panel_at(Panel::Widget(OF)).h, panel.h);
            assert!(t.bar.news.pieces.parts.iter().all(|part| !part.new || matches!(part.key, super::super::super::main_pill::home::Key::Many(_) | super::super::super::main_pill::home::Key::Whole(..))), "{look:?} {edge:?}");
            hold(&mut t, 0, 0, None)?;
            assert!(t.bar.opened().is_none() && !t.bar.has(Part::Notes) && t.bar.shapes() == none, "{look:?} {edge:?}");
        }
        Ok(())
    }

    /// The clock takes the pile in, and is as it was without it; its panel has them over the month if that is there too, and fits;
    /// once seen they are still there, and quiet; with none it says so.
    #[test]
    fn the_clock_has_them_by_the_time() -> Result<()> {
        for (look, edge) in all() {
            let mut t = trial(look, edge, News::Clock, true)?;
            let clock = |t: &Seen| t.bar.run(t.bar.shapes()[Part::Clock as usize]).1;
            let alone = clock(&t);
            hold(&mut t, 2, 2, None)?;
            let two = clock(&t);
            assert!(two > alone, "{look:?} {edge:?}");
            looked_at(&t, &format!("notes-mark-{look:?}-{edge:?}"))?;
            hold(&mut t, 12, 12, None)?;
            assert!(clock(&t) >= two && pile(&t, On::Clock).badge.is.2 == 2);
            t.bar.tell("26 Dec   12:35")?;
            assert!(whole(t.bar.shapes()[Part::Clock as usize]));
            t.bar.tell("12:34")?;
            hold(&mut t, 2, 2, Some(Panel::Month))?;
            t.bar.open(Some(Panel::Month))?;
            hold(&mut t, 2, 0, Some(Panel::Month))?;
            let panel = t.bar.panel_at(Panel::Month);
            assert!(!pile(&t, On::Clock).badge.is.1 && whole(panel), "{look:?} {edge:?} {panel:?}");
            let top = |is: Spot| t.bar.spots.iter().find(|s| s.1 == is).map(|s| s.0.y);
            assert!(top(Spot::Note(2)) < top(Spot::Earlier) || top(Spot::Earlier).is_none(), "{look:?} {edge:?}");
            looked_at(&t, &format!("notes-clock-{look:?}-{edge:?}"))?;
            t.bar.open(None)?;
            assert_eq!(clock(&t), two, "{look:?} {edge:?}");
            hold(&mut t, 0, 0, None)?;
            assert_eq!(clock(&t), alone, "{look:?} {edge:?}");
        }
        let mut t = trial(Look::Islands, Edge::Bottom, News::Clock, false)?;
        assert!(t.bar.flyout_of(Hit::Clock) == Some(Panel::Month));
        hold(&mut t, 0, 0, Some(Panel::Month))?;
        assert!(t.bar.spots.is_empty() && t.bar.dates.parts.len() == 1);
        Ok(())
    }

    fn spots(t: &Seen, is: Spot) -> Option<Shape> {
        t.bar.spots.iter().find(|s| s.1 == is).map(|s| s.0)
    }

    /// With the clock in the status pill they are by the time all the same, and a click of their own: it opens them alone, out of that
    /// pill, and shuts them from the same place. The rest of the pill has the month under the quick settings, as ever.
    #[test]
    fn joined_the_clock_has_them_too() -> Result<()> {
        for ((look, edge), scale) in all().flat_map(|of| [1.0, 1.25, 1.5].map(|scale| (of, scale))) {
            let of = format!("{look:?} {edge:?} {scale}");
            let mut t = scaled(Settings { look, position: edge, notifications: News::Clock, clock_in_status: true, calendar_on_clock: true, ..Settings::default() }, scale)?;
            let screen = (SIZE.0 as f32 * scale, SIZE.1 as f32 * scale);
            let on = |t: &Seen, hit| t.bar.point_of(hit).and_then(|(x, y)| t.bar.hit(x, y));
            let run = |t: &Seen, part: Part| t.bar.run(t.bar.shapes()[part as usize]);
            let none = [Part::Status, Part::Pill].map(|part| run(&t, part).1);
            assert!(on(&t, Hit::Clock) == Some(Hit::Clock), "{of}");
            hold(&mut t, 7, 7, None)?;
            assert!(run(&t, Part::Status).1 > none[0] && run(&t, Part::Pill).1 == none[1], "{of}");
            // It ends in the pill, after the time.
            let (pile, status) = (t.bar.day_pile(), run(&t, Part::Status));
            assert!(pile.0 + pile.1 <= status.0 + status.1 && pile.0 > run(&t, Part::Clock).0, "{of}");
            let (x, y) = t.bar.point_of(Hit::Notes).unwrap();
            assert!(on(&t, Hit::Notes) == Some(Hit::Notes) && t.bar.meant(Hit::Notes) == Hit::Notes && t.bar.flyout_of(Hit::Notes) == Some(Panel::Month), "{of}");
            let time = t.bar.pair((pile.0 - 20.0 * scale, t.bar.pair((x, y)).1));
            assert!(t.bar.hit(time.0, time.1).map(|hit| t.bar.meant(hit)) == Some(Hit::System) && on(&t, Hit::Tray(0)) == Some(Hit::Tray(0)), "{of}");
            looked_at(&t, &format!("joined-notes-{look:?}-{edge:?}-{}-shut", scale * 100.0))?;

            let shut = t.bar.shapes();
            hold(&mut t, 7, 7, Some(Panel::Month))?;
            t.bar.open(Some(Panel::Month))?;
            hold(&mut t, 7, 0, Some(Panel::Month))?;
            looked_at(&t, &format!("joined-notes-{look:?}-{edge:?}-{}-open", scale * 100.0))?;
            let panel = t.bar.panel_at(Panel::Month);
            assert!(panel.x >= 0.0 && panel.y >= 0.0 && panel.x + panel.w <= screen.0 && panel.y + panel.h <= screen.1, "{of} {panel:?}");
            assert!(t.bar.glass_of(Panel::Month).to() == panel && (look == Look::Base || t.bar.status.to() == panel), "{of}");
            assert!(has(&t, |spot| matches!(spot, Spot::Note(_))) > 1 && spots(&t, Spot::Earlier).is_none(), "{of}");
            let card = spots(&t, Spot::Dismiss(3)).unwrap();
            assert!(t.bar.hit(panel.x + card.x + card.w / 2.0, panel.y + card.y + card.h / 2.0) == Some(Hit::Home(Spot::Dismiss(3))), "{of}");
            assert!(t.bar.hit(panel.x + 3.0, panel.y + panel.h / 2.0) == Some(Hit::Notes), "{of}");
            if look == Look::Base {
                assert!(t.bar.shapes() == shut && on(&t, Hit::Notes) == Some(Hit::Notes), "{of}");
            }
            t.bar.open(None)?;
            assert!(t.bar.shapes() == shut, "{of}");
            // With none it is as it was, and the panel says so.
            hold(&mut t, 0, 0, None)?;
            assert!(run(&t, Part::Status).1 == none[0] && on(&t, Hit::Clock) == Some(Hit::Clock), "{of}");
            hold(&mut t, 0, 0, Some(Panel::Month))?;
            assert!(t.bar.spots.is_empty() && t.bar.dates.parts.len() == 1, "{of}");
        }
        Ok(())
    }

    /// How many px of the two aren't the same, but for what a soft edge or the blur may differ.
    fn apart(a: &lumbak_compose::Shot, b: &lumbak_compose::Shot) -> usize {
        a.px.iter().zip(&b.px).filter(|(a, b)| a.iter().zip(b.iter()).any(|(a, b)| a.abs_diff(*b) > 24)).count()
    }

    /// It ends as in `want`. (On a PC with few hands a picture may be of its way there: then it is looked at again.)
    fn ends_as(t: &Seen, name: &str, want: &lumbak_compose::Shot) -> Result<()> {
        let mut off = 0;
        for _ in 0..4 {
            off = apart(&t.seen(name)?, want);
            if off < 60 {
                return Ok(());
            }
        }
        panic!("{name}: {off} px aren't as they were")
    }

    /// From one panel of the joined pill to the other, and with either option switched while one is open, what is seen in the end is what
    /// would be there without that: nothing stays over it, nor out of sight. With Windows' animations, and without them.
    #[test]
    fn whatever_was_open_the_joined_pill_ends_the_same() -> Result<()> {
        for still in [false, true] {
            lumbak_compose::STILL.set(still);
            the_joined_pill_ends_the_same()?;
        }
        lumbak_compose::STILL.set(false);
        Ok(())
    }

    fn the_joined_pill_ends_the_same() -> Result<()> {
        let joined = Settings { notifications: News::Clock, clock_in_status: true, ..Settings::default() };
        let mut t = scaled(joined.clone(), 1.0)?;
        t.bar.days(&day(12))?;
        tell(&mut t)?;
        hold(&mut t, 2, 0, Some(Panel::Month))?;
        let shut = t.seen("joined-ends-shut")?;
        t.bar.open(Some(Panel::Month))?;
        let notes = t.seen("joined-ends-notes")?;
        t.bar.open(Some(Panel::Quick))?;
        let quick = t.seen("joined-ends-quick")?;
        assert!(apart(&notes, &quick) > 10_000 && apart(&shut, &notes) > 10_000);
        t.bar.open(Some(Panel::Month))?;
        ends_as(&t, "joined-ends-notes-again", &notes)?;
        t.bar.open(None)?;
        ends_as(&t, "joined-ends-shut-again", &shut)?;
        // Taken apart with each open, and joined with them open.
        for panel in [Panel::Month, Panel::Quick] {
            t.bar.open(Some(panel))?;
            t.bar.set(&Settings { clock_in_status: false, ..joined.clone() })?;
            assert!(t.bar.opened() == Some(panel) && t.bar.glass_of(panel).to() == t.bar.panel_at(panel));
            t.bar.open(None)?;
            t.seen(&format!("joined-ends-apart-{}", panel == Panel::Quick))?;
            t.bar.open(Some(panel))?;
            t.bar.set(&joined)?;
            assert!(t.bar.glass_of(panel).to() == t.bar.panel_at(panel));
            t.bar.open(None)?;
            ends_as(&t, &format!("joined-ends-back-{}", panel == Panel::Quick), &shut)?;
        }
        // Elsewhere from now on, their panel here has nothing more to show.
        t.bar.open(Some(Panel::Month))?;
        t.bar.set(&Settings { notifications: News::Pill, ..joined })?;
        assert!(t.bar.opened().is_none());
        Ok(())
    }

    /// How the joined pill goes from one of its panels to the other, and parts and joins with a pile: pictures for somebody to look at.
    #[test]
    fn pictures_of_the_joined_ones_way() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        for (look, edge) in [(Look::Islands, Edge::Bottom), (Look::Islands, Edge::Left), (Look::Base, Edge::Bottom)] {
            let joined = Settings { look, position: edge, notifications: News::Clock, clock_in_status: true, ..Settings::default() };
            let mut t = scaled(joined.clone(), 1.0)?;
            t.bar.days(&day(12))?;
            tell(&mut t)?;
            hold(&mut t, 2, 1, Some(Panel::Month))?;
            t.seen("joined-way-before")?;
            let way = |t: &Seen, name: &str| -> Result<()> {
                for (at, shot) in lumbak_compose::shots(&t.painter, &[&t.bar.screen], &[15, 60, 110, 180, 280, 600])?.iter().enumerate() {
                    shot.keep(&format!("joined-way-{look:?}-{edge:?}-{name}-{at}"))?;
                }
                Ok(())
            };
            for (name, to) in [("a-notes", Some(Panel::Month)), ("b-quick", Some(Panel::Quick)), ("c-notes", Some(Panel::Month)), ("d-shut", None)] {
                t.bar.open(to)?;
                way(&t, name)?;
            }
            for (name, on) in [("e-parts", false), ("f-joins", true)] {
                t.bar.set(&Settings { clock_in_status: on, ..joined.clone() })?;
                way(&t, name)?;
            }
        }
        Ok(())
    }

    /// At twice the size it is as long as twice; and with no room for all, only the newest is there, with the number.
    #[test]
    fn they_are_told_the_short_way_and_at_any_scale() -> Result<()> {
        let long = |scale: f32, pins: usize| -> Result<(f32, f32, bool)> {
            let mut t = Seen::on(Settings { notifications: News::Own, ..Settings::default() }, scale, (1000, 640))?;
            let apps: Vec<_> = (0..pins).map(|n| lumbak_platform::wins::Button { app: Seen::app(n % 5) + &n.to_string(), windows: Vec::new(), recent: 0 }).collect();
            t.bar.show(&t.painter, &mut t.icons, &apps, 0)?;
            hold(&mut t, 12, 0, None)?;
            looked_at(&t, &format!("notes-scale-{scale}-{pins}"))?;
            Ok((t.bar.widget_wide(OF), pile(&t, On::Own).long.1, t.bar.fit.narrow[OF as usize]))
        };
        let ((one, slim, narrow), (two, twice, _)) = (long(1.0, 3)?, long(2.0, 1)?);
        assert!(!narrow && one == slim + STEP && (twice - 2.0 * slim).abs() <= 2.0 && two >= twice);
        let (wide, slim, narrow) = long(1.0, 20)?;
        assert!(narrow && wide == slim, "{wide} {slim}");
        Ok(())
    }

    fn song(playing: bool) -> Face {
        Face::Media(lumbak_core::pill::Track { title: "A made-up song".into(), artist: "Nobody at all".into(), app: Seen::app(1), playing })
    }

    fn timer() -> Face {
        Face::Timer { kind: lumbak_core::timer::Kind::Focus, left: std::time::Duration::from_secs(1499), fraction: 0.5, paused: false }
    }

    /// The main pill is as much longer as its pile, whatever it says; what it says changes and nothing of the pile is painted or
    /// takes another's place; all of it is within the pill and after the words; and with the last of them the pill is as it was.
    #[test]
    fn the_main_pill_has_them_at_its_end() -> Result<()> {
        for ((look, edge), scale) in all().zip([1.0, 1.25, 1.5, 1.0].into_iter().cycle()) {
            let mut t = scaled(Settings { look, position: edge, ..Settings::default() }, scale)?;
            let pill = |t: &Seen| t.bar.run(t.bar.shapes()[Part::Pill as usize]).1;
            let none = pill(&t);
            hold(&mut t, 1, 1, None)?;
            let one = pill(&t);
            hold(&mut t, 7, 7, None)?;
            assert!(none < one && one < pill(&t), "{look:?} {edge:?}");
            let parts: Vec<_> = pile(&t, On::Pill).icons.iter().map(|icon| icon.surface.visual().clone()).collect();
            let volume = lumbak_core::pill::Volume { level: 40, muted: false };
            for face in [song(true), timer(), Face::Volume(volume), song(false)] {
                t.bar.say(&face, &mut t.icons, None)?;
                let (long, said) = (pill(&t), t.bar.pair(t.bar.faces[0].size()).0 as f32);
                assert_eq!(long, said + t.bar.tail_long(false), "{look:?} {edge:?}");
                // (From the pill's middle: what is said ends before it, and it ends in the pill.)
                let (from, badge) = (t.bar.pile_at(On::Pill), pile(&t, On::Pill).badge.on.size());
                assert_eq!(t.bar.lean() + said / 2.0, from, "{look:?} {edge:?}");
                assert_eq!(from + t.bar.pile_long(On::Pill) + t.bar.px(END), long / 2.0);
                let (x, y) = t.bar.badge_in(badge.0 as f32, 2, false);
                let across = t.bar.pair((x + badge.0 as f32, y + badge.1 as f32)).1;
                assert!(t.bar.pair((x, y)).1 >= 1.0 && across < t.bar.px(t.bar.high()), "{look:?} {edge:?}");
            }
            assert!(parts.iter().eq(pile(&t, On::Pill).icons.iter().map(|icon| icon.surface.visual())));
            // A click on it is one on the pill.
            let at = t.bar.shapes()[Part::Pill as usize];
            let end = t.bar.pair((t.bar.run(at).0 + pill(&t) - 12.0, t.bar.pair((at.x, at.y)).1 + 20.0));
            assert!(t.bar.beneath(end.0, end.1) == Some(Hit::Pill), "{look:?} {edge:?}");
            // As a panel it has none, but where that is another glass.
            hold(&mut t, 7, 7, Some(Panel::Home))?;
            t.bar.open(Some(Panel::Home))?;
            assert_eq!(t.bar.news.out, look == Look::Islands);
            t.bar.open(None)?;
            assert!(!t.bar.news.out);
            hold(&mut t, 0, 0, None)?;
            t.bar.say(&Face::Idle(lumbak_core::pill::Greeting::Morning), &mut t.icons, None)?;
            assert_eq!((pill(&t), t.bar.lean()), (none, 0.0), "{look:?} {edge:?}");
        }
        Ok(())
    }

    /// With too many apps its pile is only the newest icon with the number, and whole again with room.
    #[test]
    fn a_full_row_has_the_newest_alone() -> Result<()> {
        let mut t = trial(Look::Islands, Edge::Bottom, News::Pill, false)?;
        hold(&mut t, 7, 7, None)?;
        let whole = t.bar.pill_long();
        for (pins, short) in [(18, true), (3, false)] {
            let apps: Vec<_> = (0..pins).map(|n| lumbak_platform::wins::Button { app: Seen::app(n % 5) + &n.to_string(), windows: Vec::new(), recent: 0 }).collect();
            t.bar.show(&t.painter, &mut t.icons, &apps, 0)?;
            assert_eq!(t.bar.fit.narrow[OF as usize], short);
            assert_eq!(t.bar.pill_long(), whole - if short { STEP } else { 0.0 });
            assert_eq!(pile(&t, On::Pill).icons.iter().map(|icon| icon.at.unwrap().1).collect::<Vec<_>>(), [true, !short]);
            looked_at(&t, &format!("pile-short-{short}"))?;
        }
        drop(t);
        // The same by the time in the joined pill, where it is still a click of its own.
        let mut t = scaled(Settings { notifications: News::Clock, clock_in_status: true, ..Settings::default() }, 1.0)?;
        hold(&mut t, 7, 7, None)?;
        let whole = t.bar.status_long();
        let apps: Vec<_> = (0..18).map(|n| lumbak_platform::wins::Button { app: Seen::app(n % 5) + &n.to_string(), windows: Vec::new(), recent: 0 }).collect();
        t.bar.show(&t.painter, &mut t.icons, &apps, 0)?;
        assert!(t.bar.fit.narrow[OF as usize] && t.bar.status_long() <= whole - STEP);
        assert!(t.bar.point_of(Hit::Notes).and_then(|(x, y)| t.bar.hit(x, y)) == Some(Hit::Notes));
        looked_at(&t, "pile-short-joined")?;
        Ok(())
    }

    /// The number is lit until all have been seen, and then another takes its place; another more changes only the figures.
    #[test]
    fn the_number_is_quiet_once_seen() -> Result<()> {
        let mut t = trial(Look::Islands, Edge::Bottom, News::Pill, false)?;
        let badge = |t: &Seen| (pile(t, On::Pill).badge.is.1, pile(t, On::Pill).badge.on.visual().clone());
        hold(&mut t, 2, 2, None)?;
        let two = badge(&t);
        hold(&mut t, 3, 1, None)?;
        assert!(two == badge(&t) && two.0);
        hold(&mut t, 3, 0, None)?;
        assert!(!badge(&t).0 && badge(&t).1 != two.1);
        Ok(())
    }

    /// The icon of who sent it goes from the card into the pile; with another there, or none, the card just goes.
    #[test]
    fn a_card_goes_into_the_pile() -> Result<()> {
        let mut t = trial(Look::Islands, Edge::Bottom, News::Pill, false)?;
        t.bar.say(&song(true), &mut t.icons, None)?;
        assert!(t.bar.newest_at(&Seen::app(0)).is_none());
        hold(&mut t, 2, 2, None)?;
        assert!(t.bar.newest_at(&Seen::app(0)).is_some() && t.bar.newest_at(&Seen::app(1)).is_none());
        let note = lumbak_core::pill::Notification { id: 1, title: "Somebody".into(), text: "Something they say".into(), sender: Seen::app(0), call: false, code: None };
        let notice = Notice { note: &note, name: "Made-up mail", extra: None, more: 0, until: None };
        t.bar.notice(&t.painter, Some(&notice), &mut t.icons)?;
        assert!(t.bar.news.out);
        let strips = std::env::var_os("LUMBAK_SHOTS").is_some();
        for name in ["card", "goes"] {
            if strips {
                for (n, shot) in lumbak_compose::shots(&t.painter, &[&t.bar.screen], &[15, 60, 110, 170, 240, 310, 380, 450, 700])?.iter().enumerate() {
                    shot.keep(&format!("pile-{name}-{n}"))?;
                }
            }
            t.bar.notice(&t.painter, None, &mut t.icons)?;
        }
        assert!(!t.bar.news.out && !t.bar.noticed());
        Ok(())
    }

    /// How it comes, takes another in, is seen, stays while the pill says something else, and goes: pictures for somebody to look at.
    #[test]
    fn pictures_of_its_way() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        for (edge, news) in [(Edge::Bottom, News::Pill), (Edge::Left, News::Pill), (Edge::Bottom, News::Clock)] {
            let mut t = trial(Look::Islands, edge, news, false)?;
            t.seen("way-before")?;
            for (n, (many, new, face)) in [(1, 1, None), (2, 2, None), (2, 0, None), (2, 0, Some(song(true))), (2, 0, Some(timer())), (0, 0, None)].into_iter().enumerate() {
                if let Some(face) = face {
                    t.bar.say(&face, &mut t.icons, None)?;
                }
                hold(&mut t, many, new, None)?;
                for (at, shot) in lumbak_compose::shots(&t.painter, &[&t.bar.screen], &[15, 45, 80, 130, 200, 300, 600])?.iter().enumerate() {
                    shot.keep(&format!("way-{edge:?}-{news:?}-{n}-{at}").to_lowercase())?;
                }
            }
        }
        Ok(())
    }

    /// Pictures of it, for somebody to look at: every edge and look, at some scales, with what the pill says and how many there are.
    #[test]
    fn pictures_of_the_pile() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        let only = std::env::var("LUMBAK_ONLY").unwrap_or_default();
        let idle = || Face::Idle(lumbak_core::pill::Greeting::Morning);
        for ((look, edge), scale) in all().flat_map(|of| [1.0, 1.25, 1.5].map(|scale| (of, scale))) {
            for (place, notifications) in [("pill", News::Pill), ("own", News::Own), ("clock", News::Clock)] {
                let name = format!("pile-{place}-{look:?}-{edge:?}-{}", scale * 100.0).to_lowercase();
                if !name.contains(&only) {
                    continue;
                }
                let mut t = scaled(Settings { look, position: edge, notifications, ..Settings::default() }, scale)?;
                for (n, (many, new, face)) in [(1, 1, idle()), (2, 2, song(true)), (5, 0, timer()), (120, 9, song(true))].into_iter().enumerate() {
                    t.bar.say(&face, &mut t.icons, None)?;
                    hold(&mut t, many, new, None)?;
                    t.seen(&format!("{name}-{n}"))?;
                }
            }
        }
        Ok(())
    }

    #[test]
    fn a_number_is_never_of_more_than_three_figures() {
        assert_eq!([1, 9, 10, 99, 100, 12000].map(figures), ["1", "9", "10", "99", "99+", "99+"]);
    }
}
