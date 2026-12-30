//! The switcher as a carousel: the windows' live pictures stacked in depth on nothing but the screen, the chosen one in
//! front; under it a pill with its icon and name, and where it is among the others. Where each goes is
//! `lumbak_core::deck`, and what takes it there `lumbak_compose::Deck`: one spring for all of them.
//!
//! Only the windows near the front have a picture: one more is made as it comes near, and those left behind go once
//! nothing moves. **It opens with the front one alone**, and the others come out from behind it one after another: each is a
//! window for Windows to wake and to load, and all of them at once took the first frames of the opening. Which is over which changes halfway, when nobody sees it ([`Carousel::settle`]).
//!
//! What is typed and the line of keys are the switcher's own, on a stage that shows nothing itself; here they get a glass
//! under each, for there may be anything behind them.
use lumbak_core::line_up::LineUp;
use super::*;
use lumbak_compose::{Deck, Digits, Leaf, Pose, Shade, Stamp};
use lumbak_core::deck::{self, NEAR};
use lumbak_core::edge::Edge;

// Logical px.
/// From the pictures to the pill, from this to the dots, and from those to the keys.
const GAPS: [f32; 3] = [20.0, 8.0, 12.0];
/// The pill: how high, what is at its ends, its icon and what is after it, and the longest name.
const PILL: f32 = 36.0;
const ENDS: f32 = 14.0;
const ICON: f32 = 20.0;
const AFTER: f32 = 9.0;
const NAME: f32 = 360.0;
/// The dots' pill and a dot of it; how long the chosen one is; and what is between two.
const FOOT: f32 = 16.0;
const DOT: f32 = 6.0;
const LONG: f32 = 18.0;
const APART: f32 = 6.0;
/// The same with a number in place of the dots, past so many windows.
const COUNT: f32 = 24.0;
const MANY: usize = 12;
/// Around the line of keys, over and under it.
const AROUND: f32 = 7.0;
/// The most of the monitor it takes across: there is no panel around it.
const ACROSS: f32 = 0.92;
/// A picture's corners and the shadow around it.
const CORNERS: f32 = 10.0;
const REACH: f32 = 22.0;

/// Under an icon where there is no picture.
const PLATE: Color = Color { A: 255, R: 32, G: 35, B: 46 };
/// A line of light along a picture's edge: two dark ones are told apart.
const RIM: Color = Color { A: 38, ..WHITE };
/// Under the X, which is over a picture of any colour.
const CROSSED: Color = Color { A: 190, R: 18, G: 20, B: 28 };
const DOTS: Color = Color { A: 110, ..WHITE };

/// How much lower it is when it opens. (Not smaller: big pictures that are a little bigger at every frame cost the compositor more than
/// it has, and some frames were not there in time.) And between one window that comes out from behind the front one and the next, ms.
const LOW: f32 = 18.0;
const FAN: u32 = 10;
/// How much bigger the chosen one gets as it is gone to, and how much of the way to its window it goes.
const INTO: f32 = 0.12;
/// Past so many places a window is let go of also while Tab is held down (what is seen is up to two behind).
const LOST: usize = 5;

/// How everything stands on the stage, px.
pub struct Plan {
    pub lay: Lay,
    /// Over the pictures, and how high the highest is.
    head: f32,
    tall: f32,
    /// How high they may be.
    high: f32,
}

/// A window near the front.
struct Page {
    window: isize,
    leaf: Leaf,
    face: Face,
    close: Surface,
    /// It is the one in front, and its X shows.
    front: bool,
    /// Under its picture. (Kept: it leaves when dropped.)
    _plate: Option<Plate>,
}

/// What there is under the pill for so many windows: the dots, the chosen one's last; or the number.
struct Foot {
    many: usize,
    glass: Glass,
    row: Surface,
    dots: Vec<Plate>,
    count: Option<Digits>,
}

pub struct Carousel {
    deck: Deck,
    shade: Shade,
    /// The line around a picture, and what darkens it.
    rim: Stamp,
    dark: Stamp,
    pages: Vec<Page>,
    /// How big each window that shows is in front.
    sizes: Vec<(f32, f32)>,
    high: f32,
    /// On the monitor: the middle of the one in front.
    middle: (f32, f32),
    pill: Glass,
    /// The names, the last of them over those that are leaving; and whose and what it says.
    names: Vec<Surface>,
    said: (Option<isize>, String),
    foot: Option<Foot>,
    /// Under the keys, and under what is typed.
    keys: Option<Glass>,
    field: Option<Glass>,
    /// It has just opened: not all of those near are there yet.
    opening: bool,
    /// When it last turned, while which is over which is still as it was before.
    turned: Option<Instant>,
}

/// How big each window that shows is on the screen.
fn windows(open: &Open, scale: f32) -> Vec<(f32, f32)> {
    open.list.cards().map(|card| wins::place(card.window).map_or((1280.0 * scale, 800.0 * scale), |p| ((p.right - p.left).max(1) as f32, (p.bottom - p.top).max(1) as f32))).collect()
}

