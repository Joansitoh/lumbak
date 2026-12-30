//! A widget that the user took off the bar and hooked to another edge of the screen: a tab stuck to it, flat on that side and round on
//! the other, over whatever is there. No strip of the screen is kept for it.
//!
//! What holds it is a bar of its own that has nothing else ([`Tab`]), at that edge and on a pair of windows of its own: so what is on it,
//! its panel, its menu and going out of the way of a full-screen app are those of any bar. Which there are is `crate::hooks`'.
//!
//! The bar it came from keeps its pill, told and out of sight right under the tab, and it is that one that is in the hand from the
//! moment it leaves the row, or the tab is pulled ([`Free`]): the edges show where it can go, and it goes to the nearest one, on a
//! line of its grid (`lumbak_core::hook`), or back to the row if that is nearer. In the row it is dragged as ever (`arrange.rs`).
use super::arrange::Hand;
use super::*;
use lumbak_compose::Swing;
use lumbak_core::hook::{self, Hook};
use lumbak_core::settings::{Look as Style, Settings};

/// How far from its row a pill in the hand leaves it, and how near it goes back into it.
const LEAVES: f32 = 52.0;
const BACK: f32 = 30.0;
/// How long it takes to come to the pointer once it has left, before it goes with it at once; and how fast.
const CATCHES: Duration = Duration::from_millis(200);
const CATCH: f32 = 0.018;
/// 1/ω of the way between the hand and the edge: the pill that goes and the tab that comes make it as one.
const HOOKS: f32 = 1.0 / 32.0;
/// The dots of the grid: how big, how deep the strip is that they are on, and how far from the edge that is.
const DOT: f32 = 3.0;
const RAIL: f32 = 8.0;
const IN: f32 = 5.0;
/// How much is seen of the grid of the edges it wouldn't go to.
const OTHER: f32 = 0.35;

/// Of a bar that is one hooked part of another.
struct Tab {
    hook: Hook,
    /// What it leaves free at the two ends of its edge: the bar is at one of them, maybe.
    keep: (f32, f32),
    /// It hasn't been told to come yet.
    fresh: bool,
}

/// What shows where the thing in the hand can hook.
struct Marks {
    rails: Vec<(Edge, Surface)>,
    lit: Option<Edge>,
    ghost: Plate,
}

#[derive(Default)]
pub(super) struct Hooks {
    tab: Option<Tab>,
    /// Of a whole bar: which parts are hooked elsewhere, their pills out of sight; and where the last that went was on the screen.
    off: [bool; Part::ALL.len()],
    from: Option<(Part, Shape)>,
    marks: Option<Marks>,
    /// On one bar a pill has no glass of its own: this is under the one in the hand.
    shell: Option<Glass>,
}

/// The pill in the hand is off its row.
pub(super) struct Free {
    /// Where it is, with the pointer; and since when it is off.
    pub at: Shape,
    since: Instant,
    /// Where it would hook, let go now. None: back in the row.
    pub aim: Option<Hook>,
}

fn widget_of(part: Part) -> Option<Widget> {
    Widget::ALL.into_iter().map(|w| w.0).find(|w| w.part() == part)
}

/// The options of a bar that has only that one.
fn own(chosen: &Settings, hook: Hook) -> Settings {
    let widgets = chosen.widgets.iter().copied().filter(|w| w.part() == hook.part).collect();
    Settings { look: Style::Islands, position: hook.edge, hide_automatically: false, widgets, hooks: Vec::new(), order: Part::FIRST, order_cuts: None, clock_in_status: false, ..chosen.clone() }
}

