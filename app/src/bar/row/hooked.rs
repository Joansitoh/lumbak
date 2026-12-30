//! A part of the bar that the user took off it and hooked to another edge of the screen: a tab stuck to it, flat on that side and round on
//! the other, over whatever is there. No strip of the screen is kept for it. Any can be but the apps; of a bar as Windows has it, any but the
//! main pill, which that has not.
//!
//! What holds them is a bar of their own for each edge ([`Tab`]), on a pair of windows of its own: so what is on it, its panels, its menu
//! and going out of the way of a full-screen app are those of any bar. Which there are is `crate::hooks`'. Those in one section are one piece:
//! a single glass under them, which is the panel's while one is open. The others keep apart (`lumbak_core::hook::pack`).
//!
//! At the edge that faces the bar's they may be on a bar too (`Settings::far_bar`), from end to end and with its strip kept from windows: it is
//! as the user's own is, and what it holds goes by its places. A button beside them offers it (`far.rs`).
//!
//! The bar it came from keeps its pill, told and out of sight right under the tab, and it is that one that is in the hand from the
//! moment it leaves the row, or the tab is pulled ([`Free`]). It is small there, and goes with the pointer; near an edge it sticks to it, and
//! what is seen then is the tab itself, as it is going to stay, which goes along the edge from section to section (`lumbak_core::hook`) and
//! lets go when it is pulled away. Let go of far from all, it goes to the nearest edge, where a line of the accent says so, or back to the row
//! if that is nearer. In the row it is dragged as ever (`arrange.rs`).
use lumbak_core::line_up::LineUp;
use crate::bar::row::arrange::Hand;
use crate::bar::*;
use lumbak_compose::Swing;
use lumbak_core::hook::{self, Hook};
use lumbak_core::settings::{Look as Style, Settings};

/// How far from its row a pill in the hand leaves it, and how near it goes back into it.
const LEAVES: f32 = 52.0;
const BACK: f32 = 30.0;
/// 1/ω of the way between the hand and the edge: the pill that goes and the tab that comes make it as one.
const HOOKS: f32 = 1.0 / 32.0;
/// How near an edge the pointer is when the pill sticks to it, and how far when it lets go.
const NEAR: f32 = 110.0;
const FAR: f32 = 150.0;
/// The line at the edge that it would go to.
const LINE: f32 = 3.0;
/// The pill gets small as it leaves its row in this long, on this spring; after that it goes with the pointer at once.
const SHRINKS: Duration = Duration::from_millis(110);
pub(in crate::bar) const CATCHES: f32 = 1.0 / 70.0;
/// About how long the clock is down a side, and it or the main pill along the top from a bar that stands.
const TIME_DOWN: f32 = 56.0;
const LYING: f32 = 110.0;

/// Between two that are one piece, with a line of light so long in the middle; and between two that aren't.
const TOGETHER: f32 = 1.0;
const PARTED: (f32, f32) = (1.0, 0.4);
const APART: f32 = 8.0;

/// Of a bar that has the hooked parts of another at one edge.
pub(in crate::bar) struct Tab {
    edge: Edge,
    /// Along the edge, and those of one section in their order.
    parts: Vec<Hook>,
    /// It is a bar from end to end.
    pub whole: bool,
    /// What it leaves free at the two ends of its edge: the bar is at one of them, maybe.
    keep: (f32, f32),
    /// Those that haven't been told to come yet, and where on the screen each was, if it was hooked at another edge.
    fresh: Vec<(Part, Option<Shape>)>,
    /// The glass under each section that has more than one, by its place; which parts are on one; and the lines between them.
    grounds: Vec<(u16, Glass)>,
    shed: [bool; Part::ALL.len()],
    lines: Vec<Plate>,
    pub offer: Option<far::Offer>,
}

/// One of a tab's, as it is shut: where it is along the edge.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub hook: Hook,
    pub from: f32,
    pub long: f32,
}

impl Spot {
    fn end(&self) -> f32 {
        self.from + self.long
    }
}

#[derive(Default)]
pub(in crate::bar) struct Hooks {
    tab: Option<Tab>,
    /// Of a whole bar: which parts are hooked elsewhere, their pills out of sight; and where the last that went was on the screen.
    off: [bool; Part::ALL.len()],
    from: Option<(Part, Shape)>,
    /// Where the pill in the hand would hook, let go of far from the edges.
    line: Option<(Edge, Plate)>,
    /// On one bar a pill has no glass of its own: this is under the one in the hand.
    shell: Option<Glass>,
    /// What is hooked on this monitor, while something is in the hand: where each is (`crate::hooks`).
    near: Vec<Spot>,
    /// What tells that it can go to any edge; and it has told, of the one that is in the hand.
    hint: Option<hint::Hint>,
    hinted: bool,
}

/// The pill in the hand is off its row.
pub(in crate::bar) struct Free {
    /// Where it is, with the pointer; and since when it is off.
    pub at: Shape,
    since: Instant,
    /// Where it would hook, let go now. None: back in the row.
    pub aim: Option<Hook>,
    /// The one of the same section that it would be before. None: after all of them.
    pub before: Option<Part>,
    /// It is stuck there already: its tab is what is seen.
    stuck: bool,
}

fn widget_of(part: Part) -> Option<Widget> {
    Widget::ALL.into_iter().map(|w| w.0).find(|w| w.part() == part)
}

/// How round the corners are of what is hooked of a bar as Windows has it: as its own.
fn corners(chosen: &Settings) -> u8 {
    match chosen.look {
        Style::Windows10 | Style::Windows81 => 0,
        look if look.flat() => 5,
        _ => lumbak_core::mac::corners(chosen),
    }
}

/// The options of a bar that has only those, at that edge.
fn own(chosen: &Settings, edge: Edge, parts: &[Hook]) -> Settings {
    let has = |part: Part| parts.iter().any(|hook| hook.part == part);
    let widgets = chosen.widgets.iter().copied().filter(|w| has(w.part())).collect();
    // (The clock's panel is of its own: the main pill, which else has the month, may be anywhere.)
    let (clock_in_status, calendar_on_clock) = (chosen.clock_in_status && has(Part::Status) && !chosen.look.flat(), chosen.calendar_on_clock || has(Part::Clock));
    Settings { look: own_look(chosen, edge), corners: corners(chosen), position: edge, hide_automatically: false, widgets, hooks: Vec::new(), order: Part::FIRST, order_cuts: None, clock_in_status, calendar_on_clock, strip: None, ..chosen.clone() }
}

/// And its look: pills, or one bar if it is a whole one and the user's isn't of pills.
fn own_look(chosen: &Settings, edge: Edge) -> Style {
    if chosen.far_bar_at(edge) && chosen.look != Style::Islands { Style::Base } else { Style::Islands }
}

impl Bar {
    /// A bar with only those parts of `on`, at that edge, out of sight until they are told what they say and to [come](Bar::comes).
    pub fn hook(engine: &Engine, painter: &Painter, sound: &Sound, on: &Bar, edge: Edge) -> Result<Bar> {
        let mut screen = on.screen.another(engine)?;
        (screen.edge, screen.id) = (edge, on.screen.id.clone());
        let (whole, may) = (on.chosen.far_bar_at(edge), on.chosen.may_have_bar(edge));
        let mut bar = Bar::new(engine, painter, sound, screen, on.lift, &own(&on.chosen, edge, &[]))?;
        bar.lift = if whole { on.lift } else { 0.0 };
        bar.glasses().into_iter().try_for_each(Glass::hide)?;
        bar.look = on.look;
        let offer = if may && !whole { Some(far::Offer::new(engine, painter, &bar)?) } else { None };
        bar.hooks.tab = Some(Tab { edge, parts: Vec::new(), whole, keep: on.keeps(edge), fresh: Vec::new(), grounds: Vec::new(), shed: Default::default(), lines: Vec::new(), offer });
        bar.set(&on.chosen)?;
        bar.look(on.look)?;
        Ok(bar)
    }

    fn glass_mut(&mut self, part: Part) -> &mut Glass {
        match (part, widget_of(part)) {
            (_, Some(widget)) => &mut self.widgets[widget as usize].glass,
            (Part::Status, _) => &mut self.status,
            (Part::Clock, _) => &mut self.clock,
            (Part::Apps, _) => &mut self.apps,
            _ => &mut self.pill,
        }
    }

