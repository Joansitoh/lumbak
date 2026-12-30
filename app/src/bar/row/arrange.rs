//! Putting the bar in another order by hand: an app's tile is dragged along its pill, Start's to the other end of it, and a pill along the bar, by whatever on
//! it isn't dragged by itself; unless the bar is locked (`Settings::lock_bar`). One thing at a time is in the hand, from the
//! press that takes it to the button coming up; the loop's side of it is `hand.rs`. With a pill in it the bar is loose: the
//! pills go a little apart, each with a mark on it, until it is let go.
//!
//! What is dragged follows the pointer at once (a spring would lag behind it), and what makes room for
//! it goes on springs. Nothing is painted. The apps change places as they are passed, on every bar;
//! the pills do only here until the button comes up, so that Esc leaves them as they were.
use crate::bar::row::hooked::Free;
use crate::bar::*;
use lumbak_compose::Pin;
use lumbak_core::folders::{self, HOLD, Over};
use lumbak_core::hook::Hook;
use lumbak_core::order::{self, Cuts, TRAVEL};
use lumbak_core::settings::Order;
use std::time::Instant;

/// Between the pills while they are loose.
pub(in crate::bar) const LOOSE: f32 = 18.0;
/// The mark on a loose pill that says it can be taken, and from the pill's top to it.
const GRIP: (f32, f32) = (18.0, 3.0);
const UNDER: f32 = 3.0;
/// How far over the others a pill in the hand is.
const LIFTED: f32 = 6.0;

enum Held {
    /// An app, by its name: the apps may be others before the button comes up.
    App(String),
    /// Start's tile, and the end of the apps it would be let go at.
    Start(StartSide),
    Part {
        part: Part,
        /// What the bar's order is with it where it is now, and how many of it are at each end.
        order: Order,
        cuts: Cuts,
    },
    /// What was held has been put back: the button that has still to come up does nothing.
    Nothing,
}

pub(in crate::bar) struct Hand {
    held: Held,
    /// Where the pointer went down, and how far that is from the thing's left.
    from: f32,
    off: f32,
    /// It has gone far enough: this is a drag, not a click.
    moves: bool,
    /// The thing's left now, in px of the screen's window (an app's, of its pill or its bar).
    x: f32,
    /// The app that the one in the hand is held over, and since when.
    onto: Option<(String, Instant)>,
    /// What has Esc heard, while a pill is in it.
    esc: Option<crate::acts::pull::Esc>,
    /// Where on the screen the pointer went down.
    press: (f32, f32),
    /// The pill is off its row (`hooked.rs`).
    free: Option<Free>,
    /// How far from its row the pointer has it, still in it.
    up: f32,
}

impl Hand {
    /// That pill, by `off` along it, already on its way; and the order of the bar with it.
    pub fn of(part: Part, (order, cuts): (Order, Cuts), off: f32, along: f32) -> Hand {
        Hand { held: Held::Part { part, order, cuts }, from: along, off, moves: true, x: along - off, onto: None, esc: None, press: (0.0, 0.0), free: None, up: 0.0 }
    }
}

/// What the button let go of when it came up.
pub enum Dropped {
    App,
    /// That app, held long enough over another or over a folder: it goes in with it.
    Into(String, String),
    /// Start's tile, at that end of the apps.
    Start(StartSide),
    /// A pill, and the bar's order now, with how many are at each end.
    Part(Order, Cuts),
    /// A pill, hooked there, before that one of the same section or after all.
    Hook(Hook, Option<Part>),
    Nothing,
}

/// The mark on a loose pill, in the middle of it whatever its width.
pub(in crate::bar) struct Grip {
    mark: Plate,
    _pin: Pin,
}

/// Whether two are the same one on the bar: an app, or on one with titles a window of it.
pub(in crate::bar) fn same(a: &(String, Marks), b: &(String, Marks)) -> bool {
    a.0 == b.0 && a.1.window == b.1.window
}

impl Bar {
    /// Each pill gets its mark: one of them has just been taken.
    pub(in crate::bar) fn loosen(&mut self, painter: &Painter) -> Result<()> {
        let (long, thick, up) = (self.px(GRIP.0), self.px(GRIP.1), self.px(self.high()) - self.px(UNDER));
        let (w, h) = self.pair((long, thick));
        let grip = |glass: &Glass| -> Result<Grip> {
            let pin = Pin::new(painter, (w, h))?;
            pin.on(glass, up)?;
            pin.put(-long / 2.0)?;
            // It opens out of its middle.
            let whole = Shape { x: 0.0, y: 0.0, w, h, r: thick / 2.0 };
            let mark = Plate::new(painter, self.shut(whole), WHITE)?;
            mark.visual().SetOpacity(0.0)?;
            pin.visual().Children()?.InsertAtTop(mark.visual())?;
            mark.go(whole)?;
            mark.fade(0.75)?;
            Ok(Grip { mark, _pin: pin })
        };
        let joined = self.joined();
        self.grips = self.glasses().into_iter().enumerate().filter(|(n, _)| !joined || *n != Part::Clock as usize).map(|(_, glass)| grip(glass)).collect::<Result<_>>()?;
        Ok(())
    }

    /// None of them is in the hand any more: the marks go.
    fn fasten(&mut self) -> Result<()> {
        self.hint_ends()?;
        self.zones_away()?;
        if self.grips.is_empty() {
            return Ok(());
        }
        let grips = std::mem::take(&mut self.grips);
        for Grip { mark, .. } in &grips {
            mark.go(self.shut(mark.to()))?;
            mark.fade(0.0)?;
        }
        self.bin(grips);
        Ok(())
    }

    /// What is in the hand would go back to where it was: a pill, or Start's tile. (An app has changed places on every bar.)
    pub fn returns(&self) -> bool {
        self.held_part().is_some() || self.start_carried()
    }

    /// And it does.
    pub fn hand_back(&mut self) -> Result<()> {
        if !self.returns() {
            return Ok(());
        }
        let (had, start, part) = (self.first(), self.start_carried(), self.held_part());
        if let Some(hand) = &mut self.hand {
            (hand.held, hand.esc) = (Held::Nothing, None);
        }
        self.fasten()?;
        if start { self.reseat_start(had)? } else { self.lay()? }
        part.map_or(Ok(()), |part| self.unfree(part))
    }

