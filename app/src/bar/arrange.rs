//! Putting the bar in another order by hand: an app's tile is dragged along its pill, and a pill along the bar, by whatever on
//! it isn't dragged by itself; unless the bar is locked (`Settings::lock_bar`). One thing at a time is in the hand, from the
//! press that takes it to the button coming up; the loop's side of it is `hand.rs`. With a pill in it the bar is loose: the
//! pills go a little apart, each with a mark on it, until it is let go.
//!
//! What is dragged follows the pointer at once (a spring would lag behind it), and what makes room for
//! it goes on springs. Nothing is painted. The apps change places as they are passed, on every bar;
//! the pills do only here until the button comes up, so that Esc leaves them as they were.
use super::*;
use lumbak_compose::Pin;
use lumbak_core::folders::{self, HOLD, Over};
use lumbak_core::order::{self, Cuts, TRAVEL};
use lumbak_core::settings::Order;
use std::time::Instant;

/// Between the pills while they are loose.
pub(super) const LOOSE: f32 = 18.0;
/// The mark on a loose pill that says it can be taken, and from the pill's top to it.
const GRIP: (f32, f32) = (18.0, 3.0);
const UNDER: f32 = 3.0;
/// How far over the others a pill in the hand is.
const LIFTED: f32 = 6.0;

enum Held {
    /// An app, by its name: the apps may be others before the button comes up.
    App(String),
    Part {
        part: Part,
        /// What the bar's order is with it where it is now, and how many of it are at each end.
        order: Order,
        cuts: Cuts,
    },
    /// What was held has been put back: the button that has still to come up does nothing.
    Nothing,
}

pub(super) struct Hand {
    held: Held,
    /// Where the pointer went down, and how far that is from the thing's left.
    from: f32,
    off: f32,
    /// It has gone far enough: this is a drag, not a click.
    moves: bool,
    /// The thing's left now, in px of the screen's window.
    x: f32,
    /// The app that the one in the hand is held over, and since when.
    onto: Option<(String, Instant)>,
    /// What has Esc heard, while a pill is in it.
    esc: Option<crate::pull::Esc>,
}

/// What the button let go of when it came up.
pub enum Dropped {
    App,
    /// That app, held long enough over another or over a folder: it goes in with it.
    Into(String, String),
    /// A pill, and the bar's order now, with how many are at each end.
    Part(Order, Cuts),
    Nothing,
}

/// The mark on a loose pill, in the middle of it whatever its width.
pub(super) struct Grip {
    mark: Plate,
    _pin: Pin,
}

/// Whether two are the same one on the bar: an app, or on one with titles a window of it.
pub(super) fn same(a: &(String, Marks), b: &(String, Marks)) -> bool {
    a.0 == b.0 && a.1.window == b.1.window
}