/// The stage for those windows, on that bar's monitor.
pub fn plan(open: &Open, bar: &Bar) -> Plan {
    let (r, scale) = (bar.screen.rect, bar.screen.scale);
    let px = |v: f32| (v * scale).round();
    let most = ((r.right - r.left) as f32 * ACROSS, (r.bottom - r.top) as f32 * MOST.1);
    let most = if open.docked { bar.dock_most(most) } else { most };
    let head = px(switch::EDGE) + if open.takes.search { px(switch::FIND) } else { 0.0 };
    let foot = [GAPS[0], PILL, GAPS[1], COUNT, switch::EDGE].map(px).iter().sum::<f32>() + if open.how.keys { px(GAPS[2]) + px(KEY) } else { 0.0 };
    let windows = windows(open, scale);
    let high = deck::high(&windows, (most.0, (most.1 - head - foot).max(px(120.0))), open.how.size, scale);
    let tall = deck::sizes(&windows, high, scale).iter().map(|s| s.1).fold(0.0, f32::max);
    let lay = Lay { w: 2.0 * (most.0 / 2.0).floor(), h: head + tall + foot, ..Lay::default() };
    Plan { lay, head, tall, high }
}

/// A glass there, coming in as the switcher's own does.
fn pane(at: Shape, kit: &Kit) -> Result<Glass> {
    let mut glass = Glass::new(kit.engine, &kit.bar.screen, small(at), PANE)?;
    glass.edge = lumbak_core::edge::Edge::Bottom;
    // (These few small ones stay with the blur whatever the bar's look: each lens is a hundred parts the compositor goes through at
    // every frame, and here the pictures move at every one.)
    glass.appear()?;
    glass.go(at)?;
    Ok(glass)
}

/// And away, to be kept while it goes.
fn away(glass: Glass, kit: &mut Kit) -> Result<()> {
    glass.go(small(glass.to()))?;
    glass.fade(0.0)?;
    kit.bar.bin(glass);
    Ok(())
}

impl Carousel {
    /// On the stage that is at `at`, laid out as `plan` says.
    pub fn new(open: &Open, plan: &Plan, at: Shape, held: &Held, kit: &mut Kit) -> Result<Self> {
        let middle = (at.x + at.w / 2.0, at.y + plan.head + plan.tall / 2.0);
        let deck = Deck::new(kit.painter, middle, open.list.at() as f32, born(open.docked, kit.bar))?;
        kit.bar.screen.over(deck.visual())?;
        deck.fade(Some(0.0), 1.0)?;
        deck.stand(Pose::HOME, Swing::like(COMES))?;
        let top = at.y + plan.head + plan.tall + kit.px(GAPS[0]);
        let high = kit.px(PILL);
        // (Its width is the name's: `tell`.)
        let pill = pane(Shape { x: middle.0 - high / 2.0, y: top, w: high, h: high, r: open.round(PILL / 2.0, kit) }, kit)?;
        let shade = Shade::new(kit.painter, kit.px(REACH), 0.4, open.round(CORNERS, kit))?;
        let round = open.round(CORNERS, kit);
        let rim = Stamp::new(kit.painter, round, RIM, Some(kit.px(1.0).max(1.0)))?;
        let dark = Stamp::new(kit.painter, round, Color { A: 255, R: 0, G: 0, B: 0 }, None)?;
        let mut all = Carousel { deck, shade, rim, dark, pages: Vec::new(), sizes: Vec::new(), high: plan.high, middle, pill, names: Vec::new(), said: (None, String::new()), foot: None, keys: None, field: None, opening: true, turned: None };
        all.measure(open, kit);
        all.make(open, kit, (0, 1), 1.0)?;
        all.tell(open, kit)?;
        if let Some((_, line)) = &held.keys {
            let ((w, h), around) = (line.surface.size(), kit.px(AROUND));
            let (w, h) = (w as f32 + 2.0 * kit.px(ENDS), h as f32 + 2.0 * around);
            let y = at.y + at.h - kit.px(switch::EDGE) - h + around;
            all.keys = Some(pane(Shape { x: (middle.0 - w / 2.0).round(), y, w, h, r: open.round(h / 2.0 / kit.px(1.0).max(1.0), kit) }, kit)?);
        }
        Ok(all)
    }

    fn measure(&mut self, open: &Open, kit: &Kit) {
        let scale = kit.bar.screen.scale;
        self.sizes = deck::sizes(&windows(open, scale), self.high, scale);
    }

    fn wide(&self) -> Vec<f32> {
        self.sizes.iter().map(|s| s.0).collect()
    }

    // ---- The windows