impl Bar {
    /// A bar with only that part of `on`, out of sight until it is told what it says and to [come](Bar::comes).
    pub fn hook(engine: &Engine, painter: &Painter, sound: &Sound, on: &Bar, hook: Hook) -> Result<Bar> {
        let mut screen = on.screen.another(engine)?;
        (screen.edge, screen.id) = (hook.edge, on.screen.id.clone());
        let mut bar = Bar::new(engine, painter, sound, screen, on.lift, &own(&on.chosen, hook))?;
        bar.lift = 0.0;
        bar.hooks.tab = Some(Tab { hook, keep: on.keeps(hook.edge), fresh: true });
        for (glass, (part, _)) in bar.glasses().into_iter().zip(Part::ALL) {
            if part != hook.part {
                glass.hide()?;
            }
        }
        if let Some(widget) = widget_of(hook.part) {
            bar.widgets[widget as usize].glass.hook()?;
        }
        bar.set(&on.chosen)?;
        bar.look(on.look)?;
        Ok(bar)
    }

    /// What a tab at that edge leaves free at its ends: some air, or this bar.
    fn keeps(&self, edge: Edge) -> (f32, f32) {
        let (air, bar) = (self.px(GAP), self.px(self.lift + self.high() + self.margin()) + self.px(GAP));
        match (edge.stands(), self.screen.edge) {
            (true, Edge::Top) | (false, Edge::Left) => (bar, air),
            (true, Edge::Bottom) | (false, Edge::Right) => (air, bar),
            _ => (air, air),
        }
    }

    /// It is one hooked part of another bar.
    pub fn is_tab(&self) -> bool {
        self.hooks.tab.is_some()
    }

    /// Which, and where.
    pub fn tab(&self) -> Option<Hook> {
        self.hooks.tab.as_ref().map(|tab| tab.hook)
    }

    /// Whether, being a tab, it is as those options have it.
    pub(super) fn tab_suits(&self, chosen: &Settings) -> Option<bool> {
        let hook = self.tab()?;
        Some(chosen.hooked(hook.part).is_some_and(|now| now.edge == hook.edge))
    }

    /// The options of a tab, out of everybody's.
    pub(super) fn own_options(&self, chosen: &Settings) -> Option<Settings> {
        self.tab().map(|hook| own(chosen, hook))
    }

    /// The parts of this bar that are to be hooked now, and where. (With one of them in the hand, not that one.)
    pub fn hooks_wanted(&self) -> Vec<Hook> {
        if self.is_tab() || self.away.over {
            return Vec::new();
        }
        let there = |hook: &Hook| self.hooked(hook.part) && widget_of(hook.part).is_some_and(|widget| self.chosen.has(widget));
        self.chosen.hooks.iter().copied().filter(there).collect()
    }

    /// On the same monitor as that one.
    pub fn beside_bar(&self, other: &Bar) -> bool {
        self.screen.rect == other.screen.rect && self.screen.scale == other.screen.scale
    }

    /// It is to go for good.
    pub fn is_over(&self) -> bool {
        self.away.over
    }

    /// That part is hooked elsewhere: it isn't on this bar.
    pub(super) fn hooked(&self, part: Part) -> bool {
        !self.is_tab() && !self.flat() && !self.floats() && self.held_part() != Some(part) && self.chosen.hooked(part).is_some()
    }

    /// It is in the hand, off the row.
    pub(super) fn is_free(&self, part: Part) -> bool {
        self.held_part() == Some(part) && self.off_row().is_some()
    }

    /// It has no place in the row now.
    pub(super) fn is_gone(&self, part: Part) -> bool {
        self.hooked(part) || self.is_free(part)
    }

    pub(super) fn is_off(&self, part: usize) -> bool {
        self.hooks.off[part]
    }

    // ---- The tab

    /// Where a tab is that is so long and so deep: against its edge.
    fn tab_box(&self, tab: &Tab, (along, high): (f32, f32)) -> Shape {
        let (long, deep, (from, to)) = (self.screen.long(), self.screen.deep(), tab.keep);
        let x = (hook::middle(tab.hook.place, long) - along / 2.0).round().clamp(from, (long - to - along).max(from));
        let round = if high > self.px(self.high()) { self.px(28.0) } else { high / 2.0 };
        self.screen.turn(Shape { x, y: deep - high, w: along, h: high, r: self.corner(round) })
    }