    /// The end of the apps that Start's tile, pressed, would be at.
    pub(in crate::bar) fn start_held(&self) -> Option<StartSide> {
        match &self.hand {
            Some(Hand { held: Held::Start(side), .. }) => Some(*side),
            _ => None,
        }
    }

    /// Start's tile is being dragged.
    pub(in crate::bar) fn start_carried(&self) -> bool {
        self.carrying() && self.start_held().is_some()
    }

    /// Start's tile is no longer in the hand: from where that had it, it goes to its end of the apps, the first of which was at `had`.
    fn reseat_start(&mut self, had: f32) -> Result<()> {
        self.seat = f32::NAN; // (wherever that is, it isn't there)
        self.apps_shift(had)
    }

    /// Esc is heard for as long as that is in the hand.
    pub fn hears_esc(&mut self, esc: Option<crate::acts::pull::Esc>) {
        if let Some(hand) = &mut self.hand {
            hand.esc = esc;
        }
    }

    /// The pills can be taken elsewhere now. (Not with something out of the bar: a panel, the card of a notification or a menu is of
    /// one of them, and would go along or be left behind. The parts of Windows' looks have one order.)
    pub fn movable(&self) -> bool {
        !self.chosen.lock_bar && !self.flat() && self.open.is_none() && self.menu.is_none() && !self.noticed()
    }

    /// That part can be taken: anywhere on the bar, or only off it if that is as Windows has it.
    pub(in crate::bar) fn can_take(&self, part: Part) -> bool {
        self.movable() || self.flat() && self.can_leave(part) && !self.chosen.lock_bar && self.open.is_none() && self.menu.is_none() && !self.noticed()
    }

    /// The pills, in the order of [`Part`].
    pub(in crate::bar) fn glasses(&self) -> [&Glass; Part::ALL.len()] {
        let [load, ai, devices, talk, notes, lumbi] = &self.widgets;
        [&load.glass, &self.pill, &self.apps, &self.status, &self.clock, &ai.glass, &devices.glass, &talk.glass, &notes.glass, &lumbi.glass]
    }

    /// The parts from the left: as chosen, or as they would be with the one in the hand let go now.
    pub(in crate::bar) fn order(&self) -> Order {
        match &self.hand {
            Some(Hand { held: Held::Part { order, .. }, .. }) => *order,
            _ => self.chosen.order,
        }
    }

    /// How many of them are at each end of the bar: the same.
    pub(in crate::bar) fn cuts(&self) -> Cuts {
        match &self.hand {
            Some(Hand { held: Held::Part { cuts, .. }, .. }) => *cuts,
            _ => self.chosen.cuts(),
        }
    }

    /// The parts have been given another order. A bar that has said nothing yet is still under the edge
    /// of the screen: its pills are born in their places and don't cross each other on their way up.
    pub(in crate::bar) fn ordered(&mut self) -> Result<()> {
        if self.said.is_some() {
            return self.lay();
        }
        self.go_along()?;
        self.glasses().into_iter().zip(self.shapes()).try_for_each(|(glass, place)| {
            let there = glass.to();
            glass.put(self.with_run(there, (self.run(place).0, self.run(there).1)))
        })
    }

    /// The pill in the hand: while there is one, the bar is loose.
    pub fn held_part(&self) -> Option<Part> {
        match &self.hand {
            Some(Hand { held: Held::Part { part, .. }, moves: true, .. }) => Some(*part),
            _ => None,
        }
    }

    /// It is off the row, and where.
    pub(in crate::bar) fn off_row(&self) -> Option<&Free> {
        self.hand.as_ref()?.free.as_ref()
    }

    pub(in crate::bar) fn set_free(&mut self, free: Option<Free>) {
        if let Some(hand) = &mut self.hand {
            hand.free = free;
        }
    }

    pub(in crate::bar) fn set_up(&mut self, up: f32) {
        if let Some(hand) = &mut self.hand {
            hand.up = up;
        }
    }

    /// The button is down on a pill that can leave the bar, or on one that did: the pointer is ours all over the screen, for off the pills
    /// Windows gives it to whoever is under it.
    pub(in crate::bar) fn gripped(&self) -> bool {
        self.hand.as_ref().is_some_and(|hand| matches!(hand.held, Held::Part { part, .. } if self.can_leave(part)))
    }

    /// Where on the screen the button went down on a pill that isn't dragged yet.
    pub(in crate::bar) fn pressed_at(&self) -> Option<(f32, f32)> {
        self.hand.as_ref().filter(|hand| !hand.moves && matches!(hand.held, Held::Part { .. })).map(|hand| hand.press)
    }

    /// And which.
    pub(in crate::bar) fn pressed_part(&self) -> Option<Part> {
        match self.hand.as_ref()?.held {
            Held::Part { part, .. } => Some(part),
            _ => None,
        }
    }

    /// Something is being dragged.
    pub fn carrying(&self) -> bool {
        self.hand.as_ref().is_some_and(|h| h.moves && !matches!(h.held, Held::Nothing))
    }

    /// The place of the app being dragged.
    pub(in crate::bar) fn carried(&self) -> Option<usize> {
        match &self.hand {
            Some(Hand { held: Held::App(app), moves: true, .. }) => self.shown.iter().position(|s| s.0 == *app),
            _ => None,
        }
    }

    /// Where that pill is while it is in the hand: with the pointer, a little out of the row, away from the edge. (On one bar,
    /// not out of it.)
    pub(in crate::bar) fn lifted(&self, part: usize, place: Shape) -> Option<Shape> {
        match &self.hand {
            Some(Hand { held: Held::Part { part: held, .. }, moves: true, free: Some(free), .. }) if *held as usize == part => Some(free.at),
            Some(Hand { held: Held::Part { part: held, .. }, moves: true, x, up, .. }) if *held as usize == part => {
                let up = (if self.base.is_some() { 0.0 } else { self.px(LIFTED) }).max(*up);
                let ((dx, dy), at) = (self.screen.edge.towards(-up), self.with_run(place, (*x, self.run(place).1)));
                Some(Shape { x: at.x + dx, y: at.y + dy, ..at })
            }
            _ => None,
        }
    }