    /// The pages there are to be up to `within` places away and aren't, the nearest first and `most` of them: each goes under those
    /// there are, `part` of the way out. Which are new is answered.
    fn make(&mut self, open: &Open, kit: &mut Kit, (within, most): (usize, usize), part: f32) -> Result<Vec<isize>> {
        let (at, wide) = (open.list.at(), self.wide());
        let mut near: Vec<(usize, &Card)> = open.list.cards().enumerate().filter(|(n, card)| n.abs_diff(at) <= within && self.pages.iter().all(|p| p.window != card.window)).collect();
        lumbak_core::order::few(&mut near, |(n, _)| n.abs_diff(at));
        near.truncate(most);
        for (n, card) in &near {
            let page = self.page(open, card, (*n, *n == at), deck::reach(&wide, at, *n) * part, kit)?;
            self.pages.push(page);
        }
        Ok(near.iter().map(|(_, card)| card.window).collect())
    }

    fn page(&self, open: &Open, card: &Card, (n, front): (usize, bool), reach: f32, kit: &mut Kit) -> Result<Page> {
        let size = self.sizes[n];
        let whole = Shape { x: 0.0, y: 0.0, w: size.0, h: size.1, r: open.round(CORNERS, kit) };
        let leaf = self.deck.leaf(size, n as f32, reach)?;
        let face = kit.face(card, whole)?;
        // Windows' picture may be a px or two from what the window measures: what is around it goes by the picture. One that is
        // much smaller than its place, or that is only an icon, has a plate under it.
        let near = kit.px(6.0);
        let (at, plate) = match &face {
            Face::Live(t) if whole.w - t.to().w <= near && whole.h - t.to().h <= near => (t.to(), None),
            _ => (whole, Some(Plate::new(kit.painter, whole, PLATE)?)),
        };
        leaf.shade(&self.shade, at)?;
        if let Some(plate) = &plate {
            leaf.hold(plate.visual())?;
        }
        match &face {
            Face::Live(t) => leaf.hold(t.visual())?,
            Face::Painted(s) => leaf.hold(s.visual())?,
        }
        let dark = self.dark.at(at)?;
        leaf.hold(&self.rim.at(at)?)?;
        leaf.hold(&dark)?;
        leaf.darken(&dark)?;
        let (x, y, side) = self.cross(n, kit.px(1.0).max(1.0));
        let close = Surface::new(kit.painter, side as u32, side as u32)?;
        let (glyph, r) = (&kit.bar.glyph, open.round(side / 2.0 / kit.px(1.0).max(1.0), kit));
        let (w, h) = glyph.measure("\u{E711}")?;
        close.paint(|dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r }, CROSSED)?;
            glyph.draw(dc, "\u{E711}", ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), side.max(w))
        })?;
        close.place(x, y)?;
        close.visual().SetOpacity(if front { 1.0 } else { 0.0 })?;
        leaf.hold(close.visual())?;
        Ok(Page { window: card.window, leaf, face, close, front, _plate: plate })
    }

    /// Where the X of window `n` is on it, in front: its left, its top and its side.
    fn cross(&self, n: usize, scale: f32) -> (f32, f32, f32) {
        let (w, h) = self.sizes[n];
        switch::close_box(w, (switch::NAME * scale).min(h), scale)
    }

    /// Everything as the one in front has it: how far out each is, and whose X shows.
    fn spread(&mut self, open: &Open) -> Result<()> {
        let (at, wide) = (open.list.at(), self.wide());
        for (n, card) in open.list.cards().enumerate() {
            let Some(page) = self.pages.iter_mut().find(|p| p.window == card.window) else { continue };
            page.leaf.reach(&self.deck, deck::reach(&wide, at, n))?;
            if std::mem::replace(&mut page.front, n == at) != (n == at) {
                page.close.fade(if n == at { 1.0 } else { 0.0 })?;
            }
        }
        Ok(())
    }

    /// The nearer ones over the others.
    fn stack(&mut self) -> Result<()> {
        self.turned = None;
        let at = self.deck.at();
        self.pages.line_up_by(|a, b| (b.leaf.at() - at).abs().total_cmp(&(a.leaf.at() - at).abs()));
        self.pages.iter().try_for_each(|page| page.leaf.raise())
    }

    /// Another is the one chosen: on to it.
    pub fn turn(&mut self, open: &Open, kit: &mut Kit) -> Result<()> {
        let to = open.list.at();
        if to as f32 == self.deck.at() || open.list.chosen().is_none() {
            return Ok(());
        }
        if self.turned.is_some() {
            self.stack()?; // (Tab held down: the last one is not halfway yet, and is as fast as it gets)
        }
        // Round the end of a long list: what there is and what comes go by as neighbours.
        let skip = deck::skip(to as f32 - self.deck.at());
        if skip != 0.0 {
            self.deck.shift(skip)?;
            self.pages.iter().try_for_each(|page| page.leaf.shift(skip))?;
            kit.bar.bin(std::mem::take(&mut self.pages));
        }
        self.pages.retain(|page| page.leaf.moving() || (page.leaf.at() - to as f32).abs() <= LOST as f32);
        // (Tab again while it opens: the rest go on coming one by one.)
        self.make(open, kit, (if self.opening { 1 } else { NEAR }, usize::MAX), 1.0)?;
        self.spread(open)?;
        self.deck.turn(to as f32)?;
        self.turned = Some(Instant::now());
        self.tell(open, kit)
    }

    /// Others are the windows that show: those that no longer do fade, and the rest close the gap.
    pub fn changed(&mut self, open: &Open, held: &Held, stage: &Glass, kit: &mut Kit) -> Result<()> {
        self.measure(open, kit);
        // The numbers are the new list's at once, with nothing seen of it; then each goes to its own.
        let by = open.list.at() as f32 - self.deck.at();
        self.deck.shift(by)?;
        let (stay, gone): (Vec<_>, Vec<_>) = std::mem::take(&mut self.pages).into_iter().partition(|page| open.list.cards().any(|card| card.window == page.window));
        for page in gone {
            page.leaf.leave()?;
            kit.bar.bin(page);
        }
        for page in &stay {
            page.leaf.shift(by)?;
            if let Some(n) = open.list.cards().position(|card| card.window == page.window) {
                page.leaf.go(n as f32)?;
            }
        }
        self.pages = stay;
        if open.list.chosen().is_some() {
            let new = self.make(open, kit, (NEAR, usize::MAX), 1.0)?;
            self.pages.iter().filter(|page| new.contains(&page.window)).try_for_each(|page| page.leaf.enter())?;
            self.spread(open)?;
        }
        self.turned = Some(Instant::now());
        self.tell(open, kit)?;
        match (&held.field, self.field.take()) {
            (Some(_), Some(glass)) => self.field = Some(glass),
            (Some(field), None) => {
                let ((w, h), stage_at) = (field.line.size(), stage.to());
                let (w, h) = (w as f32, h as f32);
                self.field = Some(pane(Shape { x: (stage_at.x + (stage_at.w - w) / 2.0).round(), y: stage_at.y + kit.px(switch::EDGE), w, h, r: open.round(FIELD.1 / 2.0, kit) }, kit)?);
                stage.raise()?; // (what is written on it is the stage's)
            }
            (None, Some(glass)) => away(glass, kit)?,
            (None, None) => {}
        }
        Ok(())
    }

    /// In how long it wants to hear the timer, ms: another window is to come, or the order to change once they are halfway.
    pub fn wants(&self) -> Option<u32> {
        let half = self.turned.map(|t| deck::HALF.saturating_sub(t.elapsed().as_millis() as u32).max(1));
        if self.opening { Some(FAN) } else { half }
    }

    /// How many windows have a picture, or their icon, made.
    pub fn made(&self) -> usize {
        self.pages.len()
    }

    /// The timer rang: the order changes, or the next window comes out; and once nothing moves, the pictures that are far away go.
    pub fn heard(&mut self, open: &Open, kit: &mut Kit) -> Result<()> {
        if self.turned.is_some_and(|t| t.elapsed().as_millis() as u32 >= deck::HALF) {
            self.stack()?;
        }
        if self.opening {
            let new = self.make(open, kit, (NEAR, 1), 0.0)?;
            self.opening = !new.is_empty();
            self.pages.iter().filter(|page| new.contains(&page.window)).try_for_each(|page| page.leaf.enter())?;
            self.spread(open)?;
        } else if self.turned.is_none() && !self.deck.moving() {
            let at = self.deck.at();
            self.pages.retain(|page| page.leaf.moving() || (page.leaf.at() - at).abs() <= NEAR as f32 + 1.0);
        }
        Ok(())
    }

    // ---- What is under them

    /// The chosen one's icon and name, or that none was found; and where it is among the others.
    fn tell(&mut self, open: &Open, kit: &mut Kit) -> Result<()> {
        let said = open.list.chosen().map_or_else(|| (None, crate::say("No window has that name", "Ninguna ventana se llama así").to_string()), |card| (Some(card.window), open.list.title(card)));
        if said != self.said {
            self.said = said;
            let (at, r) = (self.pill.to(), self.pill.to().r);
            let icon = if self.said.0.is_some() { kit.px(ICON) + kit.px(AFTER) } else { 0.0 };
            let wide = kit.bar.dim.measure(&self.said.1)?.0.min(kit.px(NAME));
            let w = 2.0 * ((2.0 * kit.px(ENDS) + icon + wide) / 2.0).ceil();
            let name = Surface::new(kit.painter, w as u32, at.h as u32)?;
            self.write(&name, open, kit)?;
            self.pill.go(Shape { x: self.middle.0 - w / 2.0, y: at.y, w, h: at.h, r })?;
            self.pill.hold(name.visual())?;
            if let Some(old) = self.names.last() {
                name.cross(old, CROSS)?;
            }
            self.pill.rest(name.visual())?;
            self.names.push(name);
            self.names.drain(..self.names.len().saturating_sub(1 + FADING));
        }
        self.count(open, kit)
    }

    fn write(&self, name: &Surface, open: &Open, kit: &mut Kit) -> Result<()> {
        let (ends, side, after) = (kit.px(ENDS), kit.px(ICON), kit.px(AFTER));
        let ((w, h), label) = (name.size(), kit.bar.dim.tinted(WHITE));
        let (w, h, high) = (w as f32, h as f32, label.measure(&self.said.1)?.1);
        let card = open.list.chosen();
        let icon = card.and_then(|card| kit.icons.get(&card.app, side as u32));
        name.paint(|dc| {
            let mut x = ends;
            if let Some(card) = card {
                emblem(dc, icon, &card.app, (x, ((h - side) / 2.0).round()), side, &kit.bar.letter)?;
                x += side + after;
            }
            label.draw(dc, &self.said.1, x, ((h - high) / 2.0).round(), w - ends - x)
        })
    }

    fn count(&mut self, open: &Open, kit: &mut Kit) -> Result<()> {
        let (at, many) = (open.list.at(), open.list.cards().len());
        // (One alone needs no telling.)
        if many < 2 {
            return self.foot.take().map_or(Ok(()), |foot| away(foot.glass, kit));
        }
        if self.foot.as_ref().is_none_or(|foot| foot.many != many) {
            self.foot = Some(self.foot(many, at, open, kit)?);
        }
        let Some(foot) = &self.foot else { return Ok(()) };
        if let Some(count) = &foot.count {
            // Its end stays where it is, whatever it begins with.
            let (now, most) = (format!("{} / {many}", at + 1), count.wide(&format!("{many} / {many}")));
            count.place((foot.row.size().0 as f32 - most) / 2.0 + most - count.wide(&now), (foot.row.size().1 as f32 - count.high()) / 2.0)?;
            return count.show(&now);
        }
        let px = |v| kit.px(v);
        foot.dots.iter().enumerate().try_for_each(|(n, dot)| dot.go(dot_at(if n == many { at } else { n }, at, px, dot.to().r)))
    }

    /// What tells of so many, in the glass there is if there is one: through what it held.
    fn foot(&mut self, many: usize, at: usize, open: &Open, kit: &mut Kit) -> Result<Foot> {
        let px = |v| kit.px(v);
        let digits = (many > MANY).then(|| Digits::new(kit.painter, &kit.bar.dim, "0123456789 /", 9)).transpose()?;
        let (w, h) = match &digits {
            Some(digits) => (digits.wide(&format!("{many} / {many}")) + 2.0 * px(ENDS), px(COUNT)),
            None => (dot_at(many - 1, at, px, 0.0).x + if at == many - 1 { px(LONG) } else { px(DOT) } + px(DOT), px(FOOT)),
        };
        let w = 2.0 * (w / 2.0).ceil();
        let place = Shape { x: self.middle.0 - w / 2.0, y: self.pill.to().y + px(PILL) + px(GAPS[1]), w, h, r: open.round(h / 2.0 / px(1.0).max(1.0), kit) };
        let row = Surface::new(kit.painter, w as u32, h as u32)?;
        row.paint(|_| Ok(()))?; // (it shows nothing itself)
        let mut dots = Vec::new();
        if let Some(digits) = &digits {
            row.visual().Children()?.InsertAtTop(digits.visual())?;
        } else {
            let r = open.round(DOT / 2.0, kit);
            for n in 0..many {
                dots.push(Plate::new(kit.painter, dot_at(n, at, px, r), DOTS)?);
            }
            dots.push(Plate::new(kit.painter, dot_at(at, at, px, r), open.accent(kit, 255))?);
            dots.iter().try_for_each(|dot| row.visual().Children()?.InsertAtTop(dot.visual()))?;
        }
        let glass = match self.foot.take() {
            Some(old) => {
                old.glass.go(place)?;
                old.glass.hold(row.visual())?;
                row.cross(&old.row, CROSS)?;
                kit.bar.bin((old.row, old.dots, old.count));
                old.glass
            }
            None => {
                let glass = pane(place, kit)?;
                glass.hold(row.visual())?;
                glass
            }
        };
        glass.rest(row.visual())?;
        Ok(Foot { many, glass, row, dots, count: digits })
    }

    /// An icon came that wasn't there when it was painted.
    pub fn refresh(&self, open: &Open, kit: &mut Kit) -> Result<()> {
        for page in &self.pages {
            if let (Face::Painted(icon), Some(card)) = (&page.face, open.list.cards().find(|c| c.window == page.window)) {
                let side = icon.size().0;
                let image = kit.icons.get(&card.app, side);
                icon.paint(|dc| emblem(dc, image, &card.app, (0.0, 0.0), side as f32, &kit.bar.big))?;
            }
        }
        self.names.last().map_or(Ok(()), |name| self.write(name, open, kit))
    }

    // ---- The pointer, and its end

    /// The window at that point of the monitor.
    pub fn hit(&self, at: usize, x: f32, y: f32) -> Option<usize> {
        deck::hit(&self.sizes, at, (x - self.middle.0, y - self.middle.1))
    }

    /// Whether that point is on the X of the one in front, number `at`.
    pub fn on_cross(&self, at: usize, x: f32, y: f32, scale: f32) -> bool {
        let Some((w, h)) = self.sizes.get(at) else { return false };
        let ((left, top, side), x, y) = (self.cross(at, scale), x - self.middle.0 + w / 2.0, y - self.middle.1 + h / 2.0);
        x >= left && x < left + side && y >= top && y < top + side
    }

    /// It goes: into the window that is gone to, `to` (its middle on the monitor), or back where it came from.
    pub fn leave(&self, docked: bool, to: Option<(f32, f32)>, bar: &Bar) -> Result<()> {
        self.deck.stand(match to {
            Some((x, y)) => Pose { x: INTO * (x - self.middle.0), y: INTO * (y - self.middle.1), size: 1.0 + INTO },
            None => born(docked, bar),
        }, Swing::like(GOES))?;
        self.deck.fade(None, 0.0)?;
        [Some(&self.pill), self.foot.as_ref().map(|foot| &foot.glass), self.keys.as_ref(), self.field.as_ref()].into_iter().flatten().try_for_each(|glass| glass.fade(0.0))
    }
}