    /// `Bar::laid` of one: all the rest is past the edge.
    pub(super) fn tab_row(&self) -> Option<Row> {
        let tab = self.hooks.tab.as_ref()?;
        let mut row = [self.screen.turn(Shape { x: 0.0, y: self.screen.deep() + self.px(8.0), w: 0.0, h: 0.0, r: 0.0 }); Part::ALL.len()];
        let size = widget_of(tab.hook.part).map(|widget| self.widget_size(widget)).filter(|size| size.0 > 0.0);
        if let Some((along, high)) = size {
            let at = self.screen.lay(self.tab_box(tab, (along, high)));
            row[tab.hook.part as usize] = self.screen.turn(Shape { y: at.y + self.sunk(), ..at });
        }
        Some(row)
    }

    /// The panel of one that stands grows out of it and stays against the edge.
    pub(super) fn tab_panel(&self, size: (f32, f32)) -> Option<Shape> {
        self.hooks.tab.as_ref().map(|tab| self.tab_box(tab, self.pair(size)))
    }

    /// Where the tab is, shut or open.
    pub fn tab_at(&self) -> Shape {
        self.tab().map_or_else(Shape::default, |hook| self.shapes()[hook.part as usize])
    }

    /// Whether that point is where the tab is when it is shut: a click there shuts its panel, as it opened it.
    pub(super) fn on_tab(&self, (x, y): (f32, f32)) -> Option<bool> {
        let part = self.tab()?.part;
        let (from, long) = self.run(self.in_row()[part as usize]);
        let (along, deep) = self.screen.point((x, y));
        let closed = widget_of(part).map_or(long, |widget| self.widget_wide(widget) + 2.0 * self.ends());
        let from = from + (long - closed) / 2.0;
        Some(along >= from && along < from + closed && deep >= self.screen.deep() - self.px(self.high()))
    }

    /// It is there from now on, out of `from`, where the pill it was is in the user's hand or in its row; else out of its edge.
    pub fn comes(&mut self, from: Option<Shape>) -> Result<()> {
        let Some(tab) = &mut self.hooks.tab else { return Ok(()) };
        tab.fresh = false;
        let part = tab.hook.part;
        self.born(false);
        if !self.out() {
            self.screen.show(true);
            self.screen.listen(true);
        }
        if let Some(from) = from.filter(|_| self.has(part)) {
            let glass = self.glasses()[part as usize];
            glass.be(from)?;
            glass.appear()?;
        }
        self.lay()
    }

    pub fn is_fresh(&self) -> bool {
        self.hooks.tab.as_ref().is_some_and(|tab| tab.fresh)
    }

    /// It is at another place of its edge now.
    pub fn tab_moves(&mut self, to: Hook) -> Result<()> {
        if let Some(tab) = self.hooks.tab.as_mut().filter(|tab| tab.hook != to) {
            tab.hook = to;
            self.lay()?;
        }
        Ok(())
    }

    /// It goes where it is: its pill is in the hand, or back in the row. To be kept until it has faded.
    pub fn tab_leaves(&mut self) -> Result<()> {
        (self.away.over, self.hand) = (true, None);
        self.screen.listen(false);
        self.glasses().into_iter().try_for_each(|glass| glass.fade(0.0))
    }

    // ---- The bar it is of

    /// The pills of what is hooked, or no longer, go out of sight and come back to it. The first step of laying the bar out.
    pub(super) fn turn_off(&mut self) -> Result<()> {
        for (n, (part, _)) in Part::ALL.into_iter().enumerate() {
            let off = self.hooked(part);
            if std::mem::replace(&mut self.hooks.off[n], off) == off {
                continue;
            }
            let (glass, seen) = (self.glasses()[n], self.said.is_some() && !self.out());
            if off {
                let from = seen.then(|| (part, glass.now()));
                glass.fade(0.0)?;
                self.hooks.from = from;
            } else {
                glass.fade(1.0)?;
                glass.look(&self.screen, self.look)?;
            }
        }
        Ok(())
    }