    /// Those are what it has from now on, of the bar `on`: each new one is to come yet, from where `was` has it, and what is no longer there fades.
    pub fn tab_has(&mut self, painter: &Painter, on: &Bar, mut parts: Vec<Hook>, was: &[(Part, Shape)]) -> Result<()> {
        parts.line_up_by_key(|hook| hook.place);
        let keep = on.keeps(self.screen.edge);
        let Some(tab) = self.hooks.tab.as_mut().filter(|tab| tab.parts != parts || tab.keep != keep) else { return Ok(()) };
        tab.keep = keep;
        let had = std::mem::replace(&mut tab.parts, parts.clone());
        let missing = |one: &[Hook], part: Part| one.iter().all(|hook| hook.part != part);
        let new: Vec<Part> = parts.iter().map(|hook| hook.part).filter(|part| missing(&had, *part)).collect();
        tab.fresh.retain(|(part, _)| !missing(&parts, *part));
        tab.fresh.extend(new.iter().map(|part| (*part, was.iter().find(|was| was.0 == *part).map(|was| was.1))));
        let whole = tab.whole;
        while tab.lines.len() + 1 < parts.len() {
            let line = Plate::new(painter, Shape::default(), Color { A: 52, ..WHITE })?.hidden()?;
            self.screen.over(line.visual())?;
            tab.lines.push(line);
        }
        let joined = self.joined();
        if had.len() + new.len() != parts.len() || !new.is_empty() {
            self.set(&on.chosen)?; // (what widgets it has)
        }
        for gone in had.into_iter().map(|hook| hook.part).filter(|part| missing(&parts, *part)) {
            self.glasses()[gone as usize].fade(0.0)?;
            if gone == Part::Status && joined {
                self.clock.fade(0.0)?;
            }
        }
        for part in new.into_iter().filter(|_| !whole) {
            self.glass_mut(part).hook()?;
        }
        if self.is_fresh() { Ok(()) } else { self.lay() }
    }

    /// What a tab at that edge leaves free at its ends: some air, the bar, or what may be hooked at the edge beside.
    fn keeps(&self, edge: Edge) -> (f32, f32) {
        let (air, bar) = (self.px(GAP), self.px(self.lift + self.high() + self.margin()) + self.px(GAP));
        // (A bar is at its ends as the user's is.)
        if self.chosen.far_bar_at(edge) {
            let end = if self.apart() { 0.0 } else { air };
            return (end, end);
        }
        // (The corners are of the edges that lie: what is at a side starts past them.)
        let corner = if edge.stands() { self.px(standing::high(None, false, false)) + air } else { air };
        match (edge.stands(), self.screen.edge) {
            (true, Edge::Top) | (false, Edge::Left) => (bar, corner),
            (true, Edge::Bottom) | (false, Edge::Right) => (corner, bar),
            _ => (corner, corner),
        }
    }

    /// It has the hooked parts of another bar.
    pub fn is_tab(&self) -> bool {
        self.hooks.tab.is_some()
    }

    pub(in crate::bar) fn tab(&self) -> Option<&Tab> {
        self.hooks.tab.as_ref()
    }

    /// At which edge, and whether it is a bar from end to end.
    pub fn tab_edge(&self) -> Option<(Edge, bool)> {
        self.tab().map(|tab| (tab.edge, tab.whole))
    }

    /// It is one, and has that part.
    pub fn tab_holds(&self, part: Part) -> bool {
        self.tab().is_some_and(|tab| tab.parts.iter().any(|hook| hook.part == part))
    }

    /// It has that part, for what the bars are told: it is a whole one, or that is one it has. (With the clock in the status pill, both.)
    pub fn holds_part(&self, part: Part) -> bool {
        if self.is_dock() {
            return part == Part::Apps;
        }
        !self.is_tab() || self.tab_holds(part) || part == Part::Clock && self.joined() && self.tab_holds(Part::Status)
    }

    /// And has it itself: it isn't hooked elsewhere.
    pub fn has_here(&self, part: Part) -> bool {
        self.holds_part(part) && !self.hooked(part)
    }

    /// Whether, being a tab, it is as those options have it.
    pub(in crate::bar) fn tab_suits(&self, chosen: &Settings) -> Option<bool> {
        let tab = self.tab()?;
        let base = own_look(chosen, tab.edge) == Style::Base;
        Some(tab.whole == chosen.far_bar_at(tab.edge) && self.base.is_some() == base && tab.offer.is_some() == (!tab.whole && chosen.may_have_bar(tab.edge)))
    }

    /// The options of a tab, out of everybody's.
    pub(in crate::bar) fn own_options(&self, chosen: &Settings) -> Option<Settings> {
        self.tab().map(|tab| own(chosen, tab.edge, &tab.parts))
    }

    /// The parts of this bar that are to be hooked now, and where. (One that is in the hand, only if it is stuck to an edge.)
    pub fn hooks_wanted(&self) -> Vec<Hook> {
        if self.is_tab() || self.away.over {
            return Vec::new();
        }
        let there = |hook: &Hook| self.hooked(hook.part) && widget_of(hook.part).is_none_or(|widget| self.chosen.has(widget));
        let mut all: Vec<Hook> = self.chosen.hooks.iter().filter(|hook| there(hook)).filter_map(|hook| self.chosen.hooked(hook.part)).collect();
        if let Some((free, aim)) = self.off_row().filter(|free| free.stuck).and_then(|free| Some((free, free.aim?))) {
            let at = all.iter().position(|hook| Some(hook.part) == free.before).unwrap_or(all.len());
            all.insert(at, aim);
        }
        all
    }

