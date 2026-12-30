//! The clock in the status pill (`Settings::clock_in_status`; ours only): one pill with the tray's icons, the signs, a quiet line
//! and the time, and one click, which has the month under the quick settings. The notifications by the time, if the user has them
//! there, are a click of their own: it has them alone in the clock's panel (`Bar::aside`), which is this pill grown too.
//!
//! The clock's own glass stays, as a box over that end of the pill: it goes there on the pill's swing while what it is made of
//! fades, so the time is never painted again nor given to another. As a part of the row it is not there (`Bar::has`), and what the
//! user chose for it waits: apart again, it goes back to its place.
//!
//! Beside each other, the two pills become one as drops of water do, and part so (`lumbak_core::melt`, `compose::Water`): while they
//! are on their way the water is what both are made of, and what they hold goes along with its two ends.
//!
//! The month is `Bar::month`, in pieces that stand on the quick settings' own stand. Its line, with what folds it, is at the
//! panel's foot where the panel grows upwards, with the days over it; and over the days where it hangs. So it stays under the
//! pointer that folds it.
use crate::bar::main_pill::home::{self, DAYS, Head, Home, Key, MONTH, Told, WEEK};
use crate::bar::*;
use lumbak_compose::{Swing, Water, moves};
use lumbak_core::melt::Rest;
use lumbak_core::month::Date;
use lumbak_core::quick::under;
use std::sync::atomic::AtomicBool;

/// The user folded the month, on whichever bar: `State::calendar_folded`.
pub static FOLDED: AtomicBool = AtomicBool::new(false);

/// From the signs, which have some air of their own, to the clock's box, which has more; and the line in the middle of that air.
pub(in crate::bar) const JOINT: f32 = 0.0;
const LINE_AT: f32 = 5.0;
const LINE: (f32, f32) = (1.0, 16.0);
const QUIET: Color = Color { A: 46, ..WHITE };
/// From the quick settings' foot to the line under it, from that to the month, and from the month to the panel's end. What the panel has
/// under it by itself, and at its sides.
const BEFORE: f32 = 14.0;
const AFTER: f32 = 9.0;
const END: f32 = 10.0;
const EDGE: f32 = 18.0;
/// How long the shadows of the two take to be one, or two; and what the line between them waits for the water, in ms.
const SHADES: u32 = 200;
const PARTED: f32 = 160.0;
/// What the days wait for their room, in ms.
const ROOM: u32 = 170;
/// The lowest a week gets, where the user wants the month in a screen with little room.
const LEAST: f32 = 20.0;
/// Its line, from the panel's side: what folds it, and its name.
const FOLDS: f32 = 10.0;
const NAME: f32 = 46.0;

/// The day and the month that shows, as last told.
struct Day {
    date: String,
    today: Date,
    shown: (i32, u8),
    month: String,
    days: [String; 7],
}

pub struct Joint {
    line: Plate,
    day: Option<Day>,
    parts: Vec<home::Part>,
    folded: bool,
    /// The user has just folded it, or not: how high its weeks are is to be seen again.
    asked: bool,
    week: f32,
    /// What folds it is upside down.
    turned: bool,
    /// How high the quick settings over it are, and all of the panel.
    at: (f32, f32),
    /// Part of a notch of the wheel.
    rolled: f32,
    /// The two pills on their way to be one, or two; and how many times slower than it is that is seen, in a trial.
    water: Option<Water>,
    slow: f32,
    /// The row goes to its places in a cut.
    pub(in crate::bar) cuts: bool,
    /// The clock's own panel has the month too (`Bar::aside`).
    pub(in crate::bar) aside: bool,
}

impl Joint {
    pub(in crate::bar) fn new(painter: &Painter) -> Result<Self> {
        let line = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, QUIET)?.hidden()?;
        Ok(Joint { line, day: None, parts: Vec::new(), folded: false, asked: false, week: 0.0, turned: false, at: (0.0, 0.0), rolled: 0.0, water: None, slow: 1.0, cuts: false, aside: false })
    }

    /// Its line goes with the signs.
    pub(in crate::bar) fn on(&self, tray: &drawer::Tray) -> Result<()> {
        tray.ends()[1].Children()?.InsertAtTop(self.line.visual())
    }

    /// Under quick settings so high at the least and by themselves, and the same without their small tiles, in `room` of which it takes `rest` besides its weeks: as it opens, folded if
    /// the user left it so or it doesn't fit whole; and open, as it is, in as much as there is when the user unfolds it. Whether
    /// that takes the place of those tiles.
    pub(in crate::bar) fn fits(&mut self, [all, short]: [(f32, f32); 2], (rest, room): (f32, f32), shows: bool, px: impl Fn(f32) -> f32) -> bool {
        let fits = |own| under(own, rest, (px(LEAST), px(WEEK)), room);
        let without = all.0 + rest + 6.0 * px(LEAST) > room;
        if !shows {
            self.folded = FOLDED.load(Relaxed) || !fits(all.1).0;
        }
        if !shows || std::mem::take(&mut self.asked) {
            self.week = fits(if without { short.1 } else { all.1 }).1;
        }
        without
    }

    pub(in crate::bar) fn folded(&self) -> bool {
        self.folded
    }

    /// A panel with the month is about to open: as the user left it.
    pub(in crate::bar) fn as_left(&mut self) {
        self.folded = FOLDED.load(Relaxed);
    }
}

/// How far the month comes from (`home::turned`), in a panel where it folds: unfolded it is there at once.
pub(in crate::bar) fn turns(old: &[home::Part], parts: &[home::Part], shown: (i32, u8), by: f32) -> f32 {
    let has = |all: &[home::Part]| all.iter().any(|p| matches!(p.key, Key::Month(..)));
    if has(old) && has(parts) { home::turned(old, shown, by) } else { 0.0 }
}

