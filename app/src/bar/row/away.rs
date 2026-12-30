//! The bar out of the way: past its edge of the screen, because the user wants it to hide by itself or
//! because a full-screen app has the monitor. One state and one motion for both; what decides is
//! `lumbak_core::hide`, asked at the end of each turn of the loop (`settle`), so whatever opens, closes
//! or changes has nobody to tell.
use crate::bar::*;
use lumbak_core::hide::{Hide, Monitor, Reasons};
use lumbak_platform::fullscreen;
use std::time::Instant;
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

/// How much further than out of sight the pills go: the liquid look's shadow reaches past them.
const SHADOW: f32 = 32.0;
/// How often the window in front is looked at, for the bar that hides only from under a window: nothing says that one moves but at
/// the cost of hearing of all that moves on the screen, the pointer first.
// ponytail: another than the one in front that moves by itself is seen when anything else happens.
const LOOK: std::time::Duration = std::time::Duration::from_millis(200);
/// How deep the line is that the pointer calls a hidden bar with, in px of the screen.
const LINE: i32 = 2;

#[derive(Default)]
pub(in crate::bar) struct Away {
    hide: Hide,
    auto: bool,
    /// And that only while a window is over its place: whether one is, and the window in front as it was when last looked at.
    only: bool,
    covered: bool,
    front: Option<(isize, windows::Win32::Foundation::RECT)>,
    monitor: Monitor,
    /// The pointer is on the bar's window, where that takes it.
    pub near: bool,
    /// Whether the edge of the screen takes the pointer, as last laid; and whether a card that is there by itself does.
    edge: bool,
    card: bool,
    /// The notification's card came over a full-screen app: it stands by itself at the middle of the edge, over the bar's
    /// place, until it goes. There the bar comes in under it, and it doesn't move from under the pointer that called it.
    pub alone: bool,
    /// How big the one was that is on its way back past the edge, whose glass is the pill's.
    parting: Option<(f32, f32)>,
    /// Where the pointer was when it came: while it hasn't moved from there, nobody has put it on the card.
    still: Option<(f32, f32)>,
    /// The notification whose card was read there and left: nobody has been told yet.
    read: Option<u32>,
    /// A trial's: who has the monitor, in place of whoever has it.
    made_up: Option<Monitor>,
    /// Windows 8.1's Start has all of the screen, and the pointer has called the bar, or was on it as that opened.
    called: bool,
    /// The window that shows is there. (It goes only when the pills have.)
    up: bool,
    /// It goes and doesn't come back: bars of another look or language, or at another edge, come in its place.
    pub over: bool,
}

impl Bar {
    /// Is anything open that came out of this bar? While there is, the bar stays: whatever comes to
    /// open here says so in this place and nowhere else.
    fn engaged(&self) -> bool {
        self.open.is_some() || self.peek.is_some() || self.gaze.is_some() || self.menu.is_some() || self.start.is_some() || self.docked || self.carrying() || self.answering()
    }

    fn reasons(&self) -> Reasons {
        if self.floats() {
            // (The pointer on the free player, or that it is there, doesn't keep it over a full-screen app.)
            return Reasons { monitor: self.away.monitor, ..Reasons::default() };
        }
        Reasons { auto: self.away.auto && (!self.away.only || self.away.covered), monitor: self.away.monitor, pointer: self.away.near && self.away.still.is_none(), open: self.engaged(), notice: self.noticed() }
    }