/// How it stands as it comes and once it has gone: a little lower; docked, a little towards the bar.
fn born(docked: bool, bar: &Bar) -> Pose {
    let low = (LOW * bar.screen.scale).round();
    let (x, y) = match bar.screen.edge {
        Edge::Left if docked => (-low, 0.0),
        Edge::Right if docked => (low, 0.0),
        Edge::Top if docked => (0.0, -low),
        _ => (0.0, low),
    };
    Pose { x, y, size: 1.0 }
}

/// Where dot `n` is in its row with number `at` the long one.
fn dot_at(n: usize, at: usize, px: impl Fn(f32) -> f32, r: f32) -> Shape {
    let (dot, long) = (px(DOT), px(LONG));
    let x = dot + n as f32 * (dot + px(APART)) + if n > at { long - dot } else { 0.0 };
    Shape { x, y: ((px(FOOT) - dot) / 2.0).round(), w: if n == at { long } else { dot }, h: dot, r }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_compose::{Screen, Sound, shot};
    use lumbak_core::settings::Look;
    use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_POPUP};
    use windows::core::w;

    const SHAPES: [(i32, i32); 6] = [(1600, 1000), (1400, 900), (500, 1000), (1300, 860), (2400, 700), (300, 220)];
    /// (In the tests' own px: a monitor that isn't there.)
    const MONITOR: (i32, i32) = (1920, 1080);

    /// A switcher over made-up windows, which are never shown: Windows has no picture of them.
    struct Table {
        engine: Engine,
        painter: Painter,
        bars: Vec<Bar>,
        icons: Icons,
        switcher: Switcher,
        chosen: Settings,
        windows: Vec<Win>,
    }

    impl Table {
        /// Its timer rings until there is nothing for it to do.
        fn rest(&mut self) -> Result<()> {
            while let Some(ms) = self.carousel().wants() {
                std::thread::sleep(Duration::from_millis(ms.into()));
                self.tick()?;
            }
            Ok(())
        }

        fn new(many: usize, chosen: Settings) -> Result<Table> {
            Self::at_scale(many, chosen, MONITOR, 1.0)
        }

        fn at_scale(many: usize, chosen: Settings, (w, h): (i32, i32), scale: f32) -> Result<Table> {
            let engine = Engine::new()?;
            let painter = Painter::new(&engine)?;
            let chosen = Settings { alt_tab: AltTab::Carousel, ..chosen };
            let mut screen = Screen::unseen(&engine, w, h, scale)?;
            screen.edge = chosen.edge();
            let bars = vec![Bar::new(&engine, &painter, &Sound::new(&painter)?, screen, 10.0, &chosen)?];
            let made = |n: usize| unsafe {
                let (w, h) = SHAPES[n % SHAPES.len()];
                CreateWindowExW(WINDOW_EX_STYLE::default(), w!("STATIC"), None, WS_POPUP, -30_000, -30_000, w, h, None, None, None, None)
            };
            let windows = (0..many).map(|n| Ok(Win { hwnd: made(n)?.0 as isize, title: format!("Window {n}"), app: format!(r"C:\Made up\{}.exe", ["Quill", "Ledger", "Atlas"][n % 3]), minimized: false })).collect::<Result<_>>()?;
            Ok(Table { engine, painter, bars, icons: Icons::new(), switcher: Switcher::new(true, false), chosen, windows })
        }

        fn with(&mut self, act: impl FnOnce(&mut Switcher, &mut Room) -> Result<()>) -> Result<()> {
            act(&mut self.switcher, &mut Room { engine: &self.engine, painter: &self.painter, bars: &mut self.bars, icons: &mut self.icons })
        }

        fn ask(&mut self, ask: Ask) -> Result<()> {
            let (chosen, windows) = (self.chosen.clone(), self.windows.clone());
            self.with(|switcher, room| switcher.ask(ask, &chosen, || windows, room))
        }

        /// Its timer rings.
        fn tick(&mut self) -> Result<()> {
            self.with(|switcher, room| switcher.tick(room))
        }

        fn open(&mut self) -> Result<()> {
            self.ask(Ask::Next)?;
            self.tick()?;
            assert_eq!(self.carousel().pages.len(), 1, "the front one alone");
            self.rest()
        }

        fn click(&mut self, (x, y): (f32, f32)) -> Result<()> {
            let on = self.bars[0].screen.input();
            self.with(|switcher, room| {
                switcher.point(&Event::Press(on, x, y), room)?;
                switcher.point(&Event::Click(on, x, y), room).map(|_| ())
            })
        }

        fn carousel(&mut self) -> &mut Carousel {
            self.switcher.carousel().expect("it shows")
        }

        fn at(&self) -> usize {
            self.switcher.open.as_ref().expect("open").list.at()
        }

        /// The windows near the one chosen have a page each, at their number, and no other window is seen; the chosen one alone has
        /// its X. All that is left once everything stands still.
        fn holds(&mut self, what: &str) {
            let list: Vec<isize> = self.switcher.open.as_ref().expect("open").list.cards().map(|c| c.window).collect();
            let at = self.at();
            let all = self.carousel();
            assert_eq!(all.deck.at(), at as f32, "{what}");
            for (n, window) in list.iter().enumerate().filter(|(n, _)| n.abs_diff(at) <= NEAR) {
                let page = all.pages.iter().find(|p| p.window == *window).unwrap_or_else(|| panic!("{what}: {n} is missing"));
                assert_eq!((page.leaf.at(), page.front), (n as f32, n == at), "{what}: {n}");
            }
            for page in &all.pages {
                assert_eq!(list.get(page.leaf.at() as usize), Some(&page.window), "{what}: one that isn't in the list");
            }
        }

        fn shot(&self, name: &str) -> Result<()> {
            shot(&self.bars[0].screen, 700)?.keep(name).expect("written");
            Ok(())
        }
    }

    impl Drop for Table {
        fn drop(&mut self) {
            self.windows.iter().for_each(|w| unsafe { _ = DestroyWindow(HWND(w.hwnd as _)) });
        }
    }

    #[test]
    fn with_forty_windows_only_those_near_are_there() -> Result<()> {
        let mut table = Table::new(40, Settings::default())?;
        table.open()?;
        // (No made-up window is in front: it opens on the first.)
        assert_eq!((table.at(), table.carousel().pages.len()), (0, NEAR + 1));
        for n in 1..60 {
            table.ask(Ask::Next)?; // (Tab held down: the timer never rings)
            assert_eq!(table.at(), n % 40);
            table.holds("on and on");
            assert!(table.carousel().pages.len() <= 2 * LOST + 1, "{n}: {}", table.carousel().pages.len());
        }
        table.ask(Ask::Back)?;
        table.holds("back");
        table.rest()?;
        std::thread::sleep(Duration::from_millis(900));
        table.tick()?;
        assert!(table.carousel().pages.len() <= 2 * NEAR + 3);
        table.holds("at rest");
        Ok(())
    }

    /// Tab again before all of them have come: the one gone to and those beside it are there, and the rest still come.
    #[test]
    fn tab_does_not_wait_for_it_to_open() -> Result<()> {
        let mut table = Table::new(9, Settings::default())?;
        table.ask(Ask::Next)?;
        table.tick()?;
        for _ in 0..4 {
            table.ask(Ask::Next)?;
        }
        let at = table.at() as f32;
        assert!([-1.0, 0.0, 1.0].iter().all(|n| table.carousel().pages.iter().any(|p| p.leaf.at() == at + n)));
        table.rest()?;
        table.holds("once open");
        Ok(())
    }

    #[test]
    fn it_goes_round_the_ends() -> Result<()> {
        for many in [1, 2, 3, 9, 30] {
            let mut table = Table::new(many, Settings::default())?;
            table.open()?;
            for _ in 0..many + 1 {
                table.ask(Ask::Back)?;
                table.holds(&format!("{many}, backwards"));
            }
            assert_eq!(table.carousel().foot.is_some(), many > 1);
            table.ask(Ask::Pick)?;
            assert!(table.switcher.open.is_none());
        }
        Ok(())
    }

    #[test]
    fn what_is_typed_leaves_those_it_finds() -> Result<()> {
        let mut table = Table::new(30, Settings::default())?;
        table.open()?;
        for (letter, left) in [('2', 12), ('7', 1), ('x', 0)] {
            table.ask(Ask::Type(letter))?;
            table.holds(&format!("with a {letter}"));
            let all = table.carousel();
            assert_eq!((all.sizes.len(), all.foot.is_some(), all.field.is_some()), (left, left > 1, true));
        }
        // (With none there are none, and going on is nothing.)
        table.ask(Ask::Next)?;
        for _ in 0..3 {
            table.ask(Ask::Erase)?;
        }
        table.holds("all of them again");
        assert!(table.carousel().field.is_none() && table.carousel().sizes.len() == 30);
        Ok(())
    }

    #[test]
    fn a_window_that_closes_has_the_next_in_its_place() -> Result<()> {
        let mut table = Table::new(5, Settings::default())?;
        table.open()?;
        for left in (1..5).rev() {
            let closed = table.switcher.open.as_ref().and_then(|o| o.list.chosen()).expect("one").window;
            table.windows.retain(|w| w.hwnd != closed || unsafe { DestroyWindow(HWND(closed as _)) }.is_err());
            let there: Vec<Button> = table.windows.iter().map(|w| Button { app: w.app.clone(), windows: vec![w.clone()], recent: w.hwnd }).collect();
            table.with(|switcher, room| switcher.heard(&there, room))?;
            table.holds(&format!("{left} left"));
            assert_eq!(table.carousel().sizes.len(), left);
        }
        Ok(())
    }

    /// On the front one's X nothing is gone to; on another window that one is, and beside all of them it goes.
    #[test]
    fn a_click_goes_to_the_window_under_it() -> Result<()> {
        let mut table = Table::new(5, Settings::default())?;
        table.open()?;
        table.ask(Ask::Next)?;
        let ((x, y), (w, h)) = (table.carousel().middle, table.carousel().sizes[1]);
        table.click((x + w / 2.0 - 16.0, y - h / 2.0 + 16.0))?;
        assert!(table.switcher.open.is_some(), "on its X");
        let on = table.bars[0].screen.input();
        for at in [(x + w / 2.0 + 20.0, y), (x + w / 2.0 + 21.0, y)] {
            table.with(|switcher, room| switcher.point(&Event::Move(on, at.0, at.1), room).map(|_| ()))?;
        }
        assert_eq!(table.at(), 1, "the pointer over another moves nothing");
        table.click((x + w / 2.0 + 20.0, y))?;
        assert!(table.switcher.open.is_none(), "on the next");
        table.open()?;
        table.click((8.0, 8.0))?;
        assert!(table.switcher.open.is_none(), "beside them");
        Ok(())
    }

    /// In every look, at every edge and from the bar: nothing is out of the monitor.
    #[test]
    fn it_fits_wherever_the_bar_is() -> Result<()> {
        for look in [Look::Islands, Look::Base, Look::Windows10] {
            for position in [lumbak_core::edge::Edge::Bottom, lumbak_core::edge::Edge::Top, lumbak_core::edge::Edge::Left, lumbak_core::edge::Edge::Right] {
                for (docked, monitor, scale) in [(false, MONITOR, 1.0), (true, MONITOR, 1.0), (true, (2560, 1440), 2.0), (true, (1080, 1920), 1.0)] {
                    let mut table = Table::at_scale(20, Settings { look, position, alt_tab_docked: docked, alt_tab_size: lumbak_core::settings::AltTabSize::Large, ..Settings::default() }, monitor, scale)?;
                    table.open()?;
                    let all = table.carousel();
                    let (at, foot, keys) = (all.pill.to(), all.foot.as_ref().expect("some").glass.to(), all.keys.as_ref().expect("on").to());
                    let what = format!("{look:?} {position:?} {docked} {scale}");
                    assert!(at.y >= all.middle.1 + all.sizes.iter().map(|s| s.1).fold(0.0, f32::max) / 2.0 && foot.y >= at.y + at.h && keys.y >= foot.y + foot.h, "{what}: one over another: {at:?} {foot:?} {keys:?}");
                    assert!(keys.x >= 0.0 && keys.x + keys.w <= monitor.0 as f32 && keys.y + keys.h <= monitor.1 as f32, "{what}: {keys:?}");
                    table.ask(Ask::Cancel)?;
                }
            }
        }
        Ok(())
    }

    /// Nothing is said of these: they are for somebody to look at, with a folder in `LUMBAK_SHOTS`.
    #[test]
    fn it_can_be_looked_at() -> Result<()> {
        let mut table = Table::new(7, Settings::default())?;
        table.open()?;
        table.ask(Ask::Next)?;
        table.rest()?;
        table.shot("carousel")?;
        table.ask(Ask::Next)?;
        table.ask(Ask::Next)?;
        table.rest()?;
        table.shot("carousel-wide")?;
        table.ask(Ask::Type('w'))?;
        table.rest()?;
        table.shot("carousel-typed")?;
        drop(table);
        let mut table = Table::new(24, Settings { alt_tab_docked: true, alt_tab_behind: AltTabBehind::Dim, ..Settings::default() })?;
        table.open()?;
        for _ in 0..8 {
            table.ask(Ask::Next)?;
        }
        table.rest()?;
        table.shot("carousel-many")?;
        table.ask(Ask::Type('z'))?;
        table.shot("carousel-none")
    }
}