impl Bar {
    pub fn joined(&self) -> bool {
        self.chosen.clock_in_status && !self.flat()
    }

    /// The quick settings have the month under them: the clock is there, and the month is the clock's.
    fn dated(&self) -> bool {
        self.joined() && self.month_apart()
    }

    /// What a click, the wheel or a menu there is for: joined, the clock is the pill it is in; and the month's own are the same
    /// wherever it is, as is the button of a widget's panel.
    pub fn meant(&self, hit: Hit) -> Hit {
        match hit {
            Hit::Clock if self.joined() => Hit::System,
            Hit::Quick(spot @ (Spot::Earlier | Spot::Later | Spot::Today | Spot::Plan(_) | Spot::Did(_) | Spot::Undo(_)), _) => Hit::Home(spot),
            Hit::Quick(Spot::Head(widget), _) => widget::button_of(widget).0,
            _ => hit,
        }
    }

    /// What opens the clock's panel, and so what a click on nothing in particular of it is on.
    pub(in crate::bar) fn opens_month(&self) -> Hit {
        if self.joined() { Hit::Notes } else { Hit::Clock }
    }

    // ---- The row

    /// How long the clock is along the bar.
    pub(in crate::bar) fn clock_long(&self) -> f32 {
        self.day_long() + 2.0 * self.ends()
    }

    /// And the status pill, shut.
    pub(in crate::bar) fn status_long(&self) -> f32 {
        self.before_tray() + self.signs_width() + if self.joined() { self.px(JOINT) + self.clock_long() } else { self.before_tray() }
    }

    /// The clock's box in that pill, which may be open: as far from its middle as when it is shut. `at`: of a pill of the row.
    pub(in crate::bar) fn clock_in(&self, status: Shape, at: Shape) -> Shape {
        let long = self.clock_long();
        Shape { x: (status.x + (status.w + self.status_long()) / 2.0 - long).round(), w: long, ..at }
    }

    /// The same of a status pill that is anywhere on the screen.
    pub(in crate::bar) fn clock_of(&self, status: Shape) -> Shape {
        let (h, at) = (self.px(self.high()), self.screen.lay(status));
        self.screen.turn(self.clock_in(at, Shape { x: 0.0, y: at.y + at.h - h, w: h, h, r: self.corner(h / 2.0) }))
    }

    /// Where the glass of the part in place `n` goes, and how, if it is not by itself: in another, which may be in the hand, or
    /// an end of the water between two.
    pub(in crate::bar) fn rides(&self, n: usize, place: Shape) -> Option<(Shape, Swing)> {
        let water = self.joint.water.as_ref().map(|water| Swing::like(water.swing(self.joined())));
        if n == Part::Status as usize && self.pressed != Some(n) && self.lifted(n, place).is_none() {
            return water.map(|swing| (place, swing));
        }
        if n != Part::Clock as usize {
            return None;
        }
        if !self.joined() {
            return water.map(|swing| (place, swing));
        }
        let of = Part::Status as usize;
        let status = self.shapes()[of];
        let held = self.lifted(of, status).unwrap_or(status);
        if self.off_row().is_some() {
            return Some((self.clock_of(held), Swing::slow(crate::bar::row::hooked::CATCHES)));
        }
        Some((Shape { x: place.x + held.x - status.x, y: place.y + held.y - status.y, ..place }, water.unwrap_or(self.status.swing())))
    }

    /// What the status pill shows, for when it is a panel instead.
    pub(in crate::bar) fn status_ends(&self) -> Vec<&windows::UI::Composition::SpriteVisual> {
        let day = if self.joined() { self.day_ends() } else { Vec::new() };
        self.tray.ends().into_iter().chain(day).collect()
    }

    /// The panel is where the clock was: the status pill has grown into it.
    pub(in crate::bar) fn under_panel(&self) -> bool {
        self.joined() && matches!(self.open, Some(Panel::Quick | Panel::Month)) && !self.apart()
    }

    /// The clock goes into the status pill, or out of it to its place.
    pub(in crate::bar) fn join(&mut self) -> Result<()> {
        let on = self.joined();
        if self.flat() {
            return Ok(());
        }
        if on {
            self.clock.raise()?; // (one that was dragged since is over it)
        }
        self.clock.shadow(!on, SHADES)?;
        if !self.apart() {
            // (An open panel is where what the other of the two shows is now, or no longer.)
            let other = match self.open {
                Some(Panel::Quick) => self.day_ends(),
                Some(Panel::Month) => self.tray.ends().into(),
                _ => Vec::new(),
            };
            other.into_iter().try_for_each(|end| if on { leave(end) } else { arrive(end) })?;
            self.dates.stand.on(if on { &self.status } else { &self.clock })?;
        }
        if self.joint.water.is_none() {
            let (cuts, runs) = (!moves(), !lumbak_compose::light() && self.said.is_some() && self.near());
            // (A PC that can't show the water has the two change in a cut.)
            let dry = runs && !cuts && self.pour().inspect_err(|e| eprintln!("lumbak: no water between the clock and the tray: {e}")).is_err();
            if !runs || cuts || dry {
                self.clock.shed(on, cuts || dry)?;
                self.clock.look(&self.screen, self.look)?;
            }
            self.joint.cuts = cuts;
        }
        self.joint.line.fade_after(if on && self.joint.water.is_some() { (PARTED * self.joint.slow) as u32 } else { 0 }, if on { 1.0 } else { 0.0 })?;
        let laid = self.ordered();
        self.joint.cuts = false;
        laid
    }

    // ---- The water between the two