    /// The tab of that part is on its way to `to`: its pill goes there with it, out of sight by then, and waits there to be back.
    /// Where it is now, if it was to be seen.
    pub fn gives(&mut self, part: Part, to: Shape) -> Result<Option<Shape>> {
        let swing = Swing::slow(HOOKS);
        self.glasses()[part as usize].go_as(to, swing)?;
        self.shell_goes(to, swing)?;
        Ok(self.hooks.from.take().filter(|from| from.0 == part).map(|from| from.1))
    }

    fn shell_goes(&mut self, to: Shape, swing: Swing) -> Result<()> {
        let Some(shell) = self.hooks.shell.take() else { return Ok(()) };
        shell.go_as(to, swing)?;
        shell.fade(0.0)?;
        self.bin(shell);
        Ok(())
    }

    /// How big its pill is, in the row or not.
    fn pill_size(&self, part: Part) -> (f32, f32) {
        let long = widget_of(part).map_or(0.0, |widget| self.widget_wide(widget) + 2.0 * self.ends());
        self.pair((long, self.px(self.high())))
    }

    /// And its tab at that edge, along it and off it: near enough, where it is told in another way than here.
    fn tab_size(&self, part: Part, edge: Edge) -> (f32, f32) {
        let high = self.px(standing::high(None, false, edge.stands()));
        let long = match widget_of(part) {
            Some(widget) if edge.stands() != self.stands() => self.turned_long(widget),
            _ => self.pair(self.pill_size(part)).0,
        };
        (long, high)
    }

    /// The button is down on the tab and the pointer has gone far enough: the bar's pill is to take its place in the hand.
    pub fn is_pulled(&self, (x, y): (f32, f32)) -> bool {
        let far = self.px(lumbak_core::order::TRAVEL);
        self.is_tab() && self.movable() && self.pressed_at().is_some_and(|from| (x - from.0).hypot(y - from.1) >= far)
    }

    /// Its tab, which is at `from`, was pulled: its pill is in the hand from now on. False: it can't be now.
    pub fn takes(&mut self, painter: &Painter, part: Part, from: Shape, at: (f32, f32)) -> Result<bool> {
        if !self.movable() || !self.hooked(part) {
            return Ok(false);
        }
        self.glasses()[part as usize].be(from)?;
        let (w, h) = self.pill_size(part);
        self.hand = Some(Hand::of(part, (self.order(), self.cuts()), (w / 2.0, h / 2.0), self.pair((w, h)).0 / 2.0, self.along_at(at.0, at.1)));
        self.loosen(painter)?;
        self.haul_free(painter, at)?;
        Ok(true)
    }

    /// What is in the hand goes with the pointer: along the bar, or off it if it is a pill that can be hooked and is taken far enough.
    pub fn haul_to(&mut self, painter: &Painter, at: (f32, f32)) -> Result<Option<(usize, usize)>> {
        self.take_off(at);
        if let Some(part) = self.held_part().filter(|part| hook::PARTS.contains(part) && !self.flat()) {
            let row = self.screen.deep() - self.px(self.lift) - self.px(self.high()) / 2.0;
            let (off, was) = (row - self.screen.point(at).1, self.off_row().is_some());
            if off > self.px(if was { BACK } else { LEAVES }) {
                return self.haul_free(painter, at).map(|()| None);
            }
            if was {
                self.set_free(None);
                self.unfree(part)?;
                let now = self.glasses()[part as usize].now();
                self.haul(painter, self.along_at(at.0, at.1))?;
                // (It may have been told to go somewhere in this same frame.)
                let along = self.lifted(part as usize, self.shapes()[part as usize]).map_or(now, |to| self.with_run(now, (self.run(to).0, self.run(now).1)));
                self.glasses()[part as usize].be(along)?;
                self.lay()?;
                return Ok(None);
            }
        }
        self.haul(painter, self.along_at(at.0, at.1))
    }