impl Bar {
    /// Each pill gets its mark: one of them has just been taken.
    fn loosen(&mut self, painter: &Painter) -> Result<()> {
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

    /// The pill in the hand, if there is one, goes back to where it was taken from.
    pub fn hand_back(&mut self) -> Result<()> {
        if self.held_part().is_none() {
            return Ok(());
        }
        if let Some(hand) = &mut self.hand {
            (hand.held, hand.esc) = (Held::Nothing, None);
        }
        self.fasten()?;
        self.lay()
    }

    /// Esc is heard for as long as that is in the hand.
    pub fn hears_esc(&mut self, esc: Option<crate::pull::Esc>) {
        if let Some(hand) = &mut self.hand {
            hand.esc = esc;
        }
    }

    /// The pills can be taken elsewhere now. (Not with something out of the bar: a panel, the card of a notification or a menu is of
    /// one of them, and would go along or be left behind. The parts of Windows' looks have one order.)
    fn movable(&self) -> bool {
        !self.chosen.lock_bar && !self.flat() && self.open.is_none() && self.menu.is_none() && !self.noticed()
    }

    /// The pills, in the order of [`Part`].
    pub(super) fn glasses(&self) -> [&Glass; Part::ALL.len()] {
        let [load, ai, devices, talk, notes, lumbi] = &self.widgets;
        [&load.glass, &self.pill, &self.apps, &self.status, &self.clock, &ai.glass, &devices.glass, &talk.glass, &notes.glass, &lumbi.glass]
    }

    /// The parts from the left: as chosen, or as they would be with the one in the hand let go now.
    pub(super) fn order(&self) -> Order {
        match &self.hand {
            Some(Hand { held: Held::Part { order, .. }, .. }) => *order,
            _ => self.chosen.order,
        }
    }

    /// How many of them are at each end of the bar: the same.
    pub(super) fn cuts(&self) -> Cuts {
        match &self.hand {
            Some(Hand { held: Held::Part { cuts, .. }, .. }) => *cuts,
            _ => self.chosen.cuts(),
        }
    }

    /// The parts have been given another order. A bar that has said nothing yet is still under the edge
    /// of the screen: its pills are born in their places and don't cross each other on their way up.
    pub(super) fn ordered(&mut self) -> Result<()> {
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

    /// Something is being dragged.
    pub fn carrying(&self) -> bool {
        self.hand.as_ref().is_some_and(|h| h.moves && !matches!(h.held, Held::Nothing))
    }

    /// The place of the app being dragged.
    pub(super) fn carried(&self) -> Option<usize> {
        match &self.hand {
            Some(Hand { held: Held::App(app), moves: true, .. }) => self.shown.iter().position(|s| s.0 == *app),
            _ => None,
        }
    }

    /// Where that pill is while it is in the hand: with the pointer, a little out of the row, away from the edge. (On one bar,
    /// not out of it.)
    pub(super) fn lifted(&self, part: usize, place: Shape) -> Option<Shape> {
        match &self.hand {
            Some(Hand { held: Held::Part { part: held, .. }, moves: true, x, .. }) if *held as usize == part => {
                let up = if self.base.is_some() { 0.0 } else { self.px(LIFTED) };
                let ((dx, dy), at) = (self.screen.edge.towards(-up), self.with_run(place, (*x, self.run(place).1)));
                Some(Shape { x: at.x + dx, y: at.y + dy, ..at })
            }
            _ => None,
        }
    }

    /// The pill at that point.
    pub(super) fn part_at(&self, x: f32, y: f32) -> Option<Part> {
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
        let part = self.part_at(x, y).filter(|_| self.movable());
        // (An app is as wide as its light. Between two of them it is the pill that is taken.)
        let on_app = |n| part.is_none() || (from - self.middle(Hit::App(n))).abs() <= self.px(SLOT - 4.0) / 2.0;
        let (held, left) = match (self.hit(x, y), part) {
            // (Where each window has a button only the small icons are the user's to put in order.)
            (Some(Hit::App(n)), _) if self.titled() && self.shown[n].1.count > 0 => return self.hand = None,
            (Some(Hit::App(n)), _) if on_app(n) => (Held::App(self.shown[n].0.clone()), self.run(row[Part::Apps as usize]).0 + self.tile_at(n)),
            (Some(Hit::Tray(_) | Hit::Peek(_)), _) | (_, None) => return self.hand = None,
            (_, Some(part)) => (Held::Part { part, order: self.order(), cuts: self.cuts() }, self.run(row[part as usize]).0),
        };
        self.hand = Some(Hand { held, from, off: from - left, moves: false, x: left, onto: None, esc: None });
    }

    /// That app, which has just come onto the bar with the pointer at `x` along it (out of a folder), is in the hand by its middle.
    pub fn take(&mut self, app: String, x: f32) {
        // (As if it had been pressed so far away that the next move takes it.)
        let reach = self.px(TRAVEL);
        self.hand = Some(Hand { held: Held::App(app), from: x - 2.0 * reach, off: self.px(if self.titled() { self.tile_wide() } else { self.slot() }) / 2.0 - reach, moves: false, x, onto: None, esc: None });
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
            if matches!(hand.held, Held::Part { .. }) {
                // (Something may have come out of the bar since the press.)
                if !self.movable() {
                    self.hand = None;
                    return Ok(None);
                }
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
        if matches!(hand.held, Held::App(_)) { self.haul_app(painter, left, starts) } else { self.haul_part(left, starts).map(|_| None) }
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
            let visual = self.tiles[n].visual();
            visual.Parent()?.Children()?.Remove(visual)?;
            self.hold_tile(visual)?; // over the others
        }
        let (first, slot) = (self.tile_at(0), self.step());
        let mut x = left - self.run(self.shapes()[Part::Apps as usize]).0 - first;
        // The places it can go to: on a flat bar, those of the row it is in.
        // ponytail: it can't be taken to another row; the wheel, or a rest on an arrow, could turn them under it.
        let before = n - n % self.each();
        // (Of those that can be moved.)
        let all = match &self.flat {
            Some(f) if f.skin.titled() => f.rows.apps().1,
            _ => self.tiles.len(),
        };
        let most = slot * ((all - before).min(self.each()) - 1) as f32;
        let (to_x, to_y) = self.pair((first + x.clamp(0.0, most), self.pair(self.tile_to(n)).1));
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
        if hand.onto.as_ref().map(|o| &o.0) != on.as_ref() {
            hand.onto = on.map(|app| (app, Instant::now()));
            if let Over::On(k) = over && !comes { self.ring(painter, k)? } else { self.ring_off()? }
        }
        Ok(match over {
            Over::Place(to) if to != n => Some((n, to)),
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
        let glass = self.glasses()[part as usize];
        if starts {
            glass.raise()?;
        }
        glass.carry(x)?;
        if part == Part::Status && self.joined() {
            if starts {
                self.clock.raise()?;
            }
            self.clock.carry(x + self.run(row[Part::Clock as usize]).0 - self.run(row[part as usize]).0)?;
        }
        if starts || other { self.lay() } else { self.lay_base() }
    }

    /// The button came up. What was dragged goes to its place; none: nothing was, and it is a click.
    pub fn let_go(&mut self) -> Result<Option<Dropped>> {
        let place = self.carried();
        self.ring_off()?;
        let Some(hand) = self.hand.take_if(|h| h.moves || matches!(h.held, Held::Nothing)) else {
            self.hand = None;
            return Ok(None);
        };
        let onto = hand.onto.filter(|(app, since)| since.elapsed() >= HOLD && self.shown.iter().any(|s| s.0 == *app));
        Ok(Some(match hand.held {
            // (Its tile stays where it is: it goes into the folder from there.)
            Held::App(app) if app != COMING && let Some((onto, _)) = onto => Dropped::Into(app, onto),
            Held::App(_) => {
                if let Some(n) = place {
                    let (x, y) = self.tile_to(n);
                    self.tiles[n].slide(x, y)?;
                }
                Dropped::App
            }
            Held::Part { order, cuts, .. } => {
                self.chosen.set_order(order, cuts);
                self.fasten()?;
                self.lay()?;
                Dropped::Part(order, cuts)
            }
            Held::Nothing => Dropped::Nothing,
        }))
    }

    /// The bar is about to show the apps in `now`. If they are those it shows in another order, each
    /// tile goes to its new place, with its mark, and nothing is painted.
    pub(super) fn reseat(&mut self, now: &[(String, Marks)]) -> Result<()> {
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
        if !gone.is_empty() {
            self.bin(gone);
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
    use super::super::fit::tests::Trial;
    use super::super::seen::{Seen, looked_at};
    use super::*;
    use lumbak_core::pill::Notification;
    use lumbak_core::settings::{Look, Settings};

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

    /// An app and a tray's icon keep the drag they had; between two apps, and by Start, it is their pill that is taken.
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
            assert_eq!(held(Hit::Start, 0.0)?, (Some(Part::Apps), true), "{what}");
            assert_eq!(held(Hit::Tray(0), 0.0)?, (None, false), "{what}");
            assert_eq!(held(Hit::System, 0.0)?, (Some(Part::Status), true), "{what}");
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