    /// The bar has just been made: if it has to be out it is so from the start, and nothing of it is
    /// seen coming and going, over a game least of all.
    pub fn born(&mut self, auto: bool, only: bool) {
        (self.away.auto, self.away.only, self.away.up) = (auto, only, true);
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
    pub fn hides(&mut self, auto: bool, only: bool) {
        // (What is hooked stays: there is no pill of it to call it back by.)
        (self.away.auto, self.away.only) = (auto && !self.is_tab(), only);
        self.look_over();
    }

    /// Look again at whether a window is over the place of the bar.
    fn look_over(&mut self) {
        if self.away.auto && self.away.only {
            self.away.front = Some(fullscreen::front());
            self.away.covered = !cfg!(test) && fullscreen::covered(self.stead());
        }
    }

    /// The place the bar has when it is in, in px of all the screens.
    fn stead(&self) -> windows::Win32::Foundation::RECT {
        // (From pill to pill: a window at a corner of the screen isn't over those in the middle.)
        let (start, end) = if self.flat() || self.is_menu() {
            (0.0, self.screen.long())
        } else {
            self.shapes().map(|s| self.screen.lay(s)).iter().filter(|s| s.w > 0.0 && s.h > 0.0).fold((f32::MAX, 0.0f32), |(start, end), s| (start.min(s.x), end.max(s.x + s.w)))
        };
        let (high, foot) = (self.px(self.high()), self.screen.deep() - self.px(self.lift));
        let at = self.screen.turn(Shape { x: start, y: foot - high, w: (end - start).max(0.0), h: high, r: 0.0 });
        let (left, top) = (self.screen.rect.left + at.x as i32, self.screen.rect.top + at.y as i32);
        windows::Win32::Foundation::RECT { left, top, right: left + at.w as i32, bottom: top + at.h as i32 }
    }

    /// Look again at who has the monitor.
    pub fn check(&mut self) {
        self.away.monitor = self.away.made_up.unwrap_or_else(|| if cfg!(test) { Monitor::Free } else { fullscreen::monitor(self.screen.rect) });
        self.look_over();
    }

    /// For trials and tests: a full-screen app that isn't there has the monitor, or lets go of it.
    pub fn pretend_taken(&mut self, on: bool) {
        self.away.made_up = Some(if on { Monitor::Taken } else { Monitor::Free });
        self.check();
    }

    /// A full-screen app has the monitor: nothing comes out of the bar by itself, but the card of a notification.
    pub fn taken(&self) -> bool {
        self.away.monitor == Monitor::Taken
    }

    /// Out of the way, or on its way there.
    pub fn out(&self) -> bool {
        self.away.hide.out() || self.away.over
    }

    /// Start has the bar's place too, as Windows 8.1's does: it is past the edge until the pointer gets there.
    fn covered(&self) -> bool {
        self.start_covers() && !self.away.called
    }

    /// Start, which has all of the screen, is about to open: the bar stays while the pointer is still on it.
    pub(in crate::bar) fn start_comes(&mut self) {
        self.away.called = self.away.near;
    }

    /// Whether that point is the bar's, with Start all over the screen.
    pub(in crate::bar) fn over_start(&self, at: (f32, f32)) -> bool {
        self.away.called && self.screen.point(at).1 >= self.screen.deep() - self.px(self.lift + self.high())
    }

    /// The pointer is there, or gone. True: the bar has to come over Start for it, or leave.
    pub(in crate::bar) fn nears(&mut self, at: Option<(f32, f32)>) -> bool {
        let line = if self.away.called { self.px(self.lift + self.high()) } else { LINE as f32 };
        let called = self.start_covers() && (self.menu.is_some() && self.away.called || at.is_some_and(|at| self.screen.point(at).1 >= self.screen.deep() - line));
        let turns = std::mem::replace(&mut self.away.called, called) != called && self.start_covers();
        self.away.near = at.is_some();
        if at != self.away.still {
            self.away.still = None;
        }
        turns
    }

    /// The card is being read over a full-screen app: the pointer is on it, or on the bar that came with it.
    pub(in crate::bar) fn visited(&self) -> bool {
        self.away.hide.visited()
    }

    /// The pointer is where it was when the card came to it.
    pub(in crate::bar) fn unmoved(&self) -> bool {
        self.away.still.is_some()
    }

    /// The card of that one was read over a full-screen app, and has been left. Said once.
    pub fn read(&mut self) -> Option<u32> {
        self.away.read.take()
    }

    /// The card is there and the bar isn't.
    pub(in crate::bar) fn only_card(&self) -> bool {
        self.noticed() && self.out() && !self.away.over
    }

    /// The pill's glass isn't in the row: it is a card by itself, or was until a moment ago.
    pub(in crate::bar) fn unrowed(&self) -> bool {
        !self.apart() && (self.away.alone || self.parting())
    }

    /// The pill's glass is still that of a card on its way past the edge.
    pub(in crate::bar) fn parting(&self) -> bool {
        self.away.parting.is_some() && self.open.is_none()
    }

    /// Where a card that is by itself is, or the one that has just gone, with the bar's pills in `row`.
    pub(in crate::bar) fn lone(&self, row: &Row) -> Option<Shape> {
        let size = if self.away.alone { self.notice_size() } else { self.away.parting }?;
        if let Some(at) = self.tab_panel(Part::Pill, self.pair(size)) {
            return Some(if self.away.alone && !self.away.over { at } else { self.past(at) });
        }
        let foot = self.screen.lay(row[Part::Apps as usize]).y - self.sunk() - self.above();
        let at = Shape { r: self.corner(self.px(28.0)), ..self.on_foot(foot, if self.is_menu() { f32::MAX } else { self.screen.long() / 2.0 }, size, self.above()) };
        Some(if self.away.alone && !self.away.over { at } else { self.past(at) })
    }

    /// The same box past the edge of the screen, its shadow too.
    pub(in crate::bar) fn past(&self, at: Shape) -> Shape {
        self.screen.turn(Shape { y: self.screen.deep() + self.px(SHADOW), ..self.screen.lay(at) })
    }

    /// The card that has just been made comes by itself: from past the edge, if the pill it is isn't to be seen anywhere yet.
    pub(in crate::bar) fn come_alone(&mut self) -> Result<()> {
        let mut at = POINT::default();
        let known = unsafe { GetCursorPos(&mut at) }.is_ok();
        let from = self.screen.rect;
        self.away.still = known.then_some(((at.x - from.left) as f32, (at.y - from.top) as f32));
        (self.away.alone, self.away.parting) = (true, None);
        match (self.notice_at(), self.notice_glass()) {
            // (In a flat look it comes from the side: `notice.rs`.)
            _ if self.flat() => Ok(()),
            (Some(at), Some(own)) => own.be(self.past(at)),
            (Some(at), None) if !self.away.up => self.pill.be(self.past(at)),
            _ => Ok(()),
        }
    }

    /// A card that is by itself goes back past the edge, as big as that. (Its pill is one again once it can't be seen.)
    pub(in crate::bar) fn part_alone(&mut self, size: (f32, f32)) {
        self.away.parting = Some(size);
    }

    /// The pill's glass is the pill's again.
    fn rejoin(&mut self) -> Result<()> {
        if self.away.parting.take().is_none() {
            return Ok(());
        }
        self.fade_parted()?;
        if !self.unfaced() {
            arrive(self.faces[0].visual())?;
        }
        self.lay()?;
        self.stage()
    }

    /// Whether the pointer at the edge of the screen has a say.
    fn calls(&self) -> bool {
        self.away.auto && !(self.out() && self.away.monitor == Monitor::Taken)
    }

    /// Go out of the way or come back, if things as they are say so. When to ask again if nothing
    /// happens meanwhile.
    pub fn settle(&mut self, now: Instant) -> Result<Option<Instant>> {
        let watches = self.away.auto && self.away.only && !cfg!(test);
        if watches && self.away.front != Some(fullscreen::front()) {
            self.look_over();
        }
        let (why, visited) = (self.reasons(), self.visited());
        let turned = self.away.hide.look(why, now);
        let (out, edge, card) = (self.out(), self.calls(), self.only_card());
        if turned && !out {
            self.rejoin()?;
        }
        if turned && card {
            // (The one the bar goes from under stays; the one that was read goes with it.)
            self.away.alone = true;
            self.away.read = if visited { self.read_through() } else { None };
        }
        // Shown first, then they come in. (A window looked at whole shows with the bar out, too, and a card by itself.)
        if (!out || card || self.gazing()) && !self.away.up {
            self.away.up = true;
            self.screen.show(true);
        }
        if turned || (edge, card) != (self.away.edge, self.away.card) {
            (self.away.edge, self.away.card) = (edge, card);
            self.screen.listen(!out || edge || card);
            self.lay()?;
        }
        if turned && out {
            self.bin(()); // `tidy`, once they have left
        }
        Ok(self.away.hide.due(why).into_iter().chain(watches.then(|| now + LOOK)).min())
    }

    /// What left has gone. With the bar out, so has the need of a window over whoever is there: it
    /// costs nothing then, and a game has the screen to itself.
    pub(in crate::bar) fn withdraw(&mut self) {
        if self.away.up && self.out() && !self.gazing() && !self.only_card() {
            self.away.up = false;
            self.screen.show(false);
        }
        _ = self.rejoin();
    }

    /// How much further towards the edge than their place the pills are.
    pub(in crate::bar) fn sunk(&self) -> f32 {
        if self.out() || self.covered() { self.px(self.lift + self.high() + SHADOW) } else { 0.0 }
    }

    /// How deep the strip is that maximised windows must leave free, in px of the screen. A bar that
    /// hides by itself has none: they reach the edge.
    pub fn thickness(&self) -> i32 {
        if self.away.auto { 0 } else { self.px(self.lift + self.high() + self.margin()) as i32 }
    }

    /// The strip the pills are on, if they are apart from each other and no window goes there.
    fn strip(&self) -> Shape {
        if self.flat() || self.tab_edge().is_some_and(|(_, whole)| !whole) || self.away.auto || self.out() {
            return Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 };
        }
        let y = self.screen.deep() - self.px(self.lift + self.high() + self.margin());
        self.screen.turn(Shape { x: 0.0, y, w: self.screen.long(), h: self.px(self.high() + 2.0 * self.margin()), r: 0.0 })
    }