    fn haul_free(&mut self, painter: &Painter, (x, y): (f32, f32)) -> Result<()> {
        let Some((part, grab)) = self.held_part().zip(self.held_by()) else { return Ok(()) };
        let ((w, h), (wide, high)) = (self.pill_size(part), self.screen.size());
        let place = |v: f32, off: f32, own: f32, all: f32| (v - off.min(own)).clamp(0.0, (all - own).max(0.0)).round();
        let at = Shape { x: place(x, grab.0, w, wide), y: place(y, grab.1, h, high), w, h, r: self.corner(w.min(h) / 2.0) };
        let aim = hook::aims((x, y), (wide, high), self.screen.edge).map(|edge| {
            let ((long, _), keep, (along, _)) = (edge.pair((wide, high)), self.keeps(edge), edge.pair((x, y)));
            let half = self.tab_size(part, edge).0 / 2.0;
            Hook { part, edge, place: hook::snap(along, long, self.screen.scale, (keep.0 + half, long - keep.1 - half)) }
        });
        let leaves = self.off_row().is_none();
        let since = self.off_row().map_or_else(Instant::now, |free| free.since);
        self.set_free(Some(Free { at, since, aim }));
        if leaves {
            self.zones_away()?;
            self.lay()?; // the row closes in
            self.show_grids(painter, part)?;
            if let Some(base) = &self.base {
                let shell = base.ground.another_new(&self.screen, self.glasses()[part as usize].now(), TINT)?;
                shell.look(&self.screen, self.look)?;
                shell.appear()?;
                self.hooks.shell = Some(shell);
            }
            self.glasses()[part as usize].raise()?;
        }
        for glass in [Some(self.glasses()[part as usize]), self.hooks.shell.as_ref()].into_iter().flatten() {
            if since.elapsed() < CATCHES { glass.go_as(at, Swing::slow(CATCH))? } else { glass.put(at)? }
        }
        self.aim(part, aim)
    }

    /// It is in the hand no more, or back in the row: what showed where it could go leaves.
    pub(super) fn unfree(&mut self, part: Part) -> Result<()> {
        if let Some(marks) = self.hooks.marks.take() {
            marks.rails.iter().try_for_each(|(_, rail)| rail.fade(0.0))?;
            marks.ghost.show(0.0, 120)?;
            self.bin(marks);
        }
        // (Hooked, it goes with its pill: `gives`.)
        if self.hooked(part) { Ok(()) } else { self.shell_goes(self.shapes()[part as usize], Swing::alone()) }
    }

    /// The grid of each edge but the bar's.
    fn show_grids(&mut self, painter: &Painter, part: Part) -> Result<()> {
        let (size, scale, dot) = (self.screen.size(), self.screen.scale, self.px(DOT));
        let mut rails = Vec::new();
        for edge in Edge::ALL.into_iter().filter(|edge| *edge != self.screen.edge) {
            let ((long, deep), keep, thick) = (edge.pair(size), self.keeps(edge), self.px(RAIL));
            let (w, h) = edge.pair((long, thick));
            let rail = Surface::new(painter, w as u32, h as u32)?;
            let steps = hook::steps(long, scale);
            rail.paint(|dc| {
                for at in (0..=steps).map(|n| long * n as f32 / steps as f32).filter(|at| *at >= keep.0 && *at <= long - keep.1) {
                    // (Dark around, to be seen on white.)
                    for (side, ink) in [(dot + 2.0, Color { A: 90, R: 0, G: 0, B: 0 }), (dot, Color { A: 235, ..WHITE })] {
                        let (x, y) = edge.pair((at - side / 2.0, (thick - side) / 2.0));
                        fill(dc, Shape { x, y, w: side, h: side, r: side / 2.0 }, ink)?;
                    }
                }
                Ok(())
            })?;
            let [x, y, ..] = edge.turn([0.0, deep - self.px(IN) - thick, long, thick], deep);
            rail.place(x.round(), y.round())?;
            rail.visual().SetOpacity(0.0)?;
            self.screen.over(rail.visual())?;
            rail.fade(OTHER)?;
            rails.push((edge, rail));
        }
        let ghost = Plate::new(painter, self.glasses()[part as usize].now(), Tint::Live(self.shade(false), 60))?.hidden()?;
        ghost.edge_of(painter, self.px(1.5).max(1.0), Color { A: 230, ..WHITE }.into())?;
        self.screen.over(ghost.visual())?;
        self.hooks.marks = Some(Marks { rails, lit: None, ghost });
        Ok(())
    }