    /// The pill at that point.
    pub(in crate::bar) fn part_at(&self, x: f32, y: f32) -> Option<Part> {
        let row = self.shapes();
        self.order().into_iter().filter(|part| self.has(*part)).find(|part| {
            let s = row[*part as usize];
            x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h
        })
    }

    /// The button went down there: on an app, or on what of a pill isn't dragged by itself, that is in the hand, and is
    /// dragged if the pointer goes far enough with the button down. Until then nothing is seen of it: it may be a click.
    pub fn grasp(&mut self, x: f32, y: f32) {
        let (row, from) = (self.shapes(), self.along_at(x, y));
        let part = self.part_at(x, y).filter(|part| self.can_take(*part) && self.loose_part(*part));
        // (An app is as wide as its light. Between two of them it is the pill that is taken.)
        let on_app = |n| part.is_none() || (from - self.middle(Hit::App(n))).abs() <= self.px(self.slot() - 4.0) / 2.0;
        let (held, left) = match (self.hit(x, y), part) {
            // (Where each window has a button only the small icons are the user's to put in order.)
            (Some(Hit::App(n)), _) if self.titled() && self.shown[n].1.count > 0 => return self.hand = None,
            // (The Dock's bin is always the last.)
            (Some(Hit::App(n)), _) if self.is_dock() && lumbak_core::offers::is_bin(&self.shown[n].0) => return self.hand = None,
            (Some(Hit::App(n)), _) if on_app(n) => (Held::App(self.shown[n].0.clone()), self.run(row[Part::Apps as usize]).0 + self.tile_at(n)),
            // (At its own ends too, beside the apps, it is the pill that is taken.)
            (Some(Hit::Start), Some(_)) if (from - self.middle(Hit::Start)).abs() <= self.px(self.slot() - 4.0) / 2.0 => (Held::Start(self.start_end()), self.run(self.start_tile()).0),
            (Some(Hit::Tray(_) | Hit::Peek(_)), _) | (_, None) => return self.hand = None,
            (_, Some(part)) => (Held::Part { part, order: self.order(), cuts: self.cuts() }, self.run(row[part as usize]).0),
        };
        self.hand = Some(Hand { held, from, off: from - left, moves: false, x: left, onto: None, esc: None, press: (x, y), free: None, up: 0.0 });
        if self.gripped() {
            self.take_pointer(&row);
        }
    }

    /// That app, which has just come onto the bar with the pointer at `x` along it (out of a folder), is in the hand by its middle.
    pub fn take(&mut self, app: String, x: f32) {
        // (As if it had been pressed so far away that the next move takes it.)
        let reach = self.px(TRAVEL);
        self.hand = Some(Hand { held: Held::App(app), from: x - 2.0 * reach, off: self.px(if self.titled() { self.tile_wide() } else { self.slot() }) / 2.0 - reach, moves: false, x, onto: None, esc: None, press: (0.0, 0.0), free: None, up: 0.0 });
    }

    /// The pill under the button is in the hand from now on, if it can be.
    pub(in crate::bar) fn taken_off(&mut self) -> bool {
        let part = match &self.hand { Some(Hand { held: Held::Part { part, .. }, .. }) => *part, _ => return false };
        let can = self.can_take(part);
        self.hand = self.hand.take().filter(|_| can).map(|hand| Hand { moves: true, ..hand });
        if can {
            self.pressed = None;
        }
        can
    }

    /// The pointer is there with the button down on a pill that can leave the row: it is taken by going off it too.
    pub(in crate::bar) fn take_off(&mut self, at: (f32, f32)) {
        let (reach, along) = (self.px(TRAVEL), self.along_at(at.0, at.1));
        let Some(hand) = self.hand.as_mut().filter(|hand| !hand.moves && matches!(hand.held, Held::Part { part, .. } if lumbak_core::hook::PARTS.contains(&part))) else { return };
        if (at.0 - hand.press.0).hypot(at.1 - hand.press.1) >= reach && (along - hand.from).abs() < reach {
            (hand.from, hand.off) = (along - reach, hand.off - reach); // (`haul` gives them back)
        }
    }

    /// The pointer is at `x` along the bar with the button down, and what is in the hand goes along. If that is an app
    /// and it has passed others: its place, and the one it has to be given, on every bar.
    pub fn haul(&mut self, painter: &Painter, x: f32) -> Result<Option<(usize, usize)>> {
        let reach = self.px(TRAVEL);
        let Some(hand) = self.hand.as_mut().filter(|h| !matches!(h.held, Held::Nothing)) else { return Ok(None) };
        let starts = !hand.moves;
        if starts {
            if (x - hand.from).abs() < reach {
                return Ok(None);
            }
            let pill = matches!(hand.held, Held::Part { .. });
            // (Something may have come out of the bar since the press.)
            if (pill || matches!(hand.held, Held::Start(_))) && !self.movable() {
                self.hand = None;
                return Ok(None);
            }
            if pill {
                self.loosen(painter)?;
            }
            let Some(hand) = &mut self.hand else { return Ok(None) };
            // It sets off from where it is, not with a jump to where the pointer has got to.
            hand.off += (x - hand.from).clamp(-reach, reach);
            hand.moves = true;
            self.pressed = None; // what gives under a press comes back
        }
        let Some(hand) = &self.hand else { return Ok(None) };
        let left = x - hand.off;
        match hand.held {
            Held::App(_) => self.haul_app(painter, left, starts),
            Held::Start(_) => self.haul_start(left, starts).map(|_| None),
            _ => self.haul_part(left, starts).map(|_| None),
        }
    }