    /// The two are pills of their own, shut and beside each other, before they join or once they have parted.
    fn near(&self) -> bool {
        // (The clock's glass and the status pill's are still where they were.)
        let row = self.shapes();
        let [status, clock] = if self.joined() { [self.status.to(), self.clock.to()] } else { [Part::Status, Part::Clock].map(|part| row[part as usize]) };
        let ((a, long), (b, wide)) = (self.run(status), self.run(clock));
        let apart = if a < b { b - a - long } else { a - b - wide };
        !self.apart() && self.pills() && apart > 0.0 && apart < self.gap() + 1.5
    }

    /// Both are in sight, and neither is a panel, nor in the hand or under the button.
    fn pills(&self) -> bool {
        let high = self.px(self.high());
        let shut = |glass: &Glass| self.pair((glass.to().w, glass.to().h)).1 == high;
        !self.out() && self.open.is_none() && shut(&self.status) && shut(&self.clock) && self.held_part().is_none()
    }

    /// How the two are now that they have been told where to go: one, or two.
    fn rest(&self) -> Rest {
        let [status, clock] = [&self.status, &self.clock].map(|glass| self.run(glass.to()));
        let ends = |(from, long): (f32, f32)| (from, from + long);
        // (The clock may be before it in the row.)
        let place = |part: Part| self.order().into_iter().position(|p| p == part);
        let first = place(Part::Clock) < place(Part::Status);
        match (self.joined(), first) {
            (true, false) => Rest::one(ends(status), clock.0 + self.px(LINE_AT), self.px(self.high())),
            (true, true) => Rest::one(ends(status), status.0 + clock.1, self.px(self.high())),
            (false, false) => Rest::two(ends(status), ends(clock)),
            (false, true) => Rest::two(ends(clock), ends(status)),
        }
    }

    /// The water is there in place of what both are made of, as they are until they are told to go.
    fn pour(&mut self) -> Result<()> {
        let on = self.joined();
        if !on {
            self.clock.shed(false, true)?;
            self.clock.look(&self.screen, self.look)?;
        }
        // (The option is another already, and the two are still as it was.)
        self.chosen.clock_in_status = !on;
        let rest = self.rest();
        self.chosen.clock_in_status = on;
        let water = Water::new(&self.screen, [&self.status, &self.clock], rest, TINT, self.look, self.joint.slow)?;
        water.veil(self.veiled)?;
        self.joint.water = Some(water);
        Ok(())
    }

    /// The two have been told where to go, and the water goes there; or it is over, if something else is to be seen of them.
    pub(in crate::bar) fn flow(&mut self) -> Result<()> {
        if self.joint.water.is_none() {
            return Ok(());
        }
        if !self.pills() {
            return self.dry();
        }
        let rest = self.rest();
        if let Some(water) = &mut self.joint.water {
            if water.go(rest).is_err() {
                return self.dry();
            }
            tidy_soon();
        }
        Ok(())
    }

    /// The water that is still is gone, or is asked for again.
    pub(in crate::bar) fn still(&mut self) {
        match &self.joint.water {
            Some(water) if water.over() => _ = self.dry(),
            Some(_) => tidy_soon(),
            None => {}
        }
    }

    /// The two pills, or the one, are what is seen again.
    fn dry(&mut self) -> Result<()> {
        let Some(water) = self.joint.water.take() else { return Ok(()) };
        water.ends([&self.status, &self.clock])?;
        if self.joined() { self.clock.shed(true, true) } else { Ok(()) }
    }

    /// For a trial: it is seen so many times slower.
    pub fn slower(&mut self, times: f32) {
        self.joint.slow = times.clamp(1.0, 20.0);
    }

    /// The line before the time is after the signs, however many they are.
    pub(in crate::bar) fn part_line(&self) -> Result<()> {
        if !self.joined() {
            return Ok(());
        }
        let ((x, y), (w, h)) = (self.pair((self.system_width() + self.px(LINE_AT), ((self.px(self.high()) - self.px(LINE.1)) / 2.0).round())), self.pair((self.px(LINE.0).max(1.0), self.px(LINE.1))));
        let at = Shape { x, y, w, h, r: 0.0 };
        if self.joint.line.to() == at { Ok(()) } else { self.joint.line.put(at) }
    }

    // ---- The month under the quick settings

    /// The day, or the month that shows, is this now. (Told before the panel opens, and while it is open.)
    pub fn days(&mut self, home: &Home) -> Result<()> {
        self.joint.day = Some(Day { date: home.date.into(), today: home.today, shown: home.shown, month: home.month.into(), days: home.days.map(Into::into) });
        if self.open != Some(Panel::Quick) || self.joint.parts.is_empty() {
            return Ok(());
        }
        let (own, high) = self.joint.at;
        if self.lay_month(own, high, Some(Swing::alone()))? {
            self.quick.light_over()?;
        }
        self.quick.relight()
    }

    /// It folds if it was unfolded, and the other way round, the next time the panel is told how things are. Whether it is folded now.
    pub fn fold_month(&mut self) -> bool {
        self.days.open = None;
        (self.joint.folded, self.joint.asked) = (!self.joint.folded, true);
        self.joint.folded
    }

    /// Under quick settings so high (`Joint::fits`): what it takes besides its weeks.
    pub(in crate::bar) fn month_rest(&self) -> f32 {
        self.px(BEFORE) - self.px(EDGE) + self.px(AFTER) + self.px(MONTH + DAYS) + self.px(END)
    }