    /// Where it would go is marked.
    fn aim(&mut self, part: Part, to: Option<Hook>) -> Result<()> {
        let place = to.map(|hook| {
            let tab = Tab { hook, keep: self.keeps(hook.edge), fresh: false };
            let ((long, deep), (along, high)) = (hook.edge.pair(self.screen.size()), self.tab_size(part, hook.edge));
            let x = (hook::middle(hook.place, long) - along / 2.0).round().clamp(tab.keep.0, (long - tab.keep.1 - along).max(tab.keep.0));
            let r = self.corner(high / 2.0);
            // (Past the edge by as much as it is round: there it is flat.)
            let [x, y, w, h] = hook.edge.turn([x, deep - high, along, high + r], deep);
            Shape { x, y, w, h, r }
        });
        let Some(marks) = &mut self.hooks.marks else { return Ok(()) };
        let edge = to.map(|hook| hook.edge);
        if marks.lit != edge {
            marks.rails.iter().try_for_each(|(of, rail)| rail.fade(if Some(*of) == edge { 1.0 } else { OTHER }))?;
            marks.lit = edge;
        }
        if let Some(place) = place.filter(|place| *place != marks.ghost.to()) {
            // (From nowhere it appears there, and from one edge to the next too: across the screen it would go over everything.)
            if marks.ghost.seen() > 0.0 { marks.ghost.go(place)? } else { marks.ghost.put(place)? }
        }
        marks.ghost.show(if place.is_some() { 1.0 } else { 0.0 }, 140)
    }
}

#[cfg(test)]
mod tests {
    use super::super::arrange::Dropped;
    use super::super::seen::{SIZE, Seen};
    use super::*;
    use crate::hooks;
    use lumbak_core::settings::Glass as Kind;

    const LOAD: usize = Part::Load as usize;

    /// The bar and what is hooked of it, as the program has them, on a monitor that isn't there.
    struct Trial {
        t: Seen,
        tabs: Vec<Bar>,
        sound: Sound,
        name: String,
        shots: usize,
    }

    impl Trial {
        fn new(chosen: Settings, name: &str) -> Result<Trial> {
            let mut t = Seen::with(Settings { widgets: vec![Widget::Load], ..chosen }, 1.0)?;
            // (The windows of the tabs are to be where nobody sees them either.)
            t.bar.screen.rect = RECT { left: -30_000, top: -30_000, right: SIZE.0 - 30_000, bottom: SIZE.1 - 30_000 };
            t.bar.look(if t.bar.chosen.islands_glass == Kind::Liquid { Look::Liquid } else { Look::Glass })?;
            let sound = Sound::new(&t.painter)?;
            let track = lumbak_core::pill::Track { title: "A made-up song".into(), artist: "Nobody".into(), app: String::new(), playing: true };
            t.bar.say(&Face::Media(track), &mut t.icons, None)?;
            t.bar.busy(&t.painter, &crate::load::Loads::made_up(|_| {}).history, &[])?;
            let mut trial = Trial { t, tabs: Vec::new(), sound, name: name.into(), shots: 0 };
            trial.settle()?;
            Ok(trial)
        }

