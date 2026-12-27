//! Putting the bar in another order by hand: an app's tile is dragged along its pill at any time, and
//! with the bar loose ([`Panel::Arrange`]) its pills are. One thing at a time is in the hand, from the
//! press that takes it to the button coming up; the loop's side of it is `hand.rs`.
//!
//! What is dragged follows the pointer at once (a spring would lag behind it), and what makes room for
//! it goes on springs. Nothing is painted. The apps change places as they are passed, on every bar;
//! the pills do only here until the button comes up, so that Esc leaves them as they were.
use super::sections::Home;
use super::*;
use lumbak_compose::Pin;
use lumbak_core::folders::{self, HOLD, Over};
use lumbak_core::order::{self, TRAVEL};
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
        /// The parts that showed when it was taken, and where: what decides where it lands.
        parts: Vec<Part>,
        row: Vec<(f32, f32)>,
        order: Order,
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
}

/// What the button let go of when it came up.
pub enum Dropped {
    App,
    /// That app, held long enough over another or over a folder: it goes in with it.
    Into(String, String),
    /// A pill, and the bar's order now.
    Part(Order),
    Nothing,
}

/// The mark on a loose pill, in the middle of it whatever its width.
pub(super) struct Grip {
    mark: Plate,
    _pin: Pin,
}

impl Bar {
    /// The bar comes loose: its pills go a little apart, each with a mark on it. `open` with anything
    /// else ends it.
    pub fn arrange(&mut self, painter: &Painter) -> Result<()> {
        self.point(None)?;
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
        // (The two sections at the sides stay there: only the parts have an order, and apps are taken from one to another.)
        self.grips = self.glasses().into_iter().take(Part::ALL.len()).map(grip).collect::<Result<_>>()?;
        self.open(Some(Panel::Arrange))
    }

    /// It is loose no more: the marks go, and a pill in the hand goes back.
    pub(super) fn fasten(&mut self) -> Result<()> {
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
        if let Some(hand) = self.hand.as_mut().filter(|h| matches!(h.held, Held::Part { .. })) {
            hand.held = Held::Nothing;
        }
        Ok(())
    }

    /// The pills, in the order of a [`Row`]: those of the apps' sections at the sides only if there are any.
    pub(super) fn glasses(&self) -> Vec<&Glass> {
        let [load, ai, devices] = &self.widgets;
        let parts = [&load.glass, &self.pill, &self.apps, &self.status, &self.clock, &ai.glass, &devices.glass];
        parts.into_iter().chain(self.wing_glasses()).collect()
    }