    /// Start's tile goes with the pointer along the apps; past their middle they go to the end it was at.
    fn haul_start(&mut self, left: f32, starts: bool) -> Result<()> {
        if starts {
            self.lay()?;
            for flag in self.flags.iter().rev() {
                let visual = flag.visual();
                visual.Parent()?.Children()?.Remove(visual)?;
                self.apps.hold(visual)?; // over the apps
            }
        }
        let ((from, long), had, pad, slot) = (self.run(self.shapes()[Part::Apps as usize]), self.first(), self.px(self.pad()), self.px(self.slot()));
        let x = (left - from).clamp(pad, (long - pad - slot).max(pad));
        let (to_x, to_y) = self.pair((x, 0.0));
        self.flags.iter().try_for_each(|flag| flag.put(to_x, to_y))?;
        let Some(Hand { held: Held::Start(side), .. }) = &mut self.hand else { return Ok(()) };
        let to = order::start_side(x + slot / 2.0, long, *side);
        if std::mem::replace(side, to) == to { Ok(()) } else { self.apps_shift(had) }
    }

    fn haul_app(&mut self, painter: &Painter, left: f32, starts: bool) -> Result<Option<(usize, usize)>> {
        let Some(n) = self.carried() else {
            // It has closed meanwhile.
            self.hand = None;
            self.ring_off()?;
            return Ok(None);
        };
        if starts {
            self.lay()?;
        }
        // Over the others; on a flat bar, out of the rows, which turn under it.
        let visual = self.tiles[n].visual();
        let under = visual.Parent()?;
        if starts || self.flat.as_ref().is_some_and(|f| !f.ground.holds(visual)) {
            under.Children()?.Remove(visual)?;
            if let Some(f) = &self.flat { f.ground.hold(visual)? } else { self.hold_tile(visual)? }
        }
        let (first, slot) = (self.tile_at(0), self.step());
        let mut x = left - self.run(self.shapes()[Part::Apps as usize]).0 - first;
        // The places it can go to: on a flat bar, those of the row in sight, which the wheel changes.
        // ponytail: a rest on an arrow doesn't turn them; a timer while it is held there would.
        // (Of those that can be moved.)
        let all = match &self.flat {
            Some(f) if f.skin.titled() => f.rows.apps().1,
            _ => self.tiles.len(),
        };
        let before = match &self.flat {
            Some(f) if f.rows.sight * self.each() < all => f.rows.sight * self.each(),
            _ => n - n % self.each(),
        };
        // (One of those that can't may be in the hand all the same: it stays where it is.)
        let there = all.saturating_sub(before).clamp(1, self.each());
        let most = slot * (there - 1) as f32;
        let along = first + x.clamp(0.0, most);
        let (to_x, to_y) = self.pair((along, 0.0));
        self.tiles[n].put(to_x, to_y)?;
        if self.flat() {
            // (Past the first and the last by less than half a place, or it could never be let go beside them.)
            x = x.clamp(-0.45 * slot, most + 0.45 * slot) + slot * before as f32;
        }
        // (What comes from another program goes in no folder: over an open app it may be for that one.)
        let comes = self.shown[n].0 == COMING;
        let over = folders::over(x / slot, n, all, |k| if comes { self.has_windows(k) } else { folders::joins(&self.shown[n].0, &self.shown[k].0) });
        let on = if let Over::On(k) = over { Some(self.shown[k].0.clone()) } else { None };
        let Some(hand) = self.hand.as_mut() else { return Ok(None) };
        hand.x = along;
        if hand.onto.as_ref().map(|o| &o.0) != on.as_ref() {
            hand.onto = on.map(|app| (app, Instant::now()));
            if let Over::On(k) = over && !comes { self.ring(painter, k)? } else { self.ring_off()? }
        }
        // (From another row it comes into this one, not to the end of the one before nor the start of the next.)
        let here = |to: usize| to.clamp(before, before + there - 1);
        Ok(match over {
            Over::Place(to) if here(to) != n => Some((n, here(to))),
            // (A fast hand got there without passing the others: the place is beside that app.)
            Over::On(k) if comes && n.abs_diff(k) > 1 => Some((n, if n > k { k + 1 } else { k - 1 })),
            _ => None,
        })
    }

    /// That app is open, and is no folder.
    // ponytail: a folder's apps can't be told apart from here, so none of their windows comes. It could open instead.
    fn has_windows(&self, k: usize) -> bool {
        self.shown[k].1.count > 0 && !folders::is(&self.shown[k].0)
    }

    /// The open app that something dragged from another program is over at that point. If it could be pinned (`pins`), only over
    /// the app's middle: beside it, it is on its way to a place there.
    pub fn held_over(&self, (x, y): (f32, f32), pins: bool) -> Option<String> {
        // (A button with a title is wide, and no pin goes beside it: all of it is for its window.)
        if self.titled() {
            let Some(Hit::App(n)) = self.hit(x, y) else { return None };
            return self.has_windows(n).then(|| self.shown[n].0.clone());
        }
        if let Some(hand) = self.hand.as_ref().filter(|h| h.moves) {
            return hand.onto.as_ref().map(|onto| onto.0.clone());
        }
        let Some(Hit::App(n)) = self.hit(x, y) else { return None };
        let at = n as f32 + (self.along_at(x, y) - self.middle(Hit::App(n))) / self.step();
        let on = self.has_windows(n) && (!pins || folders::over(at, usize::MAX, self.shown.len(), |k| k == n) == Over::On(n));
        on.then(|| self.shown[n].0.clone())
    }

    /// The window whose button is at that point, on a bar with one for each.
    pub fn window_at(&self, (x, y): (f32, f32)) -> Option<isize> {
        let Some(Hit::App(n)) = self.hit(x, y) else { return None };
        self.shown.get(n).map(|s| s.1.window).filter(|w| *w != 0)
    }

    /// What opens the Start menu, if what comes from another program is over it: the button, or the main pill. (The bar closes in as it
    /// gets there, and what `was` under it moves by half a place: it still is.)
    pub fn start_under(&self, (x, y): (f32, f32), was: bool) -> Option<Hit> {
        let (at, on) = if self.start_in_pill() { (self.shapes()[Part::Pill as usize], Hit::Pill) } else { (self.start_tile(), Hit::Start) };
        let ((from, long), more, along) = (self.run(at), if was { self.px(SLOT) / 2.0 } else { 0.0 }, self.along_at(x, y));
        (long > 0.0 && self.on_row((x, y)) && along >= from - more && along < from + long + more).then_some(on)
    }

