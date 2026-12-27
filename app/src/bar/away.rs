//! The bar out of the way: past its edge of the screen, because the user wants it to hide by itself or
//! because a full-screen app has the monitor. One state and one motion for both; what decides is
//! `lumbak_core::hide`, asked at the end of each turn of the loop (`settle`), so whatever opens, closes
//! or changes has nobody to tell.
use super::*;
use lumbak_core::hide::{Hide, Monitor, Reasons};
use lumbak_platform::fullscreen;
use std::time::Instant;

/// How much further than out of sight the pills go: the liquid look's shadow reaches past them.
const SHADOW: f32 = 32.0;
/// How deep the line is that the pointer calls a hidden bar with, in px of the screen.
const LINE: i32 = 2;

#[derive(Default)]
pub(super) struct Away {
    hide: Hide,
    auto: bool,
    monitor: Monitor,
    /// The pointer is on the bar's window, where that takes it.
    pub near: bool,
    /// Whether the edge of the screen takes the pointer, as last laid.
    edge: bool,
    /// The window that shows is there. (It goes only when the pills have.)
    up: bool,
    /// It goes and doesn't come back: bars of another look or language, or at another edge, come in its place.
    pub over: bool,
}

impl Bar {
    /// Is anything open that came out of this bar? While there is, the bar stays: whatever comes to
    /// open here says so in this place and nowhere else.
    fn engaged(&self) -> bool {
        self.open.is_some() || self.peek.is_some() || self.gaze.is_some() || self.menu.is_some() || self.start.is_some() || self.docked || self.notice.is_some()
    }

    fn reasons(&self) -> Reasons {
        if self.floats() {
            // (The pointer on the free player, or that it is there, doesn't keep it over a full-screen app.)
            return Reasons { monitor: self.away.monitor, ..Reasons::default() };
        }
        Reasons { auto: self.away.auto, monitor: self.away.monitor, pointer: self.away.near, open: self.engaged() }
    }

    /// The bar has just been made: if it has to be out it is so from the start, and nothing of it is
    /// seen coming and going, over a game least of all.
    pub fn born(&mut self, auto: bool) {
        (self.away.auto, self.away.up) = (auto, true);
        self.check();
        self.away.hide = Hide::new(self.reasons());
        self.away.edge = self.calls();
        if self.out() {
            self.away.up = false;
            self.screen.show(false);
            self.screen.listen(self.away.edge);
        }
    }

    /// The user wants it to hide by itself, or not.
    pub fn hides(&mut self, auto: bool) {
        self.away.auto = auto;
    }

    /// Look again at who has the monitor.
    pub fn check(&mut self) {
        self.away.monitor = fullscreen::monitor(self.screen.rect);
    }

    /// A full-screen app has the monitor: nothing comes out of the bar by itself.
    pub fn taken(&self) -> bool {
        self.away.monitor == Monitor::Taken
    }

    /// Out of the way, or on its way there.
    pub fn out(&self) -> bool {
        self.away.hide.out() || self.away.over
    }

    /// Whether the pointer at the edge of the screen has a say.
    fn calls(&self) -> bool {
        self.away.auto && !(self.out() && self.away.monitor == Monitor::Taken)
    }

    /// Go out of the way or come back, if things as they are say so. When to ask again if nothing
    /// happens meanwhile.
    pub fn settle(&mut self, now: Instant) -> Result<Option<Instant>> {
        let why = self.reasons();
        let turned = self.away.hide.look(why, now);
        let (out, edge) = (self.out(), self.calls());
        // Shown first, then they come in. (A window looked at whole shows with the bar out, too.)
        if (!out || self.gazing()) && !self.away.up {
            self.away.up = true;
            self.screen.show(true);
        }
        if turned || edge != self.away.edge {
            self.away.edge = edge;
            self.screen.listen(!out || edge);
            self.lay()?;
        }
        if turned && out {
            self.bin(()); // `tidy`, once they have left
        }
        Ok(self.away.hide.due(why))
    }

    /// What left has gone. With the bar out, so has the need of a window over whoever is there: it
    /// costs nothing then, and a game has the screen to itself.
    pub(super) fn withdraw(&mut self) {
        if self.away.up && self.out() && !self.gazing() {
            self.away.up = false;
            self.screen.show(false);
        }
    }

    /// How much further towards the edge than their place the pills are.
    pub(super) fn sunk(&self) -> f32 {
        if self.out() { self.px(self.lift + self.high() + SHADOW) } else { 0.0 }
    }

    /// How deep the strip is that maximised windows must leave free, in px of the screen. A bar that
    /// hides by itself has none: they reach the edge.
    pub fn thickness(&self) -> i32 {
        if self.away.auto { 0 } else { self.px(self.lift + self.high() + self.margin()) as i32 }
    }

    /// Hiding by itself, what takes the pointer besides the pills (`row`, in their place): the line at
    /// the edge of the screen and, with the bar in, the ground from the pills to it, so that it doesn't
    /// go from under a pointer that has just called it.
    pub(super) fn edge(&self, row: &Row) -> [RECT; 2] {
        if !self.away.edge {
            return [RECT::default(); 2];
        }
        // (Worked out for the bottom edge, as `shapes`, and turned to the bar's.)
        let (row, high) = (row.map(|s| self.screen.lay(s)), self.screen.deep() as i32);
        let turned = |r: RECT| {
            let s = self.screen.turn(Shape { x: r.left as f32, y: r.top as f32, w: (r.right - r.left) as f32, h: (r.bottom - r.top) as f32, r: 0.0 });
            RECT { left: s.x as i32, top: s.y as i32, right: (s.x + s.w) as i32, bottom: (s.y + s.h) as i32 }
        };
        // As far under the pills as the edge is when the bar is the taskbar: a trial that floats
        // higher (`--lift`) has its line there too, off whatever taskbar is at the real one.
        let bottom = high - self.px(self.lift - self.margin()) as i32;
        let line = RECT { left: 0, top: bottom - LINE, right: self.screen.long() as i32, bottom };
        if self.out() {
            return [turned(line), RECT::default()];
        }
        // (A widget's pill is no part of the row while it waits under the edge.)
        let ends = row.iter().filter(|s| s.y < bottom as f32).fold((f32::MAX, 0.0f32), |(left, right), s| (left.min(s.x), right.max(s.x + s.w)));
        [turned(line), turned(RECT { left: ends.0 as i32, top: row[2].y as i32, right: ends.1 as i32, bottom })]
    }
}