    /// How much higher the panel is with it, and what the quick settings leave it.
    pub(in crate::bar) fn month_under(&self) -> (f32, f32) {
        if !self.dated() || self.joint.day.is_none() {
            return (0.0, 0.0);
        }
        let days = self.px(DAYS) + self.joint.week * 6.0;
        let line = self.month_rest() - self.px(DAYS);
        let high = if self.joint.folded { line } else { line + days };
        // (Where the panel grows down, room for the days folded too: quick settings that gave way as it unfolds would take what was
        // clicked from under the pointer.)
        (high, if self.screen.hangs() { line + days } else { high })
    }

    /// Beside a bar at a side a panel has its middle at its pill's, and would grow both ways: with the month folded its top is where it is
    /// unfolded, and so many px are missing at its foot.
    pub(in crate::bar) fn month_spare(&self, panel: Panel) -> f32 {
        let under = panel == Panel::Quick && self.dated() && !self.viewing() && self.joint.day.is_some();
        match panel {
            _ if !self.stands() || !self.joint.folded => 0.0,
            Panel::Month if self.joint.aside => self.px(DAYS) + self.px(WEEK) * 6.0,
            _ if under => self.px(DAYS) + self.joint.week * 6.0,
            _ => 0.0,
        }
    }

    /// The month from `y` down in a panel, with weeks so high, or its line alone, which says `word`: the line has what folds it, and is
    /// under the days in a panel that grows upwards.
    pub(in crate::bar) fn folding_month(&self, home: &Home, (edge, y, inner): (f32, f32, f32), week: f32, word: &str, told: &mut Told) -> Result<()> {
        let (scale, over) = (self.screen.scale, !self.screen.hangs());
        let px = |v: f32| (v * scale).round();
        let head = if over && !self.joint.folded { y + px(DAYS) + week * 6.0 } else { y };
        told.show(Key::Fold, (px(FOLDS), head - px(2.0)), (px(34.0), px(32.0)), String::new(), &mut |dc, spots| {
            spots.push((home::sign(dc, &self.glyph, scale, 0.0, 0.0, "\u{E70D}")?, Spot::Fold));
            Ok(())
        })?;
        if !self.joint.folded {
            return self.month(home, (edge, y, inner), week, Some(Head { name: px(NAME), under: over }), told);
        }
        let room = edge + inner - px(NAME);
        told.show(Key::Day, (px(NAME), head), (room, px(MONTH)), word.into(), &mut |dc, _| self.face.draw(dc, word, 0.0, px(6.0), room))
    }

    /// Those have just been told to come: the days of a month that unfolds wait until what was in their place has left it (it was
    /// seen one over the other), and what folds it says which way it goes: up where it opens over its line.
    pub(in crate::bar) fn unfolds(&mut self, parts: &[home::Part], old: &[home::Part], opening: bool) -> Result<()> {
        if !opening && old.iter().any(|p| p.key == Key::Day) {
            parts.iter().filter(|p| p.new && matches!(p.key, Key::Month(..))).try_for_each(|p| p.piece.surface.enter_after(ROOM, 0.0, 0.0))?;
        }
        if let Some(fold) = parts.iter().find(|p| p.key == Key::Fold) {
            let was = self.joint.turned && !fold.new;
            self.joint.turned = self.joint.folded != self.screen.hangs();
            if was != self.joint.turned {
                fold.piece.surface.turn(if self.joint.turned { 180.0 } else { 0.0 })?;
            }
        }
        Ok(())
    }

    /// It goes under quick settings `own` px high, in a panel `high` px high: at once, or with it open as `swing` says. Whether
    /// there is something new of it.
    pub(in crate::bar) fn lay_month(&mut self, own: f32, high: f32, swing: Option<Swing>) -> Result<bool> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (edge, wide) = (px(EDGE), self.quick_size().0);
        let inner = wide - 2.0 * edge;
        let mut told = Told { stand: &self.quick.stand, old: std::mem::take(&mut self.joint.parts), parts: Vec::new() };
        let mut shown = (0, 0);
        if let Some(day) = self.joint.day.as_ref().filter(|_| self.dated() && !self.viewing()) {
            let home = Home { among: None, greeting: "", date: &day.date, time: "", today: day.today, shown: day.shown, month: &day.month, days: std::array::from_fn(|n| &day.days[n][..]), track: None, cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None };
            shown = day.shown;
            let line = own - edge + px(BEFORE);
            told.show(Key::Line, (edge, line), (inner, 1.0), String::new(), &mut |dc, _| fill(dc, Shape { x: 0.0, y: 0.0, w: inner, h: 1.0, r: 0.0 }, Color { A: 24, ..WHITE }))?;
            self.folding_month(&home, (edge, line + px(AFTER), inner), self.joint.week, &day.date, &mut told)?;
        }
        let Told { old, parts, .. } = told;
        let way = turns(&old, &parts, shown, px(40.0));
        match swing {
            Some(swing) => home::comes(&parts, &old, high, (swing, 0.0, way), px)?,
            None => parts.iter().try_for_each(|p| p.piece.put(p.x, high - p.y))?,
        }
        self.unfolds(&parts, &old, swing.is_none())?;
        let spots = home::spots_of(&parts);
        // (With another month its days are others.)
        let viewing = self.viewing();
        self.quick.spots.retain(|(_, spot)| (viewing || !matches!(spot, Spot::Plan(_))) && !spots.iter().any(|(_, own)| own == spot));
        self.quick.spots.extend(spots);
        let anew = parts.iter().any(|p| p.new);
        (self.joint.parts, self.joint.at) = (parts, (own, high));
        for p in old.into_iter().filter(|_| swing.is_some()) {
            home::goes(&p, false, false, way, px)?;
            self.bin(p);
        }
        Ok(anew)
    }

    /// The wheel turned over the month, which has it: what a click would do to go to the one before or the one after, one for each notch.
    pub fn month_rolls(&mut self, (x, y): (f32, f32), notches: f32) -> Option<Option<Spot>> {
        if self.open != Some(Panel::Quick) || !self.dated() || self.joint.folded || !matches!(self.hit(x, y), Some(Hit::System | Hit::Quick(Spot::Earlier | Spot::Later | Spot::Today | Spot::Plan(_), _))) || y - self.panel_at(Panel::Quick).y < self.joint.at.0 {
            return None;
        }
        self.joint.rolled += notches;
        if self.joint.rolled.abs() < 1.0 {
            return Some(None);
        }
        Some(Some(if std::mem::take(&mut self.joint.rolled) < 0.0 { Spot::Later } else { Spot::Earlier }))
    }
}