    /// The recycle bin, if what comes from another program is over it. (As with Start: the place that was made closes in, and it moves.)
    pub fn bin_under(&self, (x, y): (f32, f32), was: bool) -> Option<Hit> {
        let on = Hit::App(self.shown.iter().position(|(app, _)| app == lumbak_platform::bin::KEY)?);
        let near = self.step() / 2.0 + if was { self.px(SLOT) / 2.0 } else { 0.0 };
        (self.on_row((x, y)) && (self.along_at(x, y) - self.middle(on)).abs() < near).then_some(on)
    }

    /// The place that is nearest to that point, if an app is there: its own, or the next one.
    pub fn place_at(&self, (x, y): (f32, f32)) -> Option<usize> {
        let Some(Hit::App(n)) = self.hit(x, y) else { return None };
        Some(n + usize::from(self.along_at(x, y) > self.middle(Hit::App(n))))
    }

    fn haul_part(&mut self, left: f32, starts: bool) -> Result<()> {
        let ((row, most), long, gap, air) = (self.laid(), self.screen.long(), self.gap(), self.air());
        let along = self.along(&row, most);
        let widths = self.order().map(|part| if self.has(part) { self.run(row[part as usize]).1 } else { 0.0 });
        let Some(Hand { held: Held::Part { part, order, cuts }, x, .. }) = &mut self.hand else { return Ok(()) };
        let Some(n) = order.iter().position(|p| p == part) else { return Ok(()) };
        let (part, wide) = (*part, widths[n]);
        *x = left.clamp(0.0, (long - wide).max(0.0)).round();
        let x = *x;
        let (to, now) = order::finds(widths, n, *cuts, x + along + wide / 2.0, long, gap, air);
        let other = to != n || now != *cuts;
        order::shift(order, n, to);
        *cuts = now;
        if starts {
            self.part_rises(part)?;
        }
        self.glasses()[part as usize].carry(x)?;
        if part == Part::Status && self.joined() {
            self.clock.carry(x + self.run(row[Part::Clock as usize]).0 - self.run(row[part as usize]).0)?;
        }
        if starts || other { self.lay() } else { self.lay_base() }
    }

    /// The button came up. What was dragged goes to its place; none: nothing was, and it is a click.
    pub fn let_go(&mut self) -> Result<Option<Dropped>> {
        let place = self.carried();
        self.ring_off()?;
        let Some(hand) = self.hand.take_if(|h| h.moves || matches!(h.held, Held::Nothing)) else {
            let gripped = self.gripped();
            self.hand = None;
            if gripped {
                self.take_pointer(&self.shapes());
            }
            return Ok(None);
        };
        let onto = hand.onto.filter(|(app, since)| since.elapsed() >= HOLD && self.shown.iter().any(|s| s.0 == *app));
        Ok(Some(match hand.held {
            // (Its tile stays where it is: it goes into the folder from there.)
            Held::App(app) if app != COMING && let Some((onto, _)) = onto => Dropped::Into(app, onto),
            Held::App(_) => {
                if let Some(n) = place {
                    self.into_row(n, hand.x)?;
                    let (x, y) = self.tile_to(n);
                    self.tiles[n].slide(x, y)?;
                }
                Dropped::App
            }
            Held::Start(side) => {
                self.chosen.start_side = side;
                self.reseat_start(self.first())?;
                Dropped::Start(side)
            }
            Held::Part { part, order, cuts } => {
                self.fasten()?;
                if let Some((to, before)) = hand.free.and_then(|free| Some((free.aim?, free.before))) {
                    self.chosen.hook(part, Some(to), before);
                    self.lay()?;
                    self.unfree(part)?;
                    return Ok(Some(Dropped::Hook(to, before)));
                }
                // (It may have been hooked before: here it is on the bar again.)
                self.chosen.hook(part, None, None);
                self.chosen.set_order(order, cuts);
                self.lay()?;
                self.unfree(part)?;
                Dropped::Part(order, cuts)
            }
            Held::Nothing => Dropped::Nothing,
        }))
    }

    /// The app's tile that was over the rows of a flat bar, so far along it, goes back to them, where it is seen.
    fn into_row(&self, n: usize, along: f32) -> Result<()> {
        let visual = self.tiles[n].visual();
        let Some(f) = self.flat.as_ref().filter(|f| f.ground.holds(visual)) else { return Ok(()) };
        visual.Parent()?.Children()?.Remove(visual)?;
        self.hold_tile(visual)?;
        let (x, y) = self.pair((along, f.rows.sight as f32 * self.px(self.high())));
        self.tiles[n].put(x, y)
    }

    /// The bar is about to show the apps in `now`. If they are those it shows in another order, each
    /// tile goes to its new place, with its mark, and nothing is painted.
    pub(in crate::bar) fn reseat(&mut self, now: &[(String, Marks)]) -> Result<()> {
        let from: Option<Vec<usize>> = now.iter().map(|one| self.shown.iter().position(|s| same(s, one))).collect();
        let Some(from) = from.filter(|from| from.len() == self.shown.len() && !from.is_sorted()) else { return Ok(()) };
        let all = std::mem::take(&mut self.shown).into_iter().zip(std::mem::take(&mut self.tiles)).zip(std::mem::take(&mut self.marks));
        let mut all: Vec<_> = all.map(Some).collect();
        for n in &from {
            if let Some(((shown, tile), mark)) = all[*n].take() {
                self.shown.push(shown);
                self.tiles.push(tile);
                self.marks.push(mark);
            }
        }
        // (The one in the hand is where the pointer has it. The marks are `show`'s.)
        let carried = self.carried();
        let mut gone = Vec::new();
        for (i, tile) in self.tiles.iter().enumerate().filter(|(i, _)| from[*i] != *i && Some(*i) != carried) {
            gone.extend(self.reseat_tile(tile, self.tile_to(from[i]), self.tile_to(i))?);
        }
        let mut old = Vec::new();
        for (i, from) in from.iter().enumerate() {
            old.extend(self.rerow_marks(i, self.tile_to(*from))?);
        }
        if !gone.is_empty() || !old.is_empty() {
            self.bin((gone, old));
        }
        Ok(())
    }