    /// The parts from the left: as chosen, or as they would be with the one in the hand let go now.
    pub(super) fn order(&self) -> Order {
        match &self.hand {
            Some(Hand { held: Held::Part { order, .. }, .. }) => *order,
            _ => self.chosen.order,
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

    /// The pill in the hand.
    pub(super) fn held_part(&self) -> Option<Part> {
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
        self.order().into_iter().find(|part| {
            let s = row[*part as usize];
            x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h
        })
    }

    /// The button went down there: on an app, or on a pill of a loose bar, that is in the hand, and is
    /// dragged if the pointer goes far enough with the button down.
    pub fn grasp(&mut self, x: f32, y: f32) {
        let row = self.shapes();
        let on = self.loose_app(x, y).or_else(|| self.hit(x, y));
        let (held, left) = match on {
            Some(Hit::App(n)) => (Held::App(self.shown[n].0.clone()), self.run(row[self.pill_with(n)]).0 + self.tile_at(n)),
            Some(Hit::Part(part)) => {
                // (A widget's pill takes no place while it is out of sight.)
                let parts: Vec<Part> = self.order().into_iter().filter(|p| self.has(*p)).collect();
                let places = parts.iter().map(|p| self.run(row[*p as usize])).collect();
                (Held::Part { part, parts, row: places, order: self.order() }, self.run(row[part as usize]).0)
            }
            _ => return self.hand = None,
        };
        let from = self.along_at(x, y);
        self.hand = Some(Hand { held, from, off: from - left, moves: false, x: left, onto: None });
    }

    /// The app there on a loose bar, where the grip of their pill isn't.
    fn loose_app(&self, x: f32, y: f32) -> Option<Hit> {
        if self.open != Some(Panel::Arrange) || self.menu.is_some() {
            return None;
        }
        let (row, within) = (self.shapes(), |s: Shape| x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h);
        let (grip, near) = (self.grip_of_apps(), self.px(GRIP.0));
        if (x - grip.0).abs() < near && (y - grip.1).abs() < self.px(4.0) || self.stands() && (y - grip.1).abs() < near && (x - grip.0).abs() < self.px(4.0) {
            return None;
        }
        self.app_at(&row, self.along_at(x, y), within).filter(|on| matches!(on, Hit::App(_)))
    }

    /// The bar is loose, and one of its pills is there.
    pub fn loose_at(&self, x: f32, y: f32) -> bool {
        self.loose_app(x, y).is_some() || matches!(self.hit(x, y), Some(Hit::Part(_)))
    }

    /// The middle of the mark that the apps' pill is taken by.
    pub(super) fn grip_of_apps(&self) -> (f32, f32) {
        let at = self.screen.lay(self.shapes()[Part::Apps as usize]);
        let mark = Shape { x: at.x + at.w / 2.0, y: at.y + at.h - self.px(UNDER) + self.px(GRIP.1) / 2.0, w: 0.0, h: 0.0, r: 0.0 };
        let mark = self.screen.turn(mark);
        (mark.x, mark.y)
    }

    /// That app, which has just come onto the bar with the pointer at `x` along it (out of a folder), is in the hand by its middle.
    pub fn take(&mut self, app: String, x: f32) {
        // (As if it had been pressed so far away that the next move takes it.)
        let reach = self.px(TRAVEL);
        self.hand = Some(Hand { held: Held::App(app), from: x - 2.0 * reach, off: self.px(self.slot()) / 2.0 - reach, moves: false, x, onto: None });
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
            // It sets off from where it is, not with a jump to where the pointer has got to.
            hand.off += (x - hand.from).clamp(-reach, reach);
            hand.moves = true;
            self.pressed = None; // what gives under a press comes back
        }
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
            self.hold_tile(visual, self.section_of(n))?; // over the others
        }
        // The places it can go to: those of its section and, on a flat bar, of the row it is in.
        // ponytail: it can't be taken to another row; the wheel, or a rest on an arrow, could turn them under it.
        let those = self.those_in(self.section_of(n));
        let before = those.start + (n - those.start) / self.each() * self.each();
        let many = (those.end - before).min(self.each());
        let (first, slot) = (self.tile_at(before), self.step());
        let x = left - self.run(self.shapes()[self.pill_with(n)]).0 - first;
        let within = x.clamp(0.0, slot * (many - 1) as f32);
        let (to_x, to_y) = self.pair((first + within, self.pair(self.tile_to(n)).1));
        self.tiles[n].put(to_x, to_y)?;
        // (A flat bar has no folders. What comes from another program goes in none: over an open app it may be for that one.)
        let comes = self.shown[n].0 == COMING;
        let joins = |k: usize| if comes { self.has_windows(before + k) } else { !self.flat() && folders::joins(&self.shown[n].0, &self.shown[before + k].0) };
        let over = match folders::over(if self.flat() { within } else { x } / slot, n - before, many, joins) {
            Over::Place(k) => Over::Place(before + k),
            Over::On(k) => Over::On(before + k),
        };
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
        if let Some(hand) = self.hand.as_ref().filter(|h| h.moves) {
            return hand.onto.as_ref().map(|onto| onto.0.clone());
        }
        let Some(Hit::App(n)) = self.hit(x, y) else { return None };
        let at = n as f32 + (self.along_at(x, y) - self.middle(Hit::App(n))) / self.step();
        let on = self.has_windows(n) && (!pins || folders::over(at, usize::MAX, self.shown.len(), |k| k == n) == Over::On(n));
        on.then(|| self.shown[n].0.clone())
    }

    /// The place that is nearest to that point, if an app is there: its own, or the next one.
    pub fn place_at(&self, (x, y): (f32, f32)) -> Option<usize> {
        let Some(Hit::App(n)) = self.hit(x, y) else { return None };
        Some(n + usize::from(self.along_at(x, y) > self.middle(Hit::App(n))))
    }

    fn haul_part(&mut self, left: f32, starts: bool) -> Result<()> {
        let (long, chosen) = (self.screen.long(), self.chosen.order);
        let Some(Hand { held: Held::Part { part, parts, row, order }, x, .. }) = &mut self.hand else { return Ok(()) };
        let (part, Some(n)) = (*part, parts.iter().position(|p| p == part)) else { return Ok(()) };
        *x = left.clamp(0.0, (long - row[n].1).max(0.0)).round();
        let mut seen = parts.clone();
        order::shift(&mut seen, n, order::lands(row, n, *x));
        let (x, mut now) = (*x, chosen);
        order::among(&mut now, &seen);
        let other = std::mem::replace(order, now) != now;
        let glass = self.glasses()[part as usize];
        if starts {
            glass.raise()?;
        }
        glass.carry(x)?;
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
            Held::Part { order, .. } => {
                self.chosen.order = order;
                self.lay()?;
                Dropped::Part(order)
            }
            Held::Nothing => Dropped::Nothing,
        }))
    }

    /// The bar is about to show the apps in `now`, and those it shows were in `homes`. If they are the same in other places,
    /// each tile goes to its new one, with its mark, and nothing is painted.
    pub(super) fn reseat(&mut self, now: &[(String, Marks)], homes: &[Home]) -> Result<()> {
        let from: Option<Vec<usize>> = now.iter().map(|(app, _)| self.shown.iter().position(|s| s.0 == *app)).collect();
        let moved = |from: &Vec<usize>| from.iter().enumerate().any(|(i, n)| homes[*n] != self.home(i));
        let Some(from) = from.filter(|from| from.len() == self.shown.len() && moved(from)) else { return Ok(()) };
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
        for (i, tile) in self.tiles.iter().enumerate() {
            if let Some(there) = self.leaves(tile, homes[from[i]], i, Some(i) == carried)? {
                gone.extend(self.reseat_tile(tile, there, self.home(i))?);
            }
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