        /// What the loop does at the end of a turn.
        fn settle(&mut self) -> Result<()> {
            let chosen = self.t.bar.chosen.clone();
            // (One list, as there: the bar is lent to it.)
            let spare = Screen::unseen(&self.t.engine, 10, 10, 1.0)?;
            let spare = Bar::new(&self.t.engine, &self.t.painter, &self.sound, spare, 0.0, &chosen)?;
            let mut bars = vec![std::mem::replace(&mut self.t.bar, spare)];
            bars.append(&mut self.tabs);
            let new = hooks::settle(&mut bars, (&self.t.engine, &self.t.painter, &self.sound))?;
            if new {
                let history = crate::load::Loads::made_up(|_| {}).history;
                bars.iter_mut().try_for_each(|bar| bar.busy(&self.t.painter, &history, &[]))?;
                hooks::come(&mut bars)?;
            }
            self.tabs = bars.split_off(1);
            self.t.bar = bars.remove(0);
            Ok(())
        }

        /// Pictures of it all, for somebody to look at.
        fn film(&mut self, what: &str, times: &[u64]) -> Result<()> {
            if std::env::var_os("LUMBAK_SHOTS").is_none() {
                return Ok(());
            }
            let screens: Vec<&Screen> = std::iter::once(&self.t.bar.screen).chain(self.tabs.iter().map(|tab| &tab.screen)).collect();
            for (shot, ms) in lumbak_compose::shots(&self.t.painter, &screens, times)?.iter().zip(times) {
                shot.keep(&format!("hook-{}-{:02}-{what}-{ms:03}", self.name, self.shots)).map_err(windows::core::Error::from)?;
            }
            self.shots += 1;
            Ok(())
        }

        fn take(&mut self) -> Result<()> {
            let at = self.t.bar.shapes()[LOAD];
            let (x, y) = (at.x + at.w / 2.0, at.y + at.h / 2.0);
            self.t.bar.grasp(x, y);
            let (dx, dy) = self.t.bar.screen.edge.towards(-20.0);
            self.t.bar.haul_to(&self.t.painter, (x + dx, y + dy))?;
            Ok(())
        }

        fn haul(&mut self, at: (f32, f32)) -> Result<()> {
            self.t.bar.haul_to(&self.t.painter, at).map(|_| ())
        }
    }

    /// The point near the middle of that edge.
    fn near(edge: Edge) -> (f32, f32) {
        let (w, h) = (SIZE.0 as f32, SIZE.1 as f32);
        match edge {
            Edge::Bottom => (w / 2.0, h - 30.0),
            Edge::Top => (w / 2.0, 30.0),
            Edge::Left => (30.0, h / 2.0),
            Edge::Right => (w - 30.0, h / 2.0),
        }
    }