    /// For a trial: the parts in sight from the left, and the apps (no part), each with its middle.
    pub fn places(&self) -> Vec<(Option<Part>, f32, f32)> {
        let row = self.shapes();
        let middle = |s: Shape| self.run(s).0 + self.run(s).1 / 2.0;
        let parts = self.order().into_iter().filter(|p| self.has(*p)).map(|p| (Some(p), middle(row[p as usize])));
        let apps = (0..self.shown.len()).map(|i| (None, self.middle(Hit::App(i))));
        parts.chain(apps).map(|(what, along)| {
            let (x, y) = self.pair((along, self.halfway()));
            (what, x, y)
        }).collect()
    }

    /// The middle of the row, across it. (The clock's: it never opens.)
    fn halfway(&self) -> f32 {
        let clock = self.shapes()[Part::Clock as usize];
        self.pair((clock.x, clock.y)).1 + self.px(self.high()) / 2.0
    }

    /// The middle of what can be pointed at, for a trial (`crate::overflow`). None: this bar hasn't got it.
    pub fn point_of(&self, on: Hit) -> Option<(f32, f32)> {
        if self.flat() {
            return self.flat_places().into_iter().find(|p| p.0 == on).map(|p| (p.1, p.2));
        }
        Some(self.pair((self.middle(on), self.halfway())))
    }
}

#[cfg(test)]
mod tests {
    use crate::bar::row::fit::tests::Trial;
    use crate::bar::seen::{Seen, looked_at};
    use super::*;
    use lumbak_core::pill::Notification;
    use lumbak_core::settings::{Look, Settings, StartMenu};

    fn trial(look: Look, position: Edge, clock_in_status: bool) -> Result<Trial> {
        let mut t = Trial::with(Settings { look, position, clock_in_status, ..Settings::default() })?;
        t.apps(3, 0)?;
        Ok(t)
    }

    /// Each of our bars: the look, the edge, and whether the clock is in the status pill.
    fn ours() -> impl Iterator<Item = (Look, Edge, bool)> {
        [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.into_iter().flat_map(move |edge| [false, true].map(|joined| (look, edge, joined))))
    }

    /// Just inside a pill's end, in its middle across.
    fn end_of(bar: &Bar, part: Part) -> (f32, f32) {
        let at = bar.shapes()[part as usize];
        let ((from, _), across) = (bar.run(at), bar.pair((at.x + at.w / 2.0, at.y + at.h / 2.0)).1);
        bar.pair((from + 4.0, across))
    }

    /// With nothing turned on: a press on any pill is the click it was until the pointer goes far enough, and then it is in the hand,
    /// with the marks; and put back, all is as before.
    #[test]
    fn any_pill_is_taken_by_dragging_it() -> Result<()> {
        for (look, edge, joined) in ours() {
            let mut t = trial(look, edge, joined)?;
            for part in Part::ALL.map(|p| p.0).into_iter().filter(|part| t.bar.has(*part)).collect::<Vec<_>>() {
                let what = format!("{look:?} {edge:?} {part:?}");
                let ((x, y), row) = (end_of(&t.bar, part), t.bar.shapes());
                let (hit, along) = (t.bar.hit(x, y), t.bar.along_at(x, y));
                t.bar.grasp(x, y);
                t.bar.haul(&t.painter, along + TRAVEL - 1.0)?;
                assert!(!t.bar.carrying() && t.bar.grips.is_empty() && t.bar.shapes() == row && t.bar.hit(x, y) == hit, "{what}");
                assert!(t.bar.let_go()?.is_none(), "{what}: a click");

                t.bar.grasp(x, y);
                t.bar.haul(&t.painter, along + TRAVEL)?;
                t.bar.zones(&t.painter)?;
                assert_eq!(t.bar.held_part(), Some(part), "{what}");
                assert!(!t.bar.grips.is_empty() && t.bar.zones.is_some(), "{what}");
                t.bar.haul(&t.painter, t.bar.screen.long() / 3.0)?;
                t.bar.hand_back()?;
                assert!(t.bar.held_part().is_none() && t.bar.grips.is_empty() && t.bar.zones.is_none() && t.bar.shapes() == row, "{what}");
                assert!(t.bar.glasses().into_iter().zip(row).all(|(glass, at)| t.bar.run(glass.to()) == t.bar.run(at)), "{what}");
                assert!(matches!(t.bar.let_go()?, Some(Dropped::Nothing)), "{what}: no click");
            }
        }
        Ok(())
    }