    /// Nothing of the bar's is there but the air between its pills.
    pub fn in_air(&self, x: f32, y: f32) -> bool {
        let on = |s: &Shape| x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h;
        on(&self.strip()) && self.beneath(x, y).is_none() && !self.on_menu(x, y) && !self.shapes().iter().any(on)
    }

    /// What takes the pointer besides the pills (`row`, in their place). Hiding by itself, the line at
    /// the edge of the screen and, with the bar in, the ground from the pills to it, so that it doesn't
    /// go from under a pointer that has just called it. Else, with the strip its own, the air between the pills: a right click
    /// there is on the taskbar, and not on the desktop.
    pub(in crate::bar) fn edge(&self, row: &Row) -> [RECT; 2] {
        // (Worked out for the bottom edge, as `shapes`, and turned to the bar's.)
        let (row, high) = (row.map(|s| self.screen.lay(s)), self.screen.deep() as i32);
        let turned = |r: RECT| {
            let s = self.screen.turn(Shape { x: r.left as f32, y: r.top as f32, w: (r.right - r.left) as f32, h: (r.bottom - r.top) as f32, r: 0.0 });
            RECT { left: s.x as i32, top: s.y as i32, right: (s.x + s.w) as i32, bottom: (s.y + s.h) as i32 }
        };
        if !self.away.edge {
            let air = self.strip();
            return [RECT { left: air.x as i32, top: air.y as i32, right: (air.x + air.w) as i32, bottom: (air.y + air.h) as i32 }, RECT::default()];
        }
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

#[cfg(test)]
mod tests {
    use crate::bar::seen::{SIZE, Seen};
    use super::*;
    use crate::bar::Notice;
    use lumbak_core::pill::{Notification, Track};
    use lumbak_core::settings::{Look, Settings};
    use lumbak_core::toast::{Button, Extra, Go, Tone};

    const CASES: [(Look, Edge, f32); 8] = [
        (Look::Islands, Edge::Bottom, 1.0),
        (Look::Islands, Edge::Top, 1.25),
        (Look::Islands, Edge::Left, 1.0),
        (Look::Islands, Edge::Right, 1.5),
        (Look::Base, Edge::Bottom, 1.25),
        (Look::Base, Edge::Top, 1.0),
        (Look::Base, Edge::Left, 1.0),
        (Look::Base, Edge::Right, 1.0),
    ];

    /// A bar with a song, on a monitor a full-screen app has: out of the way, its window gone.
    fn taken(look: Look, position: Edge, scale: f32) -> Result<Seen> {
        let mut t = Seen::with(Settings { look, position, ..Settings::default() }, scale)?;
        t.bar.say(&Face::Media(Track { title: "A made-up song".into(), artist: "Nobody".into(), app: Seen::app(1), playing: true }), &mut t.icons, None)?;
        t.bar.pretend_taken(true);
        later(&mut t)?;
        t.bar.tidy();
        assert!(t.bar.out() && !t.bar.away.up);
        Ok(t)
    }

    /// So long after that whatever waits to turn has.
    fn later(t: &mut Seen) -> Result<()> {
        let now = Instant::now();
        t.bar.settle(now)?;
        t.bar.settle(now + std::time::Duration::from_secs(1)).map(|_| ())
    }

    fn comes(t: &mut Seen, id: u32, call: bool) -> Result<()> {
        let note = Notification { id, title: "Somebody".into(), text: "Something they say, on a made-up card".into(), sender: Seen::app(2), call, code: None };
        let extra = Extra { buttons: vec![Button { label: "Open it".into(), go: Go::App("made up".into()), tone: Tone::Plain }], ..Extra::default() };
        t.bar.notice(&t.painter, Some(&Notice { note: &note, name: "Made-up mail", extra: Some(&extra), more: 0, until: None }), &mut t.icons)
    }

    fn goes(t: &mut Seen) -> Result<()> {
        t.bar.notice(&t.painter, None, &mut t.icons)
    }

    /// (A point by a side of it, where nothing of the bar is told apart from the card by accident.)
    fn on(at: Shape) -> (f32, f32) {
        (at.x + 5.0, at.y + at.h / 2.0)
    }

    fn whole(at: Shape) -> bool {
        at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= SIZE.0 as f32 && at.y + at.h <= SIZE.1 as f32
    }

    fn apart(a: Shape, b: Shape) -> bool {
        a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y
    }

    /// Between the pills it is the taskbar all the same, as deep as the strip no window goes to; hiding by itself, or in the looks of
    /// Windows, there is no such air.
    #[test]
    fn the_air_between_the_pills_is_the_taskbars() -> Result<()> {
        for (look, position, scale) in CASES {
            let mut t = Seen::with(Settings { look, position, ..Settings::default() }, scale)?;
            let air = t.bar.strip();
            assert_eq!(t.bar.pair((air.w, air.h)), (t.bar.screen.long(), t.bar.thickness() as f32), "{look:?} {position:?}");
            // (Its corner is, and no pill nor what is on one.)
            assert!(t.bar.in_air(air.x + 1.0, air.y + 1.0));
            let row = t.bar.shapes();
            assert!(row.iter().filter(|s| s.w > 0.0).all(|s| !t.bar.in_air(s.x + s.w / 2.0, s.y + s.h / 2.0)));
            t.bar.hides(true, false);
            assert!(!t.bar.in_air(air.x + 1.0, air.y + 1.0));
        }
        Ok(())
    }

    /// Hiding only from under a window, it is in until one is over its place, and comes back when none is.
    #[test]
    fn it_can_hide_only_from_under_a_window() -> Result<()> {
        for (look, position, scale) in CASES {
            let mut t = Seen::with(Settings { look, position, ..Settings::default() }, scale)?;
            t.bar.hides(true, true);
            later(&mut t)?;
            assert!(!t.bar.out() && t.bar.thickness() == 0);
            let ground = t.bar.stead();
            assert!(t.bar.shapes().iter().filter(|s| s.x >= 0.0 && s.y >= 0.0 && s.x + s.w <= t.bar.screen.size().0 && s.y + s.h <= t.bar.screen.size().1).all(|s| s.x as i32 >= ground.left && s.y as i32 >= ground.top && (s.x + s.w) as i32 <= ground.right + 1 && (s.y + s.h) as i32 <= ground.bottom + 1), "{look:?} {position:?} {ground:?}");
            t.bar.away.covered = true;
            later(&mut t)?;
            // (Those that aren't there wait under the edge. Where it goes back to is the same while it is out.)
            assert!(t.bar.out() && t.bar.stead() == ground, "{look:?} {position:?}");
            t.bar.away.covered = false;
            later(&mut t)?;
            assert!(!t.bar.out());
        }
        Ok(())
    }

    /// Over a full-screen app only the card is there, in the middle of the edge; nothing else is on the screen or takes the
    /// pointer, not even that edge; and once it has gone the bar's window has too.
    #[test]
    fn over_a_full_screen_app_the_card_is_alone() -> Result<()> {
        for (look, edge, scale) in CASES {
            let mut t = taken(look, edge, scale)?;
            comes(&mut t, 1, false)?;
            later(&mut t)?;
            let at = t.bar.notice_at().unwrap();
            let (from, long) = t.bar.run(at);
            assert!(t.bar.out() && t.bar.away.up && whole(at), "{look:?} {edge:?} {at:?}");
            assert!((from + long / 2.0 - t.bar.screen.long() / 2.0).abs() <= 1.0, "{look:?} {edge:?} {at:?}");
            let pill = Part::Pill as usize;
            for (n, other) in t.bar.shapes().into_iter().enumerate().filter(|(n, _)| *n != pill || look == Look::Base) {
                assert!(t.bar.screen.lay(other).y >= t.bar.screen.deep(), "{look:?} {edge:?}: {n} is seen");
            }
            let foot = t.bar.screen.turn(Shape { x: t.bar.screen.long() / 2.0, y: t.bar.screen.deep() - 1.0, w: 1.0, h: 1.0, r: 0.0 });
            assert!(t.bar.beneath(foot.x, foot.y).is_none() && t.bar.beneath(on(at).0, on(at).1) == Some(Hit::Home(Spot::Note(1))));
            goes(&mut t)?;
            let glass = if look == Look::Base { t.bar.past(at) } else { t.bar.pill.to() };
            assert!(t.bar.screen.lay(glass).y >= t.bar.screen.deep() && t.bar.run(glass) == (from, long), "{look:?} {edge:?}: straight back");
            t.bar.tidy();
            assert!(!t.bar.away.up && !t.bar.unrowed());
        }
        Ok(())
    }

    /// The compositor's own picture: it is there as big as it is said to be, and nothing else is.
    #[test]
    fn the_card_is_seen_whole_and_nothing_else() -> Result<()> {
        for look in [Look::Islands, Look::Base] {
            let mut t = taken(look, Edge::Bottom, 1.0)?;
            let before = t.seen(&format!("full-{look:?}-none"))?;
            comes(&mut t, 1, false)?;
            later(&mut t)?;
            let (at, now) = (t.bar.notice_at().unwrap(), t.seen(&format!("full-{look:?}-card"))?);
            let other = |x: f32, y: f32| before.at(x as i32, y as i32) != now.at(x as i32, y as i32);
            for (x, y) in [(6.0, at.h / 2.0), (at.w - 6.0, at.h / 2.0), (at.w / 2.0, 3.0), (at.w / 2.0, at.h - 3.0)] {
                assert!(other(at.x + x, at.y + y), "{look:?}: the card isn't there at {x}, {y}");
            }
            assert!((0..SIZE.0).all(|x| !other(x as f32, SIZE.1 as f32 - 8.0)), "{look:?}: something is where the bar was");
        }
        Ok(())
    }

    /// The pointer on it brings the bar beside it, and it doesn't move a px; as the pointer leaves both go, and it is said
    /// that this one was read. Not of a call, which stays.
    #[test]
    fn the_pointer_on_it_brings_the_bar_and_it_stays_where_it_is() -> Result<()> {
        for (look, edge, scale) in CASES {
            for call in [false, true] {
                let mut t = taken(look, edge, scale)?;
                comes(&mut t, 1, call)?;
                later(&mut t)?;
                let at = t.bar.notice_at().unwrap();
                t.bar.point(Some(on(at)))?;
                later(&mut t)?;
                assert!(!t.bar.out() && t.bar.on_notice() && t.bar.notice_at() == Some(at), "{look:?} {edge:?}");
                let bar = if look == Look::Base { t.bar.ground() } else { t.bar.shapes()[Part::Apps as usize] };
                assert!(whole(t.bar.shapes()[Part::Apps as usize]) && apart(bar, at), "{look:?} {edge:?}");
                // On the bar, it is still being read.
                t.bar.point(Some(t.bar.tile(1)))?;
                later(&mut t)?;
                assert!(!t.bar.out() && t.bar.on_notice() && t.bar.read().is_none());
                t.bar.point(None)?;
                later(&mut t)?;
                assert!(t.bar.out() && !t.bar.on_notice() && t.bar.notice_at() == Some(at));
                assert_eq!(t.bar.read(), (!call).then_some(1));
                assert_eq!(t.bar.read(), None);
            }
        }
        Ok(())
    }

    /// Put away with the bar there, it closes into the pill, in its place in the row.
    #[test]
    fn put_away_with_the_bar_there_it_closes_into_the_pill() -> Result<()> {
        for (look, edge, scale) in CASES {
            let mut t = taken(look, edge, scale)?;
            comes(&mut t, 1, false)?;
            later(&mut t)?;
            t.bar.point(Some(on(t.bar.notice_at().unwrap())))?;
            later(&mut t)?;
            goes(&mut t)?;
            let pill = t.bar.shapes()[Part::Pill as usize];
            assert!(!t.bar.unrowed() && whole(pill) && t.bar.pill.to() == pill, "{look:?} {edge:?}");
        }
        Ok(())
    }

    /// An app that takes the monitor from under a card leaves it there, in the middle; and one that lets go of it brings the
    /// bar back under it.
    #[test]
    fn a_card_outlives_the_bar_it_came_on() -> Result<()> {
        let mut t = Seen::with(Settings { look: Look::Islands, ..Settings::default() }, 1.0)?;
        t.bar.pretend_taken(false);
        comes(&mut t, 1, false)?;
        later(&mut t)?;
        assert!(!t.bar.out() && !t.bar.unrowed());
        t.bar.pretend_taken(true);
        later(&mut t)?;
        let at = t.bar.notice_at().unwrap();
        assert!(t.bar.out() && whole(at) && at.x + at.w / 2.0 == SIZE.0 as f32 / 2.0 && t.bar.read().is_none());
        t.bar.pretend_taken(false);
        later(&mut t)?;
        assert!(!t.bar.out() && t.bar.notice_at() == Some(at));
        Ok(())
    }

    /// Nobody has put the pointer on a card that came to where it was.
    #[test]
    fn a_pointer_at_rest_calls_nothing() -> Result<()> {
        let mut t = taken(Look::Islands, Edge::Bottom, 1.0)?;
        comes(&mut t, 1, false)?;
        let (x, y) = on(t.bar.notice_at().unwrap());
        t.bar.away.still = Some((x, y));
        t.bar.point(Some((x, y)))?;
        later(&mut t)?;
        assert!(t.bar.out() && !t.bar.on_notice());
        t.bar.point(Some((x + 1.0, y)))?;
        later(&mut t)?;
        assert!(!t.bar.out() && t.bar.on_notice());
        Ok(())
    }

    #[test]
    fn turned_off_none_comes_over_a_full_screen_app() -> Result<()> {
        let mut t = taken(Look::Islands, Edge::Bottom, 1.0)?;
        t.bar.set(&Settings { notices_full_screen: false, ..t.bar.chosen().clone() })?;
        comes(&mut t, 1, false)?;
        assert!(!t.bar.noticed() && t.bar.told(true));
        Ok(())
    }

    /// For somebody to look at (`LUMBAK_SHOTS`): how it comes, how the bar comes with it, and how both go.
    #[test]
    fn how_it_all_moves() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        for (look, edge, scale) in [CASES[0], CASES[1], CASES[2], CASES[4]] {
            let mut t = taken(look, edge, scale)?;
            let keep = |t: &Seen, name: &str| -> Result<()> {
                for (n, shot) in lumbak_compose::shots(&t.painter, &[&t.bar.screen], &[30, 90, 160, 260, 800])?.iter().enumerate() {
                    shot.keep(&format!("full-{look:?}-{edge:?}-{name}-{n}").to_lowercase())?;
                }
                Ok(())
            };
            comes(&mut t, 1, false)?;
            later(&mut t)?;
            keep(&t, "1-comes")?;
            t.bar.point(Some(on(t.bar.notice_at().unwrap())))?;
            later(&mut t)?;
            keep(&t, "2-bar")?;
            t.bar.point(None)?;
            later(&mut t)?;
            goes(&mut t)?;
            keep(&t, "3-goes")?;
            t.bar.tidy();
            comes(&mut t, 2, false)?;
            later(&mut t)?;
            t.bar.point(Some(on(t.bar.notice_at().unwrap())))?;
            later(&mut t)?;
            std::thread::sleep(std::time::Duration::from_millis(600));
            goes(&mut t)?;
            keep(&t, "4-into-the-pill")?;
        }
        Ok(())
    }
}