    /// Off the bar, onto each edge, from one to the next and back: it is against the edge, level with the grid, the bar has it no more,
    /// and what it leaves behind is nothing.
    fn there_and_back(look: Style, glass: Kind, position: Edge) -> Result<()> {
        let mut trial = Trial::new(Settings { look, islands_glass: glass, position, ..Settings::default() }, &format!("{look:?}-{glass:?}-{position:?}"))?;
        let own = trial.t.bar.shapes()[LOAD];
        trial.film("bar", &[500])?;
        trial.take()?;
        let mut first = true;
        for edge in Edge::ALL.into_iter().filter(|edge| *edge != position) {
            if !std::mem::take(&mut first) {
                // (Pulled off the edge it is at.)
                let tab = &trial.tabs[0];
                let (from, part) = (tab.tab_at(), tab.tab().unwrap().part);
                let at = (from.x + from.w / 2.0, from.y + from.h / 2.0);
                assert!(trial.t.bar.takes(&trial.t.painter, part, from, at)?);
                trial.tabs[0].tab_leaves()?;
                trial.settle()?;
                assert!(trial.tabs.is_empty());
                trial.film("pulled", &[30, 120])?;
            }
            trial.haul((SIZE.0 as f32 / 2.0, SIZE.1 as f32 / 2.0))?;
            trial.haul(near(edge))?;
            trial.film(&format!("over-{edge:?}"), &[350])?;
            let Some(Dropped::Hook(hook)) = trial.t.bar.let_go()? else { panic!("it hooks to {edge:?}") };
            assert_eq!((hook.edge, hook.place), (edge, hook::WHOLE / 2));
            trial.settle()?;
            trial.film(&format!("hooks-{edge:?}"), &[20, 60, 110, 180, 600])?;
            assert_eq!(trial.tabs.len(), 1);
            let at = trial.tabs[0].tab_at();
            let on = trial.tabs[0].screen.lay(at);
            assert_eq!(on.y + on.h, trial.tabs[0].screen.deep(), "{look:?} {edge:?}: it is against its edge");
            assert!(trial.t.bar.is_off(LOAD) && on.w > 0.0);
            trial.tabs[0].open(Some(Panel::Widget(Widget::Load)))?;
            trial.tabs[0].busy(&trial.t.painter, &crate::load::Loads::made_up(|_| {}).history, &[])?;
            trial.film(&format!("open-{edge:?}"), &[60, 700])?;
            let on = trial.tabs[0].screen.lay(trial.tabs[0].tab_at());
            assert_eq!(on.y + on.h, trial.tabs[0].screen.deep(), "{look:?} {edge:?}: its panel too");
            assert!(on.h > 100.0);
            let middle = (at.x + at.w / 2.0, at.y + at.h / 2.0);
            assert!(trial.tabs[0].on_row(middle), "{look:?} {edge:?}: a click where it was shuts it");
            trial.tabs[0].open(None)?;
            trial.film(&format!("shut-{edge:?}"), &[600])?;
            assert_eq!(trial.tabs[0].tab_at(), at);
        }
        let tab = &trial.tabs[0];
        let from = tab.tab_at();
        assert!(trial.t.bar.takes(&trial.t.painter, Part::Load, from, (from.x, from.y))?);
        trial.tabs[0].tab_leaves()?;
        trial.settle()?;
        trial.haul((own.x + own.w / 2.0, own.y + own.h / 2.0))?;
        trial.film("back-in-hand", &[250])?;
        assert!(matches!(trial.t.bar.let_go()?, Some(Dropped::Part(..))));
        trial.settle()?;
        trial.film("back", &[700])?;
        assert!(trial.tabs.is_empty() && trial.t.bar.chosen.hooks.is_empty() && !trial.t.bar.is_off(LOAD));
        assert_eq!(trial.t.bar.shapes()[LOAD], own);
        Ok(())
    }

    #[test]
    fn a_widget_goes_from_edge_to_edge_and_back() -> Result<()> {
        there_and_back(Style::Islands, Kind::Blur, Edge::Bottom)
    }

    #[test]
    fn and_from_one_bar() -> Result<()> {
        there_and_back(Style::Base, Kind::Blur, Edge::Bottom)
    }

    #[test]
    fn and_from_a_side() -> Result<()> {
        there_and_back(Style::Islands, Kind::Liquid, Edge::Left)
    }

    /// Esc with it in the hand leaves everything as it was, and with the bar locked it can't be taken.
    #[test]
    fn it_goes_back_with_esc_and_stays_when_locked() -> Result<()> {
        let mut trial = Trial::new(Settings::default(), "esc")?;
        let own = trial.t.bar.shapes()[LOAD];
        trial.take()?;
        trial.haul(near(Edge::Right))?;
        assert!(trial.t.bar.is_gone(Part::Load));
        trial.t.bar.hand_back()?;
        assert_eq!((trial.t.bar.shapes()[LOAD], trial.t.bar.chosen.hooks.len()), (own, 0));
        trial.t.bar.let_go()?;
        let hook = Hook { part: Part::Load, edge: Edge::Right, place: 2500 };
        let locked = Settings { lock_bar: true, hooks: vec![hook], ..trial.t.bar.chosen.clone() };
        trial.t.bar.set(&locked)?;
        trial.settle()?;
        assert_eq!(trial.tabs[0].tab(), Some(hook));
        let from = trial.tabs[0].tab_at();
        assert!(!trial.t.bar.takes(&trial.t.painter, Part::Load, from, (from.x, from.y))?);
        Ok(())
    }
}