    /// An app, Start's tile and a tray's icon have a drag of their own; between two apps it is their pill that is taken.
    #[test]
    fn what_has_a_drag_of_its_own_keeps_it() -> Result<()> {
        for (look, edge) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
            let what = format!("{look:?} {edge:?}");
            // (With room for all of it: narrower, the apps are side by side.)
            let mut t = Seen::on(Settings { look, position: edge, start_menu: lumbak_core::settings::StartMenu::Tile, ..Settings::default() }, 1.0, (1600, 1400))?;
            let half = t.bar.step() / 2.0;
            let mut held = |on: Hit, aside: f32| -> Result<(Option<Part>, bool)> {
                let at = t.bar.shapes()[Part::Apps as usize];
                let across = t.bar.pair((at.x + at.w / 2.0, at.y + at.h / 2.0)).1;
                let along = t.bar.middle(on) + aside;
                let (x, y) = t.bar.pair((along, across));
                t.bar.grasp(x, y);
                t.bar.haul(&t.painter, along + 2.0 * TRAVEL)?;
                let is = (t.bar.held_part(), t.bar.carrying());
                t.bar.let_go()?;
                Ok(is)
            };
            assert_eq!(held(Hit::App(1), 0.0)?, (None, true), "{what}");
            assert_eq!(held(Hit::App(1), half - 1.0)?, (Some(Part::Apps), true), "{what}");
            assert_eq!(held(Hit::Start, 0.0)?, (None, true), "{what}");
            assert_eq!(held(Hit::Start, half - 1.0)?, (Some(Part::Apps), true), "{what}");
            assert_eq!(held(Hit::Tray(0), 0.0)?, (None, false), "{what}");
            assert_eq!(held(Hit::System, 0.0)?, (Some(Part::Status), true), "{what}");
        }
        Ok(())
    }

    /// A bar of ours with Start's tile, and room for all of it.
    fn with_start(chosen: Settings) -> Result<Seen> {
        Seen::on(Settings { start_menu: StartMenu::Tile, ..chosen }, 1.0, (1600, 1400))
    }

    /// The tile is at that end of the apps, and each thing answers where it is, with its marks under it.
    fn start_is_at(bar: &Bar, side: StartSide, what: &str) {
        let apps = 0..bar.shown.len();
        let mut row: Vec<Hit> = apps.clone().map(Hit::App).collect();
        row.insert(if side == StartSide::End { row.len() } else { 0 }, Hit::Start);
        assert!(row.iter().map(|on| bar.middle(*on)).is_sorted_by(|a, b| b - a >= 30.0), "{what}: {:?}", row.iter().map(|on| bar.middle(*on)).collect::<Vec<_>>());
        for on in row {
            let (x, y) = bar.point_of(on).unwrap();
            assert!(bar.hit(x, y) == Some(on), "{what}: {}", bar.middle(on));
        }
        let (from, long) = bar.run(bar.shapes()[Part::Apps as usize]);
        for n in apps.filter(|n| !bar.marks[*n].is_empty()) {
            let marks: Vec<_> = bar.marks[n].iter().map(|m| bar.run(m.to())).collect();
            let (first, last) = (marks[0], marks[marks.len() - 1]);
            assert!((from + (first.0 + last.0 + last.1) / 2.0 - bar.middle(Hit::App(n))).abs() <= 1.0, "{what}: the marks of {n}");
        }
        let tile = bar.run(bar.start_tile());
        assert!(tile.0 >= from && tile.0 + tile.1 <= from + long && bar.seat == bar.start_from(), "{what}");
    }

    #[test]
    fn start_is_dragged_to_the_other_end_of_the_apps() -> Result<()> {
        use StartSide::{End, Start};
        for (look, edge) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
            let what = format!("{look:?} {edge:?}");
            let mut t = with_start(Settings { look, position: edge, ..Settings::default() })?;
            let row = t.bar.shapes();
            let (from, long) = t.bar.run(row[Part::Apps as usize]);
            start_is_at(&t.bar, Start, &what);
            for (was, other, way) in [(Start, End, 1.0), (End, Start, -1.0)] {
                let (x, y) = t.bar.point_of(Hit::Start).unwrap();
                let along = t.bar.along_at(x, y);
                // Until it has gone far enough, it is the click it was.
                t.bar.grasp(x, y);
                t.bar.haul(&t.painter, along + way * (TRAVEL - 1.0))?;
                assert!(!t.bar.carrying() && t.bar.hit(x, y) == Some(Hit::Start) && t.bar.let_go()?.is_none(), "{what}: a click");

                // (The tile is behind the pointer by what it took to be a drag.)
                let middle = from + long / 2.0 + way * TRAVEL;
                for back in [true, false] {
                    t.bar.grasp(x, y);
                    t.bar.haul(&t.painter, along + way * TRAVEL)?;
                    assert!(t.bar.returns() && t.bar.held_part().is_none() && t.bar.start_end() == was, "{what}");
                    t.bar.haul(&t.painter, middle - way * 3.0)?;
                    assert_eq!(t.bar.start_end(), was, "{what}: not yet at the middle");
                    t.bar.haul(&t.painter, middle + way * 3.0)?;
                    assert_eq!((t.bar.start_end(), t.bar.chosen.start_side), (other, was), "{what}: past it");
                    if way > 0.0 && !back {
                        looked_at(&t, &format!("start-{look:?}-{edge:?}-halfway"))?;
                    }
                    t.bar.haul(&t.painter, middle + way * 900.0)?;
                    if back {
                        t.bar.hand_back()?;
                        assert!(matches!(t.bar.let_go()?, Some(Dropped::Nothing)), "{what}: no click");
                        start_is_at(&t.bar, was, &what);
                    }
                }
                assert!(matches!(t.bar.let_go()?, Some(Dropped::Start(side)) if side == other), "{what}");
                start_is_at(&t.bar, other, &what);
                assert!(t.bar.shapes() == row, "{what}: the pills are where they were");
                looked_at(&t, &format!("start-{look:?}-{edge:?}-{other:?}"))?;
            }
        }
        Ok(())
    }

    #[test]
    fn start_goes_to_the_end_that_is_chosen_and_stays_after_the_last_app() -> Result<()> {
        for (look, edge) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
            let what = format!("{look:?} {edge:?}");
            let mut t = Trial::with(Settings { look, position: edge, start_menu: StartMenu::Tile, start_side: StartSide::End, ..Settings::default() })?;
            // (Until the apps are as close as they get: past that some are out of sight.)
            for many in [1, 4, 9, 3, 14, 5] {
                t.apps(many, 0)?;
                start_is_at(&t.bar, StartSide::End, &format!("{what}, {many} apps"));
            }
            for (start_side, start_menu) in [(StartSide::Start, StartMenu::Tile), (StartSide::End, StartMenu::Tile), (StartSide::Start, StartMenu::Pill), (StartSide::End, StartMenu::Windows)] {
                t.bar.set(&Settings { start_side, start_menu, ..t.bar.chosen().clone() })?;
                if start_menu != StartMenu::Pill {
                    start_is_at(&t.bar, start_side, &what);
                }
            }
        }
        Ok(())
    }

    /// The menu opens over it where it is, and the same place puts it away.
    #[test]
    fn the_menu_opens_over_start_at_either_end() -> Result<()> {
        for look in [Look::Islands, Look::Base] {
            let mut middles = Vec::new();
            for start_side in [StartSide::Start, StartSide::End] {
                let mut t = with_start(Settings { look, start_side, ..Settings::default() })?;
                let (x, y) = t.bar.point_of(Hit::Start).unwrap();
                t.bar.point(Some((x, y)))?;
                t.bar.start(&t.engine, &t.painter, &mut Start::of_nobody(), &[Seen::app(0), Seen::app(1)])?;
                let at = t.bar.start_at().unwrap();
                assert!((at.x + at.w / 2.0 - x).abs() <= 1.0, "{look:?} {start_side:?}");
                assert!(t.bar.hit(x, y) == Some(Hit::Start), "{look:?} {start_side:?}");
                looked_at(&t, &format!("start-{look:?}-menu-{start_side:?}"))?;
                // (With it out the tile can't be taken from under it.)
                t.bar.grasp(x, y);
                t.bar.haul(&t.painter, x + 100.0)?;
                assert!(!t.bar.carrying(), "{look:?} {start_side:?}");
                t.bar.open(None)?;
                middles.push(x);
            }
            assert_eq!(middles[1] - middles[0], 5.0 * SLOT, "{look:?}");
        }
        Ok(())
    }

    #[test]
    fn start_is_not_dragged_on_a_locked_bar_nor_in_windows_looks() -> Result<()> {
        for (look, lock_bar) in [(Look::Islands, true), (Look::Base, true), (Look::Windows10, false), (Look::Windows81, false), (Look::Windows7, false), (Look::WindowsVista, false)] {
            let mut t = with_start(Settings { look, lock_bar, start_side: StartSide::End, ..Settings::default() })?;
            let (x, y) = t.bar.point_of(Hit::Start).unwrap();
            assert_eq!(x > t.bar.middle(Hit::App(4)), !look.flat(), "{look:?}");
            t.bar.grasp(x, y);
            t.bar.haul(&t.painter, x + 100.0)?;
            assert!(!t.bar.carrying(), "{look:?}");
        }
        Ok(())
    }

    /// Locked, in Windows' looks, or with something out of the bar, no pill moves; also if that came after the press. The apps do.
    #[test]
    fn there_are_times_when_none_can_be_taken() -> Result<()> {
        let takes = |t: &mut Seen| -> Result<bool> {
            let (x, y) = end_of(&t.bar, Part::Clock);
            t.bar.grasp(x, y);
            t.bar.haul(&t.painter, t.bar.along_at(x, y) - 2.0 * TRAVEL)?;
            let took = t.bar.held_part().is_some();
            t.bar.let_go()?;
            Ok(took)
        };
        for look in [Look::Islands, Look::Base] {
            let mut t = Seen::with(Settings { look, ..Settings::default() }, 1.0)?;
            assert!(takes(&mut t)?, "{look:?}");
            t.bar.open(Some(Panel::Quick))?;
            assert!(!takes(&mut t)?, "{look:?}: a panel");
            t.bar.open(None)?;
            t.bar.menu(&t.engine, &t.painter, end_of(&t.bar, Part::Clock), None)?;
            assert!(!takes(&mut t)?, "{look:?}: a menu");
            t.bar.menu_away()?;
            let note = Notification { id: 1, title: "Somebody".into(), text: "Something".into(), sender: Seen::app(1), call: false, code: None };
            t.bar.notice(&t.painter, Some(&notice::Notice { note: &note, name: "Made-up mail", extra: None, more: 0, until: None }), &mut t.icons)?;
            assert!(t.bar.noticed() && !takes(&mut t)?, "{look:?}: a card");
            t.bar.notice(&t.painter, None, &mut t.icons)?;
            t.bar.withdraw();

            // A panel opened by its key: before the pointer has gone far enough, and with the pill in the hand already.
            let ((x, y), row) = (end_of(&t.bar, Part::Clock), t.bar.shapes());
            let along = t.bar.along_at(x, y);
            for far in [0.0, 60.0] {
                t.bar.grasp(x, y);
                t.bar.haul(&t.painter, along - far)?;
                t.bar.open(Some(Panel::Quick))?;
                t.bar.haul(&t.painter, along - 90.0)?;
                assert!(t.bar.held_part().is_none() && t.bar.grips.is_empty(), "{look:?} {far}");
                t.bar.let_go()?;
                t.bar.open(None)?;
                assert!(t.bar.shapes() == row, "{look:?} {far}");
            }

            t.bar.set(&Settings { lock_bar: true, ..t.bar.chosen().clone() })?;
            assert!(!takes(&mut t)?, "{look:?}: locked");
            let at = t.bar.shapes()[Part::Apps as usize];
            let app = t.bar.middle(Hit::App(0));
            t.bar.grasp(app, at.y + at.h / 2.0);
            t.bar.haul(&t.painter, app + 2.0 * TRAVEL)?;
            assert!(t.bar.carrying() && t.bar.carried() == Some(0), "{look:?}: an app, locked");
            t.bar.let_go()?;
        }
        for look in [Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista] {
            let mut t = Seen::with(Settings { look, ..Settings::default() }, 1.0)?;
            assert!(!takes(&mut t)?, "{look:?}");
        }
        Ok(())
    }

    /// For somebody to look at (`LUMBAK_SHOTS`): the bar with a pill in the hand, and once it is let go.
    #[test]
    fn what_a_drag_looks_like() -> Result<()> {
        for (look, edge) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
            let mut t = Seen::on(Settings { look, position: edge, ..Settings::default() }, 1.0, (1280, 800))?;
            let (x, y) = end_of(&t.bar, Part::Clock);
            t.bar.grasp(x, y);
            let along = t.bar.along_at(x, y);
            for far in [10.0, 60.0, 120.0] {
                t.bar.haul(&t.painter, along - far)?;
                t.bar.zones(&t.painter)?;
            }
            looked_at(&t, &format!("drag-{look:?}-{edge:?}-held"))?;
            t.bar.let_go()?;
            t.bar.zones(&t.painter)?;
            looked_at(&t, &format!("drag-{look:?}-{edge:?}-let-go"))?;
        }
        Ok(())
    }
}