#[cfg(test)]
pub(in crate::bar) mod tests {
    use crate::bar::seen::{SIZE, Seen, looked_at};
    use super::*;
    use lumbak_core::quick::State;
    use lumbak_core::settings::{Look, News, Settings};

    const OURS: [Look; 2] = [Look::Islands, Look::Base];

    /// Its pill has said something: the bar has come up.
    fn seen(chosen: Settings, scale: f32) -> Result<Seen> {
        let mut t = Seen::with(chosen, scale)?;
        t.bar.say(&Face::Idle(pill::Greeting::Morning), &mut t.icons, None)?;
        Ok(t)
    }

    fn joined(look: Look, position: Edge) -> Settings {
        Settings { look, position, clock_in_status: true, calendar_on_clock: true, ..Settings::default() }
    }

    pub fn day(month: u8) -> Home<'static> {
        let month_of = ["September 2026", "October 2026", "November 2026", "December 2026"][month as usize - 9];
        Home { among: None, greeting: "Hello", date: "Sunday, December 27", time: "12:34", today: Date { year: 2026, month: 12, day: 27 }, shown: (2026, month), month: month_of, days: ["M", "T", "W", "T", "F", "S", "S"], track: None, cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None }
    }

    pub fn tell(t: &mut Seen) -> Result<()> {
        let network = status::Network { kind: status::NetworkKind::Wifi { bars: 4 }, internet: true, name: "Home".into() };
        let state = State { wifi: Some(true), quiet: Some(false), dark: Some(true), bluetooth: Some(true), sound: true, ..Default::default() };
        t.bar.quick(&t.painter, &Quick { sound: Some(('\u{E767}', 30)), outputs: &[("a", "Speakers", true)], apps: None, screens: &[], state, network: &network, devices: &[], battery: None, known: true, leaving: false })
    }

    /// With the clock in the pill and the panel open, the month as the user left it.
    fn open(look: Look, position: Edge, folded: bool, scale: f32) -> Result<Seen> {
        let mut t = seen(joined(look, position), scale)?;
        t.bar.days(&day(12))?;
        tell(&mut t)?;
        if folded != t.bar.joint.folded {
            (t.bar.joint.folded, t.bar.joint.asked) = (folded, true);
        }
        t.bar.open(Some(Panel::Quick))?;
        tell(&mut t)?;
        Ok(t)
    }

    /// Where that is on the screen.
    fn spot(t: &Seen, of: Spot) -> Option<Shape> {
        let panel = t.bar.panel_at(Panel::Quick);
        t.bar.quick.spots.iter().find(|(_, spot)| *spot == of).map(|(at, _)| Shape { x: at.x + panel.x, y: at.y + panel.y, ..*at })
    }

    fn middle(at: Shape) -> (f32, f32) {
        (at.x + at.w / 2.0, at.y + at.h / 2.0)
    }

    fn whole(at: Shape) -> bool {
        at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= SIZE.0 as f32 && at.y + at.h <= SIZE.1 as f32
    }

    /// The time is at the end of the status pill, which is as much longer; the row has a part less, and each has its place again
    /// when they are taken apart.
    #[test]
    fn the_clock_is_at_the_end_of_the_status_pill() -> Result<()> {
        for (look, position) in OURS.into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
            let mut t = seen(Settings { clock_in_status: false, ..joined(look, position) }, 1.0)?;
            let (apart, order) = (t.bar.shapes(), t.bar.order());
            t.bar.set(&joined(look, position))?;
            let row = t.bar.shapes();
            let [status, clock] = [Part::Status, Part::Clock].map(|part| t.bar.run(row[part as usize]));
            assert_eq!((status.0 + status.1, clock.1), (clock.0 + clock.1, t.bar.run(apart[Part::Clock as usize]).1), "{look:?} {position:?}");
            assert!(t.bar.clock.to() == row[Part::Clock as usize] && !t.bar.has(Part::Clock));
            // The signs end before the line, and that is where the clock's box starts.
            let signs = status.0 + t.bar.before_tray() + t.bar.signs_width();
            assert_eq!(clock.0 - signs, JOINT);
            looked_at(&t, &format!("joined-{look:?}-{position:?}"))?;
            t.bar.set(&Settings { clock_in_status: false, ..joined(look, position) })?;
            assert!(t.bar.shapes() == apart && t.bar.order() == order, "{look:?} {position:?}");
        }
        Ok(())
    }

    /// Anywhere on it that isn't an icon of the tray is one thing to a click, while each says its own name.
    #[test]
    fn all_of_it_but_the_tray_is_one_click() -> Result<()> {
        for (look, position) in OURS.into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
            let mut t = Seen::with(joined(look, position), 1.0)?;
            let on = |t: &Seen, hit| t.bar.point_of(hit).and_then(|(x, y)| t.bar.hit(x, y));
            for hit in [Hit::Tray(0), Hit::Arrow, Hit::System, Hit::Clock] {
                assert!(on(&t, hit) == Some(hit) && t.bar.tells(hit), "{look:?} {position:?}");
            }
            assert!(t.bar.meant(Hit::Clock) == Hit::System && t.bar.flyout_of(Hit::Clock).is_none());
            // One light under both, and one part to be taken elsewhere.
            t.bar.point(t.bar.point_of(Hit::Clock))?;
            assert!(t.bar.base.as_ref().is_none_or(|b| b.lit.get() == Some((Part::Status, false))));
            let (x, y) = t.bar.point_of(Hit::Clock).unwrap();
            t.bar.grasp(x, y);
            let from = t.bar.along_at(x, y);
            t.bar.haul(&t.painter, from - 60.0)?;
            assert!(t.bar.held_part() == Some(Part::Status));
            t.bar.haul(&t.painter, from - 90.0)?;
            let [status, clock] = [&t.bar.status, &t.bar.clock].map(|glass| t.bar.run(glass.to()));
            assert_eq!(status.0 + status.1, clock.0 + clock.1, "{look:?} {position:?}");
            assert_eq!(t.bar.screen.lay(t.bar.status.to()).y, t.bar.screen.lay(t.bar.clock.to()).y);
        }
        Ok(())
    }

    /// The month is under the quick settings, in a panel whole on the screen, folded or not; what folds it stays under the pointer, and the
    /// rest of the panel at its side of it.
    #[test]
    fn what_folds_the_month_stays_under_the_pointer() -> Result<()> {
        // (On a low screen, and on one with room for all of it.)
        for (look, position, scale) in OURS.into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))).flat_map(|(look, edge)| [(look, edge, 1.0), (look, edge, 0.8)]) {
            let mut t = open(look, position, true, scale)?;
            looked_at(&t, &format!("joined-{look:?}-{position:?}-{}-folded", scale * 10.0))?;
            let (fold, folded) = (spot(&t, Spot::Fold).unwrap(), t.bar.quick_size().1);
            assert!(spot(&t, Spot::Earlier).is_none());
            t.bar.fold_month();
            tell(&mut t)?;
            looked_at(&t, &format!("joined-{look:?}-{position:?}-{}-unfolded", scale * 10.0))?;
            assert_eq!(spot(&t, Spot::Fold), Some(fold), "{look:?} {position:?}");
            let (panel, lock) = (t.bar.panel_at(Panel::Quick), spot(&t, Spot::Lock).unwrap());
            assert!(whole(panel) && (scale == 1.0 || panel.h > folded + 150.0) && lock.y < spot(&t, Spot::Earlier).unwrap().y, "{look:?} {position:?} {panel:?}");
            let on = |t: &Seen, of| spot(t, of).map(middle).and_then(|(x, y)| t.bar.hit(x, y)).map(|hit| t.bar.meant(hit));
            assert!(on(&t, Spot::Later) == Some(Hit::Home(Spot::Later)) && matches!(on(&t, Spot::Fold), Some(Hit::Quick(Spot::Fold, _))));
            // Another month moves nothing, and is all that is painted.
            let (later, high) = (spot(&t, Spot::Later), t.bar.quick_size());
            t.bar.days(&day(11))?;
            assert!(spot(&t, Spot::Later) == later && t.bar.quick_size() == high);
            assert_eq!(t.bar.joint.parts.iter().filter(|p| p.new).count(), 1);
            t.bar.fold_month();
            tell(&mut t)?;
            assert_eq!((spot(&t, Spot::Fold), t.bar.quick_size().1), (Some(fold), folded), "{look:?} {position:?}");
        }
        Ok(())
    }

    /// Where it doesn't fit whole it comes folded; and unfolded there, its weeks are lower and the panel is still on the screen.
    #[test]
    fn with_little_room_it_comes_folded() -> Result<()> {
        for position in [Edge::Bottom, Edge::Top] {
            // (The screen of the tests is low: with fewer sections there is room for all of it.)
            let quick_sections = vec![lumbak_core::quick::Section::Wide, lumbak_core::quick::Section::Foot];
            let mut t = Seen::with(Settings { quick_sections, ..joined(Look::Islands, position) }, 1.0)?;
            t.bar.days(&day(12))?;
            tell(&mut t)?;
            let (own, whole) = (t.bar.joint.at.0, t.bar.quick_size().1);
            assert!(!t.bar.joint.folded && t.bar.joint.week == WEEK);
            t.bar.quick_low(Some(whole - 1.0));
            tell(&mut t)?;
            assert!(t.bar.joint.folded && t.bar.quick_size().1 < whole - 200.0);
            t.bar.open(Some(Panel::Quick))?;
            t.bar.quick_low(Some(whole - 60.0));
            t.bar.fold_month();
            tell(&mut t)?;
            assert!(t.bar.joint.at.0 == own && t.bar.quick_size().1 <= whole - 60.0 && t.bar.joint.week < WEEK, "{position:?}");
        }
        Ok(())
    }

    /// The wheel over the days turns them, a month for each notch, and nowhere else.
    #[test]
    fn the_wheel_turns_the_month() -> Result<()> {
        let mut t = open(Look::Base, Edge::Bottom, false, 1.0)?;
        let later = middle(spot(&t, Spot::Later).unwrap());
        let days = (later.0, later.1 - 80.0);
        assert_eq!([(days, -0.5), (days, -0.5), (days, 1.0), (middle(spot(&t, Spot::Lock).unwrap()), 1.0)].map(|(at, by)| t.bar.month_rolls(at, by)), [Some(None), Some(Some(Spot::Later)), Some(Some(Spot::Earlier)), None]);
        Ok(())
    }

    /// Joined, the month is there and in no other panel, unless the user has it in the main pill's; and the notifications the clock had
    /// are still by the time. A flat bar goes on as it was.
    #[test]
    fn the_other_panels_give_it_what_is_its() -> Result<()> {
        for calendar_on_clock in [false, true] {
            let mut t = Seen::with(Settings { calendar_on_clock, notifications: News::Clock, ..joined(Look::Islands, Edge::Bottom) }, 1.0)?;
            assert!(t.bar.month_apart() == calendar_on_clock && t.bar.news_panel() == Panel::Month);
            t.bar.days(&day(12))?;
            assert_eq!(t.bar.month_under().0 > 0.0, calendar_on_clock);
            let (was, pill) = (t.bar.status_long(), t.bar.pill_long());
            t.bar.heard(&t.painter, &mut t.icons, &["a"], 3)?;
            assert!(t.bar.status_long() > was && t.bar.pill_long() == pill && t.bar.clock.to() == t.bar.shapes()[Part::Clock as usize]);
        }
        let t = Seen::with(joined(Look::Windows10, Edge::Bottom), 1.0)?;
        assert!(!t.bar.joined() && t.bar.flyout_of(Hit::Clock) == Some(Panel::Calendar));
        Ok(())
    }

    /// With the seconds, the date and many icons it is one pill all the same, and a row wider than the screen has all of it in reach.
    #[test]
    fn a_long_one_fits() -> Result<()> {
        for overflow in [lumbak_core::settings::Overflow::Compress, lumbak_core::settings::Overflow::Scroll] {
            let mut t = seen(Settings { overflow, ..joined(Look::Islands, Edge::Bottom) }, 1.6)?;
            t.bar.tell("dom, 27 dic   12:34:56")?;
            let row = t.bar.shapes();
            let [status, clock] = [Part::Status, Part::Clock].map(|part| t.bar.run(row[part as usize]));
            assert_eq!(status.0 + status.1, clock.0 + clock.1, "{overflow:?}");
            looked_at(&t, &format!("joined-long-{overflow:?}"))?;
            if t.bar.travel(20.0)? {
                let row = t.bar.shapes();
                assert!(row[Part::Clock as usize].x + row[Part::Clock as usize].w <= SIZE.0 as f32);
            }
        }
        Ok(())
    }

    /// Beside each other they are water until they are one, or two: how often the switch is clicked, and whatever is told meanwhile. Then
    /// nothing of it is left, and each glass is what it was.
    #[test]
    fn two_pills_run_together_and_part() -> Result<()> {
        if !moves() {
            return Ok(());
        }
        let parted = |position| Settings { clock_in_status: false, ..joined(Look::Islands, position) };
        for position in Edge::ALL {
            let mut t = seen(parted(position), 1.0)?;
            let apart = t.bar.shapes();
            for on in [true, false, true, false, false, true] {
                t.bar.set(&Settings { clock_in_status: on, ..parted(position) })?;
                assert!(t.bar.joint.water.is_some(), "{position:?}");
            }
            // (The time gets longer, and the row with it.)
            t.bar.tell("12:34:56")?;
            assert!(t.bar.joint.water.as_ref().is_some_and(|water| !water.over()));
            std::thread::sleep(std::time::Duration::from_millis(900));
            t.bar.tidy();
            assert!(t.bar.joint.water.is_none() && t.bar.joined());
            t.bar.set(&parted(position))?;
            // Something else is to be seen of one of them: it is that at once.
            t.bar.open(Some(Panel::Quick))?;
            assert!(t.bar.joint.water.is_none(), "{position:?}");
            t.bar.open(None)?;
            t.bar.tell("12:34")?;
            assert!(t.bar.shapes() == apart);
        }
        Ok(())
    }

    /// Whatever the bar is like, with Windows' animations or without them: they join and part and join, also halfway, and the
    /// panel opens after it. Nothing fails, and nothing is in the end where it isn't seen.
    #[test]
    fn they_join_on_any_bar() -> Result<()> {
        let sizes = [(800, 600), (1024, 768), (1280, 1024), (1366, 768), (1920, 1080), (3440, 1440)];
        let mut n = 0usize;
        for still in [false, true] {
            lumbak_compose::STILL.set(still);
            for size in sizes {
                for (scale, position) in [1.0, 1.25, 1.75].into_iter().flat_map(|s| Edge::ALL.map(|e| (s, e))) {
                    n += 1;
                    let pick = |of: usize, step: usize| (n / step) % of;
                    let chosen = Settings {
                        look: OURS[pick(2, 1)], position, corners: [20, 0, 8][pick(3, 2)], overflow: [lumbak_core::settings::Overflow::Compress, lumbak_core::settings::Overflow::Scroll][pick(2, 3)],
                        islands_glass: [lumbak_core::settings::Glass::Blur, lumbak_core::settings::Glass::Liquid][pick(2, 5)], notifications: [News::Pill, News::Own, News::Clock][pick(3, 1)], clock_date: pick(2, 7) == 1,
                        widgets: if pick(3, 3) == 0 { vec![lumbak_core::settings::Widget::Load, lumbak_core::settings::Widget::Ai, lumbak_core::settings::Widget::Devices] } else { Vec::new() },
                        ..Settings::default()
                    };
                    let what = format!("{size:?} {scale} still {still} {chosen:?}");
                    macro_rules! ok { ($done:expr) => { match $done { Ok(done) => done, Err(e) => panic!("{e}: {what}") } } }
                    // (Windows may not have let go of the one before yet.)
                    let made = (0..100).find_map(|_| Seen::on(chosen.clone(), scale, size).inspect_err(|_| {
                        use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, MSG, PM_REMOVE, PeekMessageW};
                        let mut m = MSG::default();
                        while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
                            unsafe { DispatchMessageW(&m) };
                        }
                        std::thread::sleep(Duration::from_millis(10));
                    }).ok());
                    let mut t = made.unwrap_or_else(|| panic!("{what}"));
                    // (Some have nothing in the tray, nor any sign: what was taken out of Windows.)
                    if pick(2, 2) == 0 { ok!(t.bar.sign(&t.painter, Default::default(), ["", "\u{E767}"][pick(2, 4)])); }
                    if pick(4, 1) != 0 { ok!(t.bar.say(&Face::Idle(pill::Greeting::Morning), &mut t.icons, None)); }
                    if pick(2, 5) == 1 { ok!(t.bar.look(lumbak_compose::Look::Liquid)); }
                    for on in [true, false, true, true, false, true] {
                        ok!(t.bar.set(&Settings { clock_in_status: on, ..chosen.clone() }));
                        t.bar.tidy();
                    }
                    ok!(t.bar.days(&day(12)));
                    ok!(tell(&mut t));
                    ok!(t.bar.open(Some(Panel::Quick)));
                    ok!(tell(&mut t));
                    t.bar.fold_month();
                    // (And with no sound, no radios and no network: what was taken out of Windows is not there to be told.)
                    let network = status::Network::default();
                    ok!(t.bar.quick(&t.painter, &Quick { sound: None, outputs: &[], apps: None, screens: &[], state: State::default(), network: &network, devices: &[], battery: None, known: true, leaving: false }));
                    ok!(t.bar.set(&chosen));
                    ok!(t.bar.open(None));
                    ok!(t.bar.set(&Settings { clock_in_status: true, ..chosen.clone() }));
                    let at = t.bar.status.to();
                    assert!([at.x, at.y, at.w, at.h].iter().all(|v| v.is_finite()) && at.w > 0.0 && at.h > 0.0, "{at:?}: {what}");
                }
            }
        }
        lumbak_compose::STILL.set(false);
        Ok(())
    }

    /// With another pill between them there is no water, nor on the looks with no pills.
    #[test]
    fn far_from_each_other_they_do_not_run_together() -> Result<()> {
        let mut order = Settings::default().order;
        order[5..9].rotate_left(1); // (the main pill goes between the two)
        for chosen in [Settings { order, ..joined(Look::Islands, Edge::Bottom) }, joined(Look::Base, Edge::Bottom)] {
            let mut t = seen(Settings { clock_in_status: false, ..chosen.clone() }, 1.0)?;
            t.bar.set(&chosen)?;
            assert!(t.bar.joint.water.is_none() && t.bar.clock.to() == t.bar.shapes()[Part::Clock as usize]);
        }
        Ok(())
    }

    /// Together and apart: pictures of its way, one over the other, for somebody to look at.
    #[test]
    fn pictures_of_the_water() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        const SLOW: f32 = 5.0;
        let only = std::env::var("LUMBAK_ONLY").unwrap_or_default();
        for (position, corners, scale) in Edge::ALL.map(|edge| (edge, 20, 1.0)).into_iter().chain([(Edge::Bottom, 0, 1.0), (Edge::Bottom, 8, 1.5), (Edge::Bottom, 20, 2.0)]) {
            let name = format!("water-{position:?}-{corners}-{}", scale * 100.0).to_lowercase();
            if !name.contains(&only) {
                continue;
            }
            let parted = Settings { corners, clock_in_status: false, ..joined(Look::Islands, position) };
            let mut t = Seen::on(parted.clone(), scale, ((SIZE.0 as f32 * scale) as i32, (SIZE.1 as f32 * scale) as i32))?;
            t.bar.say(&Face::Idle(pill::Greeting::Morning), &mut t.icons, None)?;
            t.bar.slower(SLOW);
            let (row, px) = (t.bar.shapes(), |v: f32| t.bar.px(v) as i32);
            let [status, clock] = [Part::Status, Part::Clock].map(|part| row[part as usize]);
            let (x, y, air) = (status.x as i32, status.y as i32, px(14.0));
            let (w, h) = ((clock.x + clock.w) as i32 - x + 2 * air, (clock.y + clock.h) as i32 - y + 2 * air);
            lumbak_compose::shots(&t.painter, &[&t.bar.screen], &[700])?;
            for on in [true, false] {
                t.bar.set(&Settings { clock_in_status: on, ..parted.clone() })?;
                let times = [0.0, 0.03, 0.05, 0.07, 0.1, 0.13, 0.15, 0.17, 0.2, 0.25, 0.32, 0.45, 0.65].map(|s| (s * SLOW * 1000.0) as u64);
                let mut all = lumbak_compose::shots(&t.painter, &[&t.bar.screen], &times)?;
                std::thread::sleep(std::time::Duration::from_millis(200));
                t.bar.tidy();
                assert!(t.bar.joint.water.is_none());
                all.extend(lumbak_compose::shots(&t.painter, &[&t.bar.screen], &[100])?);
                let at = |shot: &lumbak_compose::Shot, a: i32, b: i32| shot.at((x - air + a).clamp(0, shot.w - 1), (y - air + b).clamp(0, shot.h - 1));
                let many = all.len() as i32;
                let strip = if position.stands() {
                    lumbak_compose::Shot { w: w * many, h, px: (0..h).flat_map(|b| all.iter().flat_map(move |shot| (0..w).map(move |a| at(shot, a, b)))).collect() }
                } else {
                    lumbak_compose::Shot { w, h: h * many, px: all.iter().flat_map(|shot| (0..h).flat_map(move |b| (0..w).map(move |a| at(shot, a, b)))).collect() }
                };
                strip.keep(&format!("{name}-{}", if on { "joins" } else { "parts" }))?;
            }
        }
        Ok(())
    }
}