    /// Where those of its monitor are, for what is in the hand to know.
    pub fn told_near(&mut self, near: Vec<Spot>) {
        self.hooks.near = near;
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
    pub(in crate::bar) fn hooked(&self, part: Part) -> bool {
        !self.is_tab() && !self.floats() && self.held_part() != Some(part) && self.can_leave(part) && self.chosen.hooked(part).is_some()
    }

    /// It is a part that this bar has as a pill of its own, and that can be hooked elsewhere. (Joined, the clock is of the status pill. Only the main
    /// monitor's bar has a tray as Windows has it, and none of those a main pill.)
    pub(in crate::bar) fn can_leave(&self, part: Part) -> bool {
        hook::PARTS.contains(&part) && match part {
            Part::Pill => !self.flat(),
            Part::Status => self.has_tray(),
            Part::Clock => !self.joined(),
            _ => true,
        }
    }

    /// It is in the hand, off the row.
    pub(in crate::bar) fn is_free(&self, part: Part) -> bool {
        self.held_part() == Some(part) && self.off_row().is_some()
    }

    /// It has no place in the row now.
    pub(in crate::bar) fn is_gone(&self, part: Part) -> bool {
        self.hooked(part) || self.is_free(part) || self.elsewhere(part)
    }

    pub(in crate::bar) fn is_off(&self, part: usize) -> bool {
        self.hooks.off[part]
    }

    // ---- The tab

    /// What is so long and so deep, against that edge and in the middle of its section.
    fn spot(&self, hook: Hook, (from, to): (f32, f32), (along, high): (f32, f32)) -> Shape {
        let (long, deep) = hook.edge.pair(self.screen.size());
        let x = from + (long - from - to) * f32::from(hook.place) / f32::from(hook::WHOLE) - along / 2.0;
        let x = x.round().clamp(from, (long - to - along).max(from));
        let round = if high > self.px(self.high()) { self.px(28.0) } else { high / 2.0 };
        let [x, y, w, h] = hook.edge.turn([x, deep - high, along, high], deep);
        Shape { x, y, w, h, r: self.free_corner(round) }
    }

    /// `Bar::corner` of what is off the bar.
    fn free_corner(&self, whole: f32) -> f32 {
        (whole * f32::from(corners(&self.chosen)) / 20.0).round()
    }

    /// Where each of its parts is along the edge, shut: those of a section together, and no two sections over each other.
    pub fn spots_of(&self) -> Vec<Spot> {
        let Some(tab) = self.tab() else { return Vec::new() };
        let sizes = self.part_sizes();
        let mut all: Vec<Spot> = tab.parts.iter().filter(|hook| sizes[hook.part as usize].0 > 0.0).map(|hook| Spot { hook: *hook, from: 0.0, long: self.part_long(hook.part) }).collect();
        let gap = if tab.whole { self.gap() } else { self.px(TOGETHER) };
        let ((start, stop), long) = (tab.keep, self.screen.long());
        let room = long - start - stop;
        // (The first and the last section, in halves of one: a bar has what is there at its very ends.)
        let half = f32::from(hook::middle(0, self.chosen.hook_sections)) / f32::from(hook::WHOLE);
        let runs: Vec<(f32, f32)> = all.chunk_by(|a, b| a.hook.place == b.hook.place).map(|run| {
            let total = run.iter().map(|spot| spot.long).sum::<f32>() + gap * (run.len() - 1) as f32;
            let middle = f32::from(run[0].hook.place) / f32::from(hook::WHOLE);
            let from = if tab.whole { (room - total) * (middle - half) / (1.0 - 2.0 * half) } else { room * middle - total / 2.0 };
            (start + from, total)
        }).collect();
        let mut places = hook::pack(&runs, (start, long - stop), if tab.whole { gap } else { self.px(APART) }).into_iter();
        for run in all.chunk_by_mut(|a, b| a.hook.place == b.hook.place) {
            let mut at = places.next().unwrap_or(start);
            for spot in run {
                (spot.from, at) = (at.round(), at + spot.long + gap);
            }
        }
        all
    }

    /// So long and so high at that place along its edge.
    fn tab_box(&self, (from, long): (f32, f32), high: f32) -> Shape {
        let foot = self.screen.deep() - self.px(self.lift);
        let r = if high > self.px(self.high()) { self.corner(self.px(28.0)) } else { self.round_part(high) };
        self.screen.turn(Shape { x: from, y: foot - high, w: long, h: high, r })
    }

    /// Which of them is bigger than it is shut, and where it is so, along the edge.
    fn tab_grown(&self, spots: &[Spot]) -> Option<(Part, (f32, f32))> {
        let sizes = self.part_sizes();
        let out = self.panel_of_row().map(|(part, size)| (part, self.pair(size).0));
        let (part, long) = out.or_else(|| spots.iter().map(|spot| (spot.hook.part, sizes[spot.hook.part as usize])).find(|(_, size)| size.1 > self.px(self.high())).map(|(part, size)| (part, size.0)))?;
        Some((part, self.grown_at(spots, part, long)?))
    }

    /// Where along the edge the panel of that part is, if it is so long: over the middle of what it grows out of.
    fn grown_at(&self, spots: &[Spot], part: Part, long: f32) -> Option<(f32, f32)> {
        let (spot, keep) = (spots.iter().find(|spot| spot.hook.part == part)?, self.tab()?.keep);
        let from = (spot.from + (spot.long - long) / 2.0).round();
        Some((from.clamp(keep.0, (self.screen.long() - keep.1 - long).max(keep.0)), long))
    }

    /// The same, out of the way with the bar if that is.
    fn tab_place(&self, run: (f32, f32), high: f32) -> Shape {
        let at = self.screen.lay(self.tab_box(run, high));
        self.screen.turn(Shape { y: at.y + self.sunk(), ..at })
    }

    /// `Bar::laid` of one: what it hasn't is past the edge. While one of them is a panel, what is one piece with it is in it, and so is what it would be over.
    pub(in crate::bar) fn tab_row(&self) -> Option<Row> {
        self.tab()?;
        let mut row = [self.screen.turn(Shape { x: 0.0, y: self.screen.deep() + self.px(8.0), w: 0.0, h: 0.0, r: 0.0 }); Part::ALL.len()];
        let (spots, sizes, high) = (self.spots_of(), self.part_sizes(), self.px(self.high()));
        let grown = self.tab_grown(&spots);
        for spot in &spots {
            let part = spot.hook.part;
            let own = self.tab_place((spot.from, spot.long), high);
            row[part as usize] = match grown {
                Some((of, run)) if of == part && !self.stands() => self.tab_place(run, sizes[part as usize].1),
                Some((of, run)) if of != part && self.gives_way(&spots, spot, of, run) => self.shut(own),
                _ => own,
            };
        }
        if self.joined() && self.tab_holds(Part::Status) {
            row[Part::Clock as usize] = self.clock_of(row[Part::Status as usize]);
        }
        // (It has no apps, but what comes out of a bar counts from where they are: the ground, the words over a thing, the hidden icons.)
        row[Part::Apps as usize] = self.tab_place((0.0, 0.0), high);
        Some(row)
    }

    /// That one is out of sight while the panel of `of` is out, which takes that `run` of the edge.
    fn gives_way(&self, spots: &[Spot], one: &Spot, of: Part, run: (f32, f32)) -> bool {
        let with = |part: Part| spots.iter().find(|spot| spot.hook.part == part).map(|spot| spot.hook.place);
        let over = |spot: &Spot| spot.from < run.0 + run.1 && spot.end() > run.0;
        if self.tab().is_some_and(|tab| tab.whole) {
            return over(one);
        }
        with(of) == Some(one.hook.place) || spots.iter().any(|spot| spot.hook.place == one.hook.place && over(spot))
    }

    /// The panel of one that stands grows out of it and stays against the edge.
    pub(in crate::bar) fn tab_panel(&self, part: Part, size: (f32, f32)) -> Option<Shape> {
        let (long, high) = self.pair(size);
        Some(self.tab_box(self.grown_at(&self.spots_of(), part, long)?, high))
    }

    /// Each section that has more than one gets its glass, which goes where they are, and gives it back when they are no longer together.
    pub(in crate::bar) fn lay_tab(&mut self) -> Result<()> {
        let Some(tab) = &self.hooks.tab else { return Ok(()) };
        let (row, spots, look) = (self.shapes(), self.spots_of(), self.look);
        // (Not what is still to come: nothing says yet where from.)
        let there = |spot: &&Spot| tab.fresh.iter().all(|fresh| fresh.0 != spot.hook.part);
        let out = self.tab_grown(&spots);
        let mut wanted: Vec<(u16, Shape, Swing)> = Vec::new();
        let mut shed = [false; Part::ALL.len()];
        let mut between = Vec::new();
        for run in spots.chunk_by(|a, b| a.hook.place == b.hook.place).filter(|run| run.len() > 1 && !tab.whole) {
            let Some(first) = run.iter().find(there) else { continue };
            run.iter().filter(there).for_each(|spot| shed[spot.hook.part as usize] = true);
            let glasses = self.glasses();
            // (Its panel is the glass of all of them, on the very spring that panel is on.)
            if let Some(spot) = run.iter().find(|spot| out.is_some_and(|out| out.0 == spot.hook.part)) {
                wanted.push((first.hook.place, row[spot.hook.part as usize], glasses[spot.hook.part as usize].swing()));
                continue;
            }
            let (from, long) = (run[0].from, run[run.len() - 1].end() - run[0].from);
            let own = self.tab_place((from, long), self.px(self.high()));
            let hidden = self.run(row[first.hook.part as usize]).1 == 0.0;
            wanted.push((first.hook.place, if hidden { self.shut(own) } else { own }, glasses[first.hook.part as usize].swing()));
            if !hidden {
                between.extend(run.windows(2).map(|two| (two[0].end() + two[1].from) / 2.0));
            }
        }
        let high = self.px(self.high());
        let lines: Vec<Shape> = between.into_iter().map(|at| {
            let long = (high * PARTED.1).round();
            let on = self.screen.lay(self.tab_place((at - self.px(PARTED.0) / 2.0, self.px(PARTED.0)), high));
            self.screen.turn(Shape { y: on.y + ((high - long) / 2.0).round(), h: long, r: 0.0, ..on })
        }).collect();

        let mut new = Vec::new();
        for (place, at, swing) in &wanted {
            match tab.grounds.iter().find(|ground| ground.0 == *place) {
                Some((_, ground)) if ground.to() == *at => {}
                Some((_, ground)) => ground.go_as(*at, *swing)?,
                None => {
                    // It comes where the first of them is, which nobody sees: it is the same glass.
                    let of = spots.iter().filter(there).find(|spot| spot.hook.place == *place && !tab.shed[spot.hook.part as usize]).or_else(|| spots.iter().find(|spot| spot.hook.place == *place));
                    let Some(of) = of.map(|spot| spot.hook.part) else { continue };
                    let glass = self.glasses()[of as usize];
                    let mut ground = glass.another_new(&self.screen, glass.now(), TINT)?;
                    ground.hook()?;
                    ground.look(&self.screen, look)?;
                    ground.to_bottom()?;
                    ground.go_as(*at, *swing)?;
                    new.push((*place, ground, of));
                }
            }
        }
        for (part, _) in Part::ALL {
            let (n, glass) = (part as usize, self.glasses()[part as usize]);
            if shed[n] != tab.shed[n] {
                // (The one the glass came under changes unseen; the others as they get there.)
                glass.shed(shed[n], shed[n] && new.iter().any(|(_, _, of)| *of == part))?;
                if !shed[n] && tab.parts.iter().any(|hook| hook.part == part) {
                    glass.look(&self.screen, look)?;
                }
            }
        }
        let Some(tab) = &mut self.hooks.tab else { return Ok(()) };
        tab.shed = shed;
        let (stay, gone): (Vec<_>, Vec<_>) = std::mem::take(&mut tab.grounds).into_iter().partition(|ground| wanted.iter().any(|wanted| wanted.0 == ground.0));
        tab.grounds = stay;
        tab.grounds.extend(new.into_iter().map(|(place, ground, _)| (place, ground)));
        for (n, line) in tab.lines.iter().enumerate() {
            match lines.get(n) {
                Some(at) if line.seen() == 0.0 => line.put(*at)?,
                Some(at) if line.to() != *at => line.go(*at)?,
                _ => {}
            }
            let seen = f32::from(u8::from(n < lines.len()));
            if line.seen() != seen {
                line.show(seen, 160)?;
            }
        }
        for (_, ground) in gone {
            ground.fade(0.0)?;
            self.bin(ground);
        }
        Ok(())
    }

    pub(in crate::bar) fn hooks_offer(&mut self) -> Option<&mut far::Offer> {
        self.hooks.tab.as_mut()?.offer.as_mut()
    }

    /// Where that part is on it, shut or open.
    pub fn tab_at(&self, part: Part) -> Shape {
        self.shapes()[part as usize]
    }

    /// Where all of them are on the screen now, with the edge each is at.
    pub fn tab_places(&self) -> Vec<(Part, Shape)> {
        self.tab().map_or_else(Vec::new, |tab| tab.parts.iter().map(|hook| (hook.part, self.glasses()[hook.part as usize].now())).collect())
    }

    /// Whether that point is where what is open is when it is shut: a click there shuts its panel, as it opened it. (Of a bar, as on any.)
    pub(in crate::bar) fn on_tab(&self, (x, y): (f32, f32)) -> Option<bool> {
        self.tab().filter(|tab| !tab.whole)?;
        let spots = self.spots_of();
        let open = self.open.map(|panel| self.part_of(panel));
        let (along, deep) = self.screen.point((x, y));
        let on = spots.iter().filter(|spot| open.is_none_or(|open| open == spot.hook.part)).any(|spot| along >= spot.from && along < spot.end());
        Some(on && deep >= self.screen.deep() - self.px(self.high()))
    }

    /// Those that hadn't come are there from now on, each out of `from`, where the pill it was is in the user's hand or in its row; else out of where
    /// it was hooked before, or of its edge.
    pub fn comes(&mut self, mut from: impl FnMut(Part, Shape) -> Result<Option<Shape>>) -> Result<()> {
        let Some(tab) = &mut self.hooks.tab else { return Ok(()) };
        let first = tab.fresh.len() == tab.parts.len();
        let fresh = std::mem::take(&mut tab.fresh);
        if first {
            self.born(false, false);
            if !self.out() {
                self.screen.show(true);
                self.screen.listen(true);
            }
        }
        for (part, was) in fresh {
            let to = self.tab_at(part);
            let from = from(part, to)?.or(was);
            let glass = self.glasses()[part as usize];
            glass.be(from.filter(|_| self.has(part)).unwrap_or_else(|| self.past(to)))?;
            glass.appear()?;
            if !self.apart() {
                glass.look(&self.screen, self.look)?;
            }
            if part == Part::Status && self.joined() {
                let (w, h) = (self.clock.to().w, self.clock.to().h);
                self.clock.be(Shape { w, h, ..self.status.now() })?;
                self.clock.appear()?;
            }
        }
        self.lay()
    }

    pub fn is_fresh(&self) -> bool {
        self.tab().is_some_and(|tab| !tab.fresh.is_empty())
    }

    /// The looks of its glasses are these from now on.
    pub(in crate::bar) fn tab_looks(&self) -> Result<()> {
        let Some(tab) = self.tab() else { return Ok(()) };
        let own = tab.parts.iter().filter(|hook| !tab.shed[hook.part as usize]).map(|hook| self.glasses()[hook.part as usize]);
        let offer = tab.offer.as_ref().map(|offer| &offer.glass);
        own.chain(tab.grounds.iter().map(|ground| &ground.1)).chain(offer).try_for_each(|glass| glass.look(&self.screen, self.look))
    }

    /// One of its parts was pulled, and is in the hand of the bar it is of from now on.
    pub fn is_given(&mut self) -> Result<()> {
        self.hand = None;
        self.offer_away()?;
        self.press(None)?;
        self.lay()
    }

    /// It goes where it is: its pills are in the hand, or back in the row, or on another; and if it was a bar, that goes under its edge. To be kept until it has faded.
    pub fn tab_leaves(&mut self) -> Result<()> {
        (self.away.over, self.hand) = (true, None);
        self.screen.listen(false);
        self.glasses().into_iter().try_for_each(|glass| glass.fade(0.0))?;
        self.offer_away()?;
        if self.base.is_some() {
            self.lay_base()?;
        }
        let Some(tab) = self.tab() else { return Ok(()) };
        tab.lines.iter().try_for_each(|line| line.fade(0.0))?;
        tab.grounds.iter().try_for_each(|ground| ground.1.fade(0.0))
    }

    // ---- The bar it is of

    /// The pills of what is hooked, or no longer, go out of sight and come back to it. The first step of laying the bar out.
    pub(in crate::bar) fn turn_off(&mut self) -> Result<()> {
        for (n, (part, _)) in Part::ALL.into_iter().enumerate() {
            let off = self.hooked(part) || part == Part::Clock && self.joined() && self.hooked(Part::Status);
            if std::mem::replace(&mut self.hooks.off[n], off) == off {
                continue;
            }
            let (glass, seen) = (self.glasses()[n], self.said.is_some() && !self.out());
            if off {
                let from = seen.then(|| (part, glass.now()));
                glass.fade(0.0)?;
                if !(part == Part::Clock && self.joined()) {
                    self.hooks.from = from;
                }
            } else {
                glass.fade(1.0)?;
                if !self.flat() && !(part == Part::Clock && self.joined()) {
                    glass.look(&self.screen, self.look)?;
                }
            }
        }
        Ok(())
    }

    /// The tab of that part is on its way to `to`: its pill goes there with it, out of sight by then, and waits there to be back.
    /// Where it is now, if it was to be seen.
    pub fn gives(&mut self, part: Part, to: Shape) -> Result<Option<Shape>> {
        let swing = Swing::slow(HOOKS);
        self.glasses()[part as usize].go_as(to, swing)?;
        if part == Part::Status && self.joined() {
            self.clock.go_as(to, swing)?;
        }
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

    fn spread_part(&self, part: Part) -> Result<()> {
        widget_of(part).map_or(Ok(()), |widget| self.spread(widget, |_| false))
    }

    /// How long its pill is, shut, in the row or not.
    fn part_long(&self, part: Part) -> f32 {
        match (part, widget_of(part)) {
            (_, Some(widget)) => self.widget_wide(widget) + 2.0 * self.ends(),
            (Part::Pill, _) => self.pill_long(),
            (Part::Status, _) => self.status_long(),
            (Part::Clock, _) => self.flat.as_ref().map_or_else(|| self.clock_long(), |flat| flat.clock),
            _ => 0.0,
        }
    }

    fn pill_size(&self, part: Part) -> (f32, f32) {
        self.pair((self.part_long(part), self.px(self.high())))
    }

    /// Its pill is seen, or not: with the clock, if that is in it.
    fn part_fades(&self, part: Part, to: f32) -> Result<()> {
        self.glasses()[part as usize].fade(to)?;
        if part == Part::Status && self.joined() { self.clock.fade(to) } else { Ok(()) }
    }

    /// Its pill is over all the rest: and over that the clock, if that is in it.
    pub(in crate::bar) fn part_rises(&self, part: Part) -> Result<()> {
        self.glasses()[part as usize].raise()?;
        if part == Part::Status && self.joined() { self.clock.raise() } else { Ok(()) }
    }

    /// How big it is in the hand, off the row: only the first of what it says.
    fn small_size(&self, part: Part) -> (f32, f32) {
        let (long, high) = self.pair(self.pill_size(part));
        let first = widget_of(part).and_then(|widget| self.widgets[widget as usize].first()).map_or(long, |first| first + 2.0 * self.ends());
        self.pair((first.min(long), high))
    }

    /// And its tab at that edge, along it and off it: near enough, where it is told in another way than here.
    fn tab_size(&self, part: Part, edge: Edge) -> (f32, f32) {
        let high = self.px(standing::high(None, false, edge.stands()));
        let long = match widget_of(part) {
            Some(widget) if edge.stands() != self.stands() => self.turned_long(widget),
            // (Down a side the pill is its face alone, and the time one part over the other.)
            None if edge.stands() && !self.stands() && part == Part::Pill => high,
            None if edge.stands() && !self.stands() && part == Part::Clock => self.px(TIME_DOWN),
            None if self.stands() && !edge.stands() && part != Part::Status => self.px(LYING),
            _ => self.pair(self.pill_size(part)).0,
        };
        (long, high)
    }

    /// The button is down on that part of the tab and the pointer has gone far enough: the bar's pill is to take its place in the hand.
    pub fn pulled(&self, (x, y): (f32, f32)) -> Option<Part> {
        let far = self.px(lumbak_core::order::TRAVEL);
        self.pressed_at().filter(|from| self.is_tab() && self.movable() && (x - from.0).hypot(y - from.1) >= far)?;
        self.pressed_part()
    }

    /// Its tab, which is at `from`, was pulled: its pill is in the hand from now on. False: it can't be now.
    pub fn takes(&mut self, painter: &Painter, part: Part, from: Shape, at: (f32, f32)) -> Result<bool> {
        if !self.can_take(part) || !self.hooked(part) {
            return Ok(false);
        }
        self.glasses()[part as usize].be(from)?;
        let (w, h) = self.pill_size(part);
        self.hand = Some(Hand::of(part, (self.order(), self.cuts()), self.pair((w, h)).0 / 2.0, self.along_at(at.0, at.1)));
        if !self.flat() {
            self.loosen(painter)?;
        }
        self.haul_free(painter, at)?;
        Ok(true)
    }

    /// What is in the hand goes with the pointer: along the bar, or off it if it is a pill that can be hooked and is taken far enough.
    pub fn haul_to(&mut self, painter: &Painter, at: (f32, f32)) -> Result<Option<(usize, usize)>> {
        let passed = self.haul_there(painter, at)?;
        let free = self.held_part().is_some_and(|part| self.can_leave(part)) && !self.off_row().is_some_and(|free| free.stuck);
        if !free {
            self.hint_away()?;
        } else if !std::mem::replace(&mut self.hooks.hinted, true) {
            self.hooks.hint = Some(self.hint(painter, (hint::LEARNT.get() < hint::ENOUGH).then(|| self.free_corner(self.px(20.0))))?);
            // (What is in the hand is over it.)
            self.hooks.shell.as_ref().map_or(Ok(()), Glass::raise)?;
            self.held_part().map_or(Ok(()), |part| self.part_rises(part))?;
        }
        Ok(passed)
    }

    /// What told where it can go is over.
    fn hint_away(&mut self) -> Result<()> {
        let Some(hint) = self.hooks.hint.take() else { return Ok(()) };
        hint.leave()?;
        self.bin(hint);
        Ok(())
    }

    /// Nothing is in the hand any more: the next one may be told of again.
    pub(in crate::bar) fn hint_ends(&mut self) -> Result<()> {
        self.hooks.hinted = false;
        self.hint_away()
    }

    fn haul_there(&mut self, painter: &Painter, at: (f32, f32)) -> Result<Option<(usize, usize)>> {
        self.take_off(at);
        if let Some(part) = self.held_part().filter(|part| self.can_leave(*part)) {
            let row = self.screen.deep() - self.px(self.lift) - self.px(self.high()) / 2.0;
            let (off, was) = (row - self.screen.point(at).1, self.off_row().is_some());
            if off > self.px(if was { BACK } else { LEAVES }) {
                return self.haul_free(painter, at).map(|()| None);
            }
            self.set_up(off.max(0.0));
            if was {
                self.set_free(None);
                self.unfree(part)?;
            }
            // (As Windows has it, a bar has one order: in its row it stays where it is.)
            if self.flat() {
                return if was { self.lay().map(|()| None) } else { Ok(None) };
            }
            let passed = self.haul(painter, self.along_at(at.0, at.1))?;
            if let Some(at) = self.lifted(part as usize, self.shapes()[part as usize]) {
                self.glasses()[part as usize].hold_at(at)?;
                self.lay()?;
            }
            return Ok(passed);
        }
        // (As Windows has it, a bar's parts stay in their places: one is taken only by going off it.)
        if let Some(from) = self.pressed_at().filter(|_| self.flat()) {
            let up = self.screen.point(from).1 - self.screen.point(at).1;
            if up <= self.px(LEAVES) || !self.taken_off() {
                return Ok(None);
            }
            return self.haul_free(painter, at).map(|()| None);
        }
        self.haul(painter, self.along_at(at.0, at.1))
    }

    fn haul_free(&mut self, painter: &Painter, (x, y): (f32, f32)) -> Result<()> {
        let Some(part) = self.held_part() else { return Ok(()) };
        // (What it was: in the row, in the hand, or stuck to an edge.)
        let (was, since) = self.off_row().map_or((None, Instant::now()), |free| (Some(free.aim.filter(|_| free.stuck)), free.since));
        let (size, of) = (self.screen.size(), self.chosen.hook_sections);
        let aim = hook::aims((x, y), size, self.screen.edge).map(|(edge, far)| {
            let (long, keep, along) = (edge.pair(size).0, self.keeps(edge), edge.pair((x, y)).0);
            let own = hook::middle(hook::section((along - keep.0) / (long - keep.0 - keep.1), of), of);
            // (Over what is already one piece it is of that one, however far that goes out of its section.)
            let there = self.hooks.near.iter().filter(|spot| spot.hook.edge == edge).collect::<Vec<_>>();
            let over = there.chunk_by(|a, b| a.hook.place == b.hook.place).find(|run| run[0].from <= along && along < run[run.len() - 1].end());
            let place = over.filter(|run| run.iter().any(|spot| spot.hook.part != part)).map_or(own, |run| run[0].hook.place);
            (Hook { part, edge, place }, far)
        });
        let before = aim.and_then(|(aim, _)| {
            let along = aim.edge.pair((x, y)).0;
            self.hooks.near.iter().filter(|spot| spot.hook.part != part && (spot.hook.edge, spot.hook.place) == (aim.edge, aim.place)).find(|spot| along < spot.from + spot.long / 2.0).map(|spot| spot.hook.part)
        });
        let stuck = aim.filter(|aim| aim.1 < self.px(if was.flatten().is_some() { FAR } else { NEAR })).map(|aim| aim.0);
        let aim = aim.map(|aim| aim.0);
        let at = match stuck {
            Some(hook) => self.spot(hook, self.keeps(hook.edge), self.tab_size(part, hook.edge)),
            None => {
                let (w, h) = self.small_size(part);
                let place = |v: f32, own: f32, all: f32| (v - own / 2.0).clamp(0.0, (all - own).max(0.0)).round();
                Shape { x: place(x, w, size.0), y: place(y, h, size.1), w, h, r: self.free_corner(w.min(h) / 2.0) }
            }
        };
        let let_go = was.flatten().is_some() && stuck.is_none();
        let since = if let_go { Instant::now() } else { since };
        self.set_free(Some(Free { at, since, aim, before, stuck: stuck.is_some() }));
        if was.is_none() {
            self.spread_part(part)?;
            self.zones_away()?;
            self.glasses()[part as usize].go_as(at, Swing::slow(CATCHES))?; // (first: laid out it is told to go there as any other)
            self.lay()?; // the row closes in
        }
        let glass = self.glasses()[part as usize];
        match stuck {
            Some(hook) if was.flatten().is_some_and(|was| was.edge == hook.edge) => glass.hold_at(at)?,
            // The tab comes out of it (`hooks::settle`), and it is under that, out of sight, for when it is pulled.
            Some(_) => {
                let from = glass.now();
                self.part_fades(part, 0.0)?;
                self.hooks.from = Some((part, from));
                self.shell_goes(at, Swing::slow(HOOKS))?;
            }
            None => {
                if was.is_none() || let_go {
                    self.part_fades(part, 1.0)?;
                    if let Some(ground) = self.base.as_ref().map(|base| &base.ground).or(self.flat.as_ref().map(|flat| &flat.ground)) {
                        let shell = ground.another_new(&self.screen, glass.now(), TINT)?;
                        shell.look(&self.screen, self.look)?;
                        shell.appear()?;
                        self.hooks.shell = Some(shell);
                    }
                    self.part_rises(part)?;
                }
                let clock = (part == Part::Status && self.joined()).then(|| (&self.clock, self.clock_of(at)));
                let own = [Some(self.glasses()[part as usize]), self.hooks.shell.as_ref()].into_iter().flatten().map(|glass| (glass, at));
                for (glass, at) in own.chain(clock) {
                    if since.elapsed() < SHRINKS { glass.go_as(at, Swing::slow(CATCHES))? } else { glass.hold_at(at)? }
                }
            }
        }
        self.point_out(painter, aim, stuck.is_some())
    }

    /// It is in the hand no more, or back in the row: what showed where it could go leaves.
    pub(in crate::bar) fn unfree(&mut self, part: Part) -> Result<()> {
        if let Some((_, line)) = self.hooks.line.take() {
            line.fade(0.0)?;
            self.bin(line);
        }
        self.spread_part(part)?;
        // (Hooked, it goes with its pill: `gives`.)
        if self.hooked(part) {
            return Ok(());
        }
        self.part_fades(part, 1.0)?;
        self.shell_goes(self.shapes()[part as usize], Swing::alone())
    }

    /// The line at the edge it would go to, in its section. Not once it is there.
    fn point_out(&mut self, painter: &Painter, aim: Option<Hook>, stuck: bool) -> Result<()> {
        if let Some((_, line)) = self.hooks.line.take_if(|line| aim.is_none_or(|aim| aim.edge != line.0)) {
            line.show(0.0, 120)?;
            self.bin(line);
        }
        let Some(aim) = aim else { return Ok(()) };
        let long = self.tab_size(aim.part, aim.edge).0;
        let at = Shape { r: self.px(LINE) / 2.0, ..self.spot(aim, self.keeps(aim.edge), (long, self.px(LINE))) };
        match &self.hooks.line {
            Some((_, line)) if line.to() != at => line.go(at)?,
            Some(_) => {}
            None => {
                let line = Plate::new(painter, at, self.lit(true))?.hidden()?;
                self.screen.over(line.visual())?;
                self.hooks.line = Some((aim.edge, line));
            }
        }
        let Some((_, line)) = &self.hooks.line else { return Ok(()) };
        let seen = f32::from(u8::from(!stuck));
        if line.seen() == seen { Ok(()) } else { line.show(seen, 140) }
    }
}

#[cfg(test)]
mod tests {
    use crate::bar::row::arrange::Dropped;
    use crate::bar::seen::{SIZE, Seen};
    use super::*;
    use crate::acts::hooks;
    use lumbak_core::settings::{Glass as Kind, News};
    use lumbak_platform::status;

    /// The bar and what is hooked of it, as the program has them, on a monitor that isn't there.
    struct Trial {
        t: Seen,
        tabs: Vec<Bar>,
        sound: Sound,
        name: String,
        shots: usize,
        part: Part,
    }

    impl Trial {
        fn new(chosen: Settings, part: Part, name: &str) -> Result<Trial> {
            let mut t = Seen::with(Settings { widgets: vec![Widget::Load], ..chosen }, 1.0)?;
            // (The windows of the tabs are to be where nobody sees them either.)
            t.bar.screen.rect = RECT { left: -30_000, top: -30_000, right: SIZE.0 - 30_000, bottom: SIZE.1 - 30_000 };
            t.bar.look(if t.bar.chosen.islands_glass == Kind::Liquid { Look::Liquid } else { Look::Glass })?;
            t.wall.paint(|dc| {
                let all = Shape { x: 0.0, y: 0.0, w: SIZE.0 as f32, h: SIZE.1 as f32, r: 0.0 };
                let c = |v: u32| Color { A: 255, R: (v >> 16) as u8, G: (v >> 8) as u8, B: v as u8 };
                lumbak_compose::shaded(dc, all, &[(0.0, c(0x0E1024)), (0.45, c(0x3A2358)), (0.72, c(0x8A3F66)), (1.0, c(0x1B1530))])?;
                fill(dc, Shape { x: 180.0, y: 90.0, w: 560.0, h: 380.0, r: 10.0 }, c(0x17171C))?;
                fill(dc, Shape { x: 180.0, y: 90.0, w: 560.0, h: 34.0, r: 10.0 }, c(0x222229))
            })?;
            crate::accent::tell(&t.painter, &t.bar.chosen, true)?;
            let sound = Sound::new(&t.painter)?;
            let mut trial = Trial { t, tabs: Vec::new(), sound, name: name.into(), shots: 0, part };
            Self::tell(&mut [&mut trial.t.bar], &trial.t.painter, &mut trial.t.icons)?;
            trial.settle()?;
            Ok(trial)
        }

        /// What the loop tells the bars there are, when one is new.
        fn tell(bars: &mut [&mut Bar], painter: &Painter, icons: &mut Icons) -> Result<()> {
            let track = lumbak_core::pill::Track { title: "A made-up song".into(), artist: "Nobody".into(), app: String::new(), playing: true };
            let history = crate::feeds::load::Loads::made_up(|_| {}).history;
            for bar in bars {
                bar.tell("12:34")?;
                bar.busy(painter, &history, &[])?;
                bar.sign(painter, Default::default(), "\u{E701}\u{E995}\u{E83F}")?;
                bar.say(&Face::Media(track.clone()), icons, None)?;
                bar.heard(painter, icons, &[&Seen::app(1)], 1)?;
            }
            Ok(())
        }

        /// The panel of that part, open on the tab, as a click there has it.
        fn open(&mut self) -> Result<()> {
            let (tab, painter) = (&mut self.tabs[0], &self.t.painter);
            let home = crate::bar::row::joined::tests::day(12);
            let panel = match self.part {
                Part::Pill => {
                    tab.head(painter, &home, &mut self.t.icons)?;
                    Panel::Home
                }
                Part::Status => {
                    let network = status::Network { kind: status::NetworkKind::Wifi { bars: 4 }, internet: true, name: "Home".into() };
                    tab.days(&home)?;
                    tab.quick(painter, &Quick { sound: Some(('\u{E767}', 30)), outputs: &[], apps: None, screens: &[], state: Default::default(), network: &network, devices: &[], battery: None, known: true, leaving: false })?;
                    Panel::Quick
                }
                Part::Clock => {
                    tab.aside(painter, Panel::Month, &home, &mut self.t.icons)?;
                    Panel::Month
                }
                _ => Panel::Widget(widget_of(self.part).unwrap()),
            };
            tab.open(Some(panel))?;
            if self.part == Part::Load { tab.busy(painter, &crate::feeds::load::Loads::made_up(|_| {}).history, &[]) } else { Ok(()) }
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
                Self::tell(&mut bars.iter_mut().collect::<Vec<_>>(), &self.t.painter, &mut self.t.icons)?;
                hooks::come(&mut bars)?;
            }
            self.tabs = bars.split_off(1);
            for tab in &self.tabs {
                assert!(unsafe { windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(tab.screen.input()) }.as_bool(), "it takes the pointer");
            }
            self.t.bar = bars.remove(0);
            Ok(())
        }

        /// Pictures of it all, for somebody to look at.
        fn film(&mut self, what: &str, times: &[u64]) -> Result<()> {
            if std::env::var_os("LUMBAK_SHOTS").is_none() {
                return Ok(());
            }
            // (Under what dims the screen, as a desktop is.)
            let wall = self.t.wall.visual();
            wall.Parent()?.Children()?.Remove(wall)?;
            self.t.bar.screen.under(wall)?;
            let screens: Vec<&Screen> = std::iter::once(&self.t.bar.screen).chain(self.tabs.iter().map(|tab| &tab.screen)).collect();
            for (shot, ms) in lumbak_compose::shots(&self.t.painter, &screens, times)?.iter().zip(times) {
                shot.keep(&format!("hook-{}-{:02}-{what}-{ms:03}", self.name, self.shots)).map_err(windows::core::Error::from)?;
            }
            self.shots += 1;
            Ok(())
        }

        fn take(&mut self) -> Result<()> {
            let at = self.t.bar.shapes()[self.part as usize];
            let (x, y) = (at.x + at.w / 2.0, at.y + at.h / 2.0);
            self.t.bar.grasp(x, y);
            let (dx, dy) = self.t.bar.screen.edge.towards(-20.0);
            self.t.bar.haul_to(&self.t.painter, (x + dx, y + dy))?;
            self.film("taken", &[40])?;
            Ok(())
        }

        fn haul(&mut self, at: (f32, f32)) -> Result<()> {
            self.t.bar.haul_to(&self.t.painter, at)?;
            self.settle()
        }
    }

    /// Each time one is taken the edges it can go to are lit; and only the first times, until it has been hooked, is that said in words too.
    #[test]
    fn the_edges_are_lit_each_time_one_is_taken() -> Result<()> {
        for learnt in [0, hint::ENOUGH] {
            hint::LEARNT.set(learnt);
            let mut trial = Trial::new(Settings::default(), Part::Pill, &format!("edges-{learnt}"))?;
            trial.take()?;
            assert_eq!(trial.t.bar.hooks.hint.as_ref().map(hint::Hint::is), Some((learnt == 0, 3)));
            trial.film("lit", &[400])?;
            _ = trial.t.bar.let_go()?;
            assert!(trial.t.bar.hooks.hint.is_none());
        }
        hint::LEARNT.set(0);
        Ok(())
    }

    /// With the time in the tray's pill, it is seen there while that is dragged along the row, and where it is let go.
    #[test]
    fn the_time_stays_over_the_pill_it_is_in() -> Result<()> {
        for learnt in [0, hint::ENOUGH] {
            hint::LEARNT.set(learnt);
            let mut trial = Trial::new(Settings { clock_in_status: true, notifications: News::Clock, ..Settings::default() }, Part::Status, &format!("time-{learnt}"))?;
            let written = |trial: &Trial| -> Result<usize> {
                let (shot, at) = (lumbak_compose::shot(&trial.t.bar.screen, 600)?, trial.t.bar.clock.to());
                let across = |y| (at.x as i32..(at.x + at.w) as i32).map(move |x| (x, y));
                Ok((at.y as i32..(at.y + at.h) as i32).flat_map(across).filter(|(x, y)| shot.at(*x, *y)[..3].iter().all(|c| *c > 200)).count())
            };
            assert!(trial.t.bar.joined());
            let was = written(&trial)?;
            assert!(was > 40, "{was}");
            trial.take()?;
            _ = trial.t.bar.let_go()?;
            trial.settle()?;
            let now = written(&trial)?;
            assert!(now * 10 > was * 9, "{learnt}: {now} of {was}");
        }
        hint::LEARNT.set(0);
        Ok(())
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
    fn there_and_back(part: Part, look: Style, glass: Kind, position: Edge) -> Result<()> {
        let mut trial = Trial::new(Settings { accent: lumbak_core::accent::Accent::parse("#A060F0"), corners: if look == Style::Base { 5 } else { 20 }, load_look: if look == Style::Base { lumbak_core::settings::ValueLook::Rings } else { Default::default() }, look, islands_glass: glass, position, clock_in_status: part == Part::Status && look == Style::Base, notifications: News::Clock, ..Settings::default() }, part, &format!("{part:?}-{look:?}-{glass:?}-{position:?}"))?;
        let own = trial.t.bar.shapes()[part as usize];
        trial.film("bar", &[500])?;
        trial.take()?;
        let mut first = true;
        for edge in Edge::ALL.into_iter().filter(|edge| *edge != position) {
            if !std::mem::take(&mut first) {
                // (Pulled off the edge it is at.)
                let tab = &trial.tabs[0];
                let from = tab.tab_at(part);
                assert!(tab.tab_holds(part));
                let at = (from.x + from.w / 2.0, from.y + from.h / 2.0);
                assert!(trial.t.bar.takes(&trial.t.painter, part, from, at)?);
                trial.tabs[0].is_given()?;
                trial.settle()?;
                assert_eq!((trial.tabs.len(), trial.tabs[0].tab_at(part)), (1, from), "by its edge it is still there");
            }
            trial.haul((SIZE.0 as f32 / 2.0, SIZE.1 as f32 / 2.0))?;
            assert!(trial.tabs.is_empty(), "in the middle it is in the hand");
            trial.film(&format!("to-{edge:?}"), &[30, 90, 350])?;
            let (x, y) = near(edge);
            let (dx, dy) = edge.towards(-140.0);
            trial.haul((x + dx, y + dy))?;
            trial.film(&format!("nears-{edge:?}"), &[400])?;
            let (along, _) = edge.pair((-250.0, -150.0));
            let first = if edge.stands() { (x, y - 150.0) } else { (x + along, y) };
            trial.haul(first)?;
            trial.film(&format!("sticks-{edge:?}"), &[20, 60, 110, 180, 400])?;
            let there = trial.tabs[0].tab_at(part);
            trial.haul((x, y))?;
            assert!(trial.tabs.len() == 1 && trial.tabs[0].tab_at(part) != there, "along its edge it is the same that goes");
            trial.film(&format!("along-{edge:?}"), &[60, 120, 400])?;
            let Some(Dropped::Hook(hook, _)) = trial.t.bar.let_go()? else { panic!("it hooks to {edge:?}") };
            assert_eq!((hook.edge, hook.place), (edge, hook::WHOLE / 2));
            trial.settle()?;
            assert_eq!(trial.tabs.len(), 1);
            let at = trial.tabs[0].tab_at(part);
            let on = trial.tabs[0].screen.lay(at);
            assert_eq!(on.y + on.h, trial.tabs[0].screen.deep(), "{look:?} {edge:?}: it is against its edge");
            assert!(trial.t.bar.is_off(part as usize) && on.w > 0.0);
            trial.open()?;
            trial.film(&format!("open-{edge:?}"), &[60, 700])?;
            let on = trial.tabs[0].screen.lay(trial.tabs[0].tab_at(part));
            assert_eq!(on.y + on.h, trial.tabs[0].screen.deep(), "{look:?} {edge:?}: its panel too");
            assert!(on.h > 100.0);
            let middle = (at.x + at.w / 2.0, at.y + at.h / 2.0);
            assert!(trial.tabs[0].on_row(middle), "{look:?} {edge:?}: a click where it was shuts it");
            trial.tabs[0].open(None)?;
            trial.film(&format!("shut-{edge:?}"), &[600])?;
            assert_eq!(trial.tabs[0].tab_at(part), at);
        }
        let tab = &trial.tabs[0];
        let from = tab.tab_at(part);
        assert!(trial.t.bar.takes(&trial.t.painter, part, from, (from.x, from.y))?);
        trial.tabs[0].is_given()?;
        trial.haul((own.x + own.w / 2.0, own.y + own.h / 2.0))?;
        trial.film("back-in-hand", &[250])?;
        assert!(matches!(trial.t.bar.let_go()?, Some(Dropped::Part(..))));
        trial.settle()?;
        trial.film("back", &[700])?;
        assert!(trial.tabs.is_empty() && trial.t.bar.chosen.hooks.is_empty() && !trial.t.bar.is_off(part as usize));
        assert_eq!(trial.t.bar.shapes()[part as usize], own);
        Ok(())
    }

    #[test]
    fn a_widget_goes_from_edge_to_edge_and_back() -> Result<()> {
        there_and_back(Part::Load, Style::Islands, Kind::Blur, Edge::Bottom)
    }

    #[test]
    fn so_does_the_main_pill() -> Result<()> {
        there_and_back(Part::Pill, Style::Islands, Kind::Blur, Edge::Bottom)?;
        there_and_back(Part::Pill, Style::Base, Kind::Blur, Edge::Left)
    }

    #[test]
    fn so_does_the_tray_with_the_time_or_without() -> Result<()> {
        there_and_back(Part::Status, Style::Islands, Kind::Blur, Edge::Bottom)?;
        there_and_back(Part::Status, Style::Base, Kind::Blur, Edge::Bottom)
    }

    #[test]
    fn and_the_clock() -> Result<()> {
        there_and_back(Part::Clock, Style::Islands, Kind::Blur, Edge::Bottom)?;
        there_and_back(Part::Clock, Style::Islands, Kind::Blur, Edge::Right)
    }

    /// Of a bar as Windows has it they leave it too, and are as round as that is.
    #[test]
    fn and_of_a_bar_as_windows_has_it() -> Result<()> {
        there_and_back(Part::Load, Style::Windows10, Kind::Blur, Edge::Bottom)?;
        there_and_back(Part::Load, Style::Windows7, Kind::Blur, Edge::Bottom)?;
        there_and_back(Part::Clock, Style::Windows81, Kind::Blur, Edge::Top)?;
        there_and_back(Part::Status, Style::Windows10, Kind::Blur, Edge::Bottom)
    }

    #[test]
    fn and_from_one_bar() -> Result<()> {
        there_and_back(Part::Load, Style::Base, Kind::Blur, Edge::Bottom)
    }

    #[test]
    fn and_from_a_side() -> Result<()> {
        there_and_back(Part::Load, Style::Islands, Kind::Liquid, Edge::Left)
    }

    fn hook(part: Part, edge: Edge, section: u8) -> Hook {
        Hook { part, edge, place: hook::middle(section, 5) }
    }

    /// Along its edge, where each is: no one is over another, nor past the ends.
    fn apart(tab: &Bar) -> Vec<(Part, f32, f32)> {
        let spots = tab.spots_of();
        assert!(spots.windows(2).all(|two| two[0].end() <= two[1].from), "{spots:?}");
        assert!(spots.first().is_none_or(|one| one.from >= 0.0) && spots.last().is_none_or(|one| one.end() <= tab.screen.long()), "{spots:?}");
        spots.iter().map(|spot| (spot.hook.part, spot.from, spot.end())).collect()
    }

    /// Hooked beside each other they never are over one another, at any edge and with any of them; those of one section are one piece.
    #[test]
    fn none_is_over_another_and_a_section_is_one_piece() -> Result<()> {
        for edge in [Edge::Top, Edge::Left, Edge::Right] {
            let hooks = vec![hook(Part::Status, edge, 2), hook(Part::Pill, edge, 3), hook(Part::Clock, edge, 2), hook(Part::Load, edge, 2)];
            let mut trial = Trial::new(Settings { hooks, ..Settings::default() }, Part::Load, &format!("together-{edge:?}"))?;
            assert_eq!(trial.tabs.len(), 1, "one for each edge");
            let there = apart(&trial.tabs[0]);
            assert_eq!(there.iter().map(|one| one.0).collect::<Vec<_>>(), [Part::Status, Part::Clock, Part::Load, Part::Pill]);
            let near = trial.t.bar.px(TOGETHER);
            assert!(there[1].1 - there[0].2 <= near + 1.0 && there[2].1 - there[1].2 <= near + 1.0 && there[3].1 - there[2].2 >= trial.t.bar.px(APART) - 1.0, "{there:?}");
            let tab = |trial: &Trial| (trial.tabs[0].tab().unwrap().grounds.len(), trial.tabs[0].tab().unwrap().shed);
            let (grounds, shed) = tab(&trial);
            assert!(grounds == 1 && shed[Part::Load as usize] && shed[Part::Clock as usize] && !shed[Part::Pill as usize]);
            trial.film("there", &[600])?;
            // What says what a thing is comes out of it, and isn't over it.
            let tab = &trial.tabs[0];
            for on in [Hit::System, Hit::Clock, Hit::Pill, Hit::Widget(Widget::Load)] {
                let tip = tab.screen.lay(tab.peek_at(on, (90.0, 28.0, 8.0)));
                assert!(tip.y + tip.h <= tab.screen.deep() - tab.px(tab.high()) && tip.y > 0.0, "{edge:?}: {tip:?}");
            }
            // Its panel is all of the piece; and what is one with it is back after.
            let shut = trial.tabs[0].shapes();
            trial.open()?;
            trial.film("open", &[60, 700])?;
            let ground = trial.tabs[0].tab().unwrap().grounds[0].1.to();
            assert_eq!(ground, trial.tabs[0].tab_at(Part::Load));
            assert!(trial.tabs[0].run(trial.tabs[0].tab_at(Part::Clock)).1 == 0.0);
            trial.tabs[0].open(None)?;
            assert_eq!(trial.tabs[0].shapes(), shut);
            trial.film("shut", &[80, 600])?;
        }
        Ok(())
    }

    /// One taken onto another is one with it, before it or after as the pointer is; and it comes out of it again.
    #[test]
    fn one_let_go_on_another_is_joined_to_it() -> Result<()> {
        let mut trial = Trial::new(Settings { hooks: vec![hook(Part::Status, Edge::Right, 2)], ..Settings::default() }, Part::Load, "joins")?;
        let (w, h) = (SIZE.0 as f32, SIZE.1 as f32);
        trial.take()?;
        trial.haul((w / 2.0, h / 2.0))?;
        let on = trial.tabs[0].tab_at(Part::Status);
        for (y, order) in [(on.y + 8.0, [Part::Load, Part::Status]), (on.y + on.h + 30.0, [Part::Status, Part::Load])] {
            trial.haul((w - 30.0, y))?;
            trial.film("on-it", &[60, 140, 500])?;
            for _ in 0..4 {
                trial.haul((w - 30.0, y))?;
                assert_eq!(apart(&trial.tabs[0]).iter().map(|one| one.0).collect::<Vec<_>>(), order, "it stays, with the pointer still");
            }
        }
        let Some(Dropped::Hook(to, before)) = trial.t.bar.let_go()? else { panic!("it is hooked") };
        assert_eq!((to, before), (hook(Part::Load, Edge::Right, 2), None));
        trial.settle()?;
        assert_eq!(trial.t.bar.chosen.hooks.iter().map(|hook| hook.part).collect::<Vec<_>>(), [Part::Status, Part::Load]);
        assert_eq!(trial.tabs[0].tab().unwrap().grounds.len(), 1);
        let from = trial.tabs[0].tab_at(Part::Load);
        assert!(trial.t.bar.takes(&trial.t.painter, Part::Load, from, (from.x + 5.0, from.y + 5.0))?);
        trial.tabs[0].is_given()?;
        trial.settle()?;
        assert_eq!(trial.tabs[0].tab_at(Part::Load), from);
        trial.haul((w / 2.0, h / 2.0))?;
        trial.film("out-of-it", &[60, 400])?;
        assert!(trial.tabs[0].tab().unwrap().grounds.is_empty() && !trial.tabs[0].tab_holds(Part::Load) && trial.tabs[0].tab_at(Part::Status) == on);
        Ok(())
    }

    /// At the edge that faces the bar's they may be on a bar too: from end to end, with its strip; and no longer.
    #[test]
    fn what_faces_the_bar_may_be_on_a_bar_too() -> Result<()> {
        for (look, corners) in [(Style::Base, 5), (Style::Islands, 20), (Style::Windows10, 20)] {
            for position in [Edge::Bottom, Edge::Top] {
                let to = position.across();
                let hooks = vec![hook(Part::Load, to, 0), hook(Part::Pill, to, 2), hook(Part::Status, to, 4), hook(Part::Clock, to, 4)];
                let mut trial = Trial::new(Settings { look, corners, position, hooks, ..Settings::default() }, Part::Load, &format!("far-{look:?}-{position:?}"))?;
                trial.film("before", &[500])?;
                // The button, while the pointer is on them; and it stays on the way to it.
                let on = trial.tabs[0].tab_at(Part::Load);
                trial.tabs[0].point(Some((on.x + on.w / 2.0, on.y + on.h / 2.0)))?;
                trial.film("offer", &[60, 500])?;
                let reach = trial.tabs[0].offer_reach().expect("it is offered");
                let way = (on.x + on.w + 2.0, on.y + on.h / 2.0);
                assert!(reach.has(way.0, way.1) && trial.tabs[0].hit(way.0, way.1) != Some(Hit::Far));
                trial.tabs[0].point(Some(way))?;
                let button = (reach.x + reach.w - 20.0, reach.y + reach.h / 2.0);
                trial.tabs[0].point(Some(button))?;
                assert!(trial.tabs[0].hit(button.0, button.1) == Some(Hit::Far));
                trial.tabs[0].point(None)?;
                assert!(trial.tabs[0].offer_reach().is_none());

                let far = Settings { far_bar: true, ..trial.t.bar.chosen.clone() };
                trial.t.bar.set(&far)?;
                trial.settle()?;
                trial.film("made", &[40, 120, 600])?;
                assert_eq!((trial.tabs.len(), trial.tabs[0].tab_edge()), (1, Some((to, true))));
                let (tab, long) = (&trial.tabs[0], trial.t.bar.screen.long());
                let there = apart(tab);
                let air = if look == Style::Islands { tab.px(GAP) } else { 0.0 };
                assert!(there[0].1 == air && there.last().unwrap().2 == long - air && tab.thickness() == trial.t.bar.thickness().max(tab.px(tab.high()) as i32), "{look:?}: {there:?}");
                assert!(tab.base.is_some() == (look != Style::Islands) && tab.offer_reach().is_none());
                trial.open()?;
                trial.film("open", &[700])?;
                trial.tabs[0].open(None)?;
                let near = Settings { far_bar: false, ..trial.t.bar.chosen.clone() };
                trial.t.bar.set(&near)?;
                trial.settle()?;
                trial.film("unmade", &[60, 600])?;
                assert_eq!((trial.tabs.len(), trial.tabs[0].tab_edge()), (1, Some((to, false))));
            }
        }
        Ok(())
    }

    /// Esc with it in the hand leaves everything as it was, and with the bar locked it can't be taken.
    #[test]
    fn it_goes_back_with_esc_and_stays_when_locked() -> Result<()> {
        let mut trial = Trial::new(Settings::default(), Part::Load, "esc")?;
        let own = trial.t.bar.shapes()[Part::Load as usize];
        trial.take()?;
        trial.haul(near(Edge::Right))?;
        assert!(trial.t.bar.is_gone(Part::Load));
        trial.t.bar.hand_back()?;
        assert_eq!((trial.t.bar.shapes()[Part::Load as usize], trial.t.bar.chosen.hooks.len()), (own, 0));
        trial.t.bar.let_go()?;
        let hook = Hook { part: Part::Load, edge: Edge::Right, place: 3000 };
        let locked = Settings { lock_bar: true, hooks: vec![hook], ..trial.t.bar.chosen.clone() };
        trial.t.bar.set(&locked)?;
        trial.settle()?;
        assert_eq!(trial.tabs[0].spots_of()[0].hook, trial.t.bar.chosen.hooked(Part::Load).unwrap());
        let from = trial.tabs[0].tab_at(Part::Load);
        assert!(!trial.t.bar.takes(&trial.t.painter, Part::Load, from, (from.x, from.y))?);
        Ok(())
    }
}
