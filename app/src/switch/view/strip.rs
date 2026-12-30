//! The desktops, at the foot of the task view on a glass of their own: each a card with its monitor in small ([`Mini`]) and its name, the
//! one in use marked; and one that makes another. It is there with one desktop too.
//!
//! The glass comes with the names. The wallpapers and the windows come into the cards after that, one at a time ([`Strip::more`]): first
//! those of the desktop in use, and those of the others as Windows is asked for them, on a thread of its own (`desks::look`).
use super::*;
use lumbak_compose::{Mini, cover};
use lumbak_core::task_view::{Id, Strip as Plan};
use lumbak_platform::desks::Found;
use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, TryRecvError};

/// A card's corners; the glass's and the picture's run along with them.
const ROUND: f32 = 14.0;
/// From the glass to what the bar leaves.
const OFF: f32 = 12.0;
/// The box of a card's X, and from it to the corner of the picture.
const X: f32 = 20.0;
const IN: f32 = 5.0;
/// An app's icon where a small window has no picture yet, or none.
const APP: f32 = 18.0;
/// From a name to the sides of its card, at the least.
const NEAR: f32 = 10.0;
/// Narrower than this a card only has its number.
const NAMABLE: f32 = 72.0;
/// As many windows of each desktop have a live picture, from the front: the ones behind those hardly show.
const LIVE: usize = 8;
/// ms the icons wait for the pictures, which come over them: only those of windows that have none are to be seen.
const LATE: u32 = 450;
/// ms to the next look at what the thread has found.
const LOOK: u32 = 30;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Chip {
    /// To that desktop; to a new one; and that one closes.
    Desk(usize),
    New,
    Close(usize),
}

/// A window in small.
#[derive(Clone, Debug, PartialEq)]
pub struct Little {
    pub window: isize,
    pub app: String,
    /// In its card's picture.
    pub at: Cell,
}

enum Chore {
    /// The desktop's wallpaper that shows now; and a window.
    Wall(Id),
    Window(Id, isize, Cell),
}

/// A desktop's card.
struct Small {
    id: Id,
    /// What goes from a place to another, with where the picture will be.
    card: Surface,
    /// What it says, and whether as the one in use.
    said: (String, bool),
    words: Surface,
    /// Its wallpaper, the windows with their apps' icons on plates, and over these their pictures.
    mini: Mini,
    walled: bool,
    windows: Vec<Little>,
    plates: Option<Surface>,
    /// What else there is of ours in it; and whether one was taken there from another, with a plate of its own.
    painted: Vec<Surface>,
    given: bool,
}

pub struct Strip {
    /// (In the order it goes.)
    cross: Surface,
    cards: Vec<Small>,
    new: Surface,
    light: Plate,
    mark: Plate,
    page: Surface,
    glass: Glass,
    desks: Desks,
    plan: Plan,
    /// How big a card's picture is for its monitor.
    by: f32,
    /// What the pointer is on.
    over: Option<Chip>,
    chores: VecDeque<Chore>,
    found: Option<Receiver<Found>>,
}

/// How it is with so many desktops, and where in `free`.
pub fn plan(desks: usize, free: Shape, kit: &Kit) -> (Plan, Shape) {
    let mac = kit.bar.is_menu();
    let mut plan = plan::strip(desks + 1, kit.bar.screen.size(), free.w - 2.0 * kit.px(OFF), kit.bar.screen.scale);
    let ((w, h), off) = (plan.size, kit.px(OFF));
    if mac {
        // Right under the menu bar, from one side to the other; the desktops in the middle.
        let wide = kit.bar.screen.size().0;
        plan.cards.iter_mut().for_each(|card| card.x += ((wide - w) / 2.0).round());
        return (plan, Shape { x: 0.0, y: free.y, w: wide, h, r: 0.0 });
    }
    let at = Shape { x: (free.x + (free.w - w) / 2.0).round(), y: free.y + free.h - off - h, w, h, r: kit.bar.round(ROUND + plan::EDGE) };
    (plan, at)
}

impl Strip {
    /// Of `desks`, with nothing in their pictures yet. `found`: where what the others have will come from.
    pub fn new(desks: Desks, found: Option<Receiver<Found>>, free: Shape, kit: &mut Kit) -> Result<Strip> {
        let (plan, at) = plan(desks.all.len(), free, kit);
        let glass = pane(at, kit)?;
        let page = Surface::new(kit.painter, 1, 1)?;
        glass.hold(page.visual())?;
        let inside = page.visual().Children()?;
        let r = kit.bar.round(ROUND);
        let mark = Plate::new(kit.painter, shape(plan.cards[desks.now], r), accent::faint(MARK))?;
        let light = Plate::new(kit.painter, shape(plan.cards[desks.now], r), RAISED)?.hidden()?;
        inside.InsertAtTop(mark.visual())?;
        inside.InsertAtTop(light.visual())?;
        let new = another(&plan, kit)?;
        let cross = badge(kit.px(X), kit)?;
        inside.InsertAtTop(new.visual())?;
        inside.InsertAtTop(cross.visual())?;
        let mut strip = Strip { cross, cards: Vec::new(), new, light, mark, page, glass, desks, by: plan.picture.w / kit.bar.screen.size().0, plan, over: None, chores: VecDeque::new(), found };
        for n in 0..strip.desks.all.len() {
            let card = strip.card(n, kit)?;
            strip.cards.push(card);
        }
        Ok(strip)
    }

    pub fn desks(&self) -> &Desks {
        &self.desks
    }

    /// A desktop's card in its place, with no name yet.
    fn card(&mut self, n: usize, kit: &mut Kit) -> Result<Small> {
        let (cell, p, r) = (self.plan.cards[n], self.plan.picture, kit.bar.round(ROUND - plan::CARD + 2.0));
        let card = Surface::new(kit.painter, cell.w as u32, cell.h as u32)?;
        card.paint(|dc| fill(dc, shape(p, r), FLOOR))?;
        card.place(cell.x, cell.y)?;
        self.page.visual().Children()?.InsertBelow(card.visual(), self.new.visual())?;
        let words = Surface::new(kit.painter, 1, 1)?;
        card.visual().Children()?.InsertAtTop(words.visual())?;
        let mini = Mini::new(kit.engine, &kit.bar.screen, shape(p, r))?;
        card.visual().Children()?.InsertAtTop(mini.visual())?;
        let mut card = Small { id: self.desks.all[n].id, card, said: Default::default(), words, mini, walled: false, windows: Vec::new(), plates: None, painted: Vec::new(), given: false };
        self.say(&mut card, n, kit)?;
        self.wall(&card, n);
        Ok(card)
    }

    /// Its name, if it says another or in another way.
    fn say(&self, card: &mut Small, n: usize, kit: &mut Kit) -> Result<()> {
        let own = || self.desks.all[n].name.clone().unwrap_or_else(|| format!("{} {}", crate::say("Desktop", "Escritorio"), n + 1));
        let (wide, high) = (self.plan.cards[n].w, kit.px(plan::CALLED));
        let says = (if wide < kit.px(NAMABLE) { (n + 1).to_string() } else { own() }, n == self.desks.now);
        if card.said == says {
            return Ok(());
        }
        let words = named(&says.0, wide, high, says.1, kit)?;
        words.place(0.0, card.card.size().1 as f32 - high)?;
        card.card.visual().Children()?.InsertAtTop(words.visual())?;
        words.cross(&card.words, super::CROSS)?;
        kit.bar.bin(std::mem::replace(&mut card.words, words));
        card.said = says;
        Ok(())
    }

    /// The wallpaper that shows now is that one's too: its live picture is to come.
    fn wall(&mut self, card: &Small, n: usize) {
        if self.desks.as_now(n) {
            self.chores.push_back(Chore::Wall(card.id));
        }
    }

    /// Those are the windows of that desktop now, the front-most first. If it only has some less those go out; and if it had others all of its picture
    /// is made anew, over the one it had. (One past the live ones stays as its icon.)
    pub fn fill(&mut self, id: Id, windows: Vec<Little>, kit: &mut Kit) -> Result<()> {
        let Some(n) = self.cards.iter().position(|c| c.id == id).filter(|n| self.cards[*n].windows != windows) else { return Ok(()) };
        let card = &mut self.cards[n];
        if let Some(plates) = &card.plates
            && !card.given
            && card.windows.iter().filter(|w| windows.contains(w)).eq(&windows)
        {
            let gone = |w: &&Little| !windows.contains(w);
            card.windows.iter().filter(gone).try_for_each(|w| card.mini.without(w.window))?;
            self.chores.retain(|chore| !matches!(chore, Chore::Window(of, window, _) if *of == id && card.windows.iter().filter(gone).any(|w| w.window == *window)));
            card.windows = windows;
            return plate(plates, &card.windows, kit);
        }
        if card.plates.is_some() {
            self.anew(n, kit)?;
        }
        let card = &mut self.cards[n];
        card.windows = windows;
        let plates = Surface::new(kit.painter, self.plan.picture.w as u32, self.plan.picture.h as u32)?;
        plate(&plates, &card.windows, kit)?;
        card.mini.hold(plates.visual())?;
        plates.enter_after(LATE, 0.0, 0.0)?;
        card.plates = Some(plates);
        self.chores.extend(card.windows.iter().take(LIVE).rev().map(|w| Chore::Window(id, w.window, w.at)));
        Ok(())
    }

    /// An empty picture over the one that card has, which goes once the new one has come.
    fn anew(&mut self, n: usize, kit: &mut Kit) -> Result<()> {
        let card = &mut self.cards[n];
        let mini = Mini::new(kit.engine, &kit.bar.screen, shape(self.plan.picture, kit.bar.round(ROUND - plan::CARD + 2.0)))?;
        card.card.visual().Children()?.InsertAtTop(mini.visual())?;
        let gone = (std::mem::replace(&mut card.mini, mini), card.plates.take(), std::mem::take(&mut card.painted));
        kit.bar.bin(gone);
        (card.walled, card.given, card.windows) = (false, false, Vec::new());
        let id = card.id;
        self.chores.retain(|chore| !matches!(chore, Chore::Wall(of) | Chore::Window(of, ..) if *of == id));
        if self.desks.as_now(n) {
            self.chores.push_front(Chore::Wall(id));
        }
        Ok(())
    }

    /// A wallpaper is still to come, before anything else.
    pub fn bare(&self) -> bool {
        matches!(self.chores.front(), Some(Chore::Wall(_)))
    }

    /// One picture more, if any is still to come. How many ms from now to ask again; none, that was all.
    pub fn more(&mut self, corner: (f32, f32), kit: &mut Kit) -> Result<Option<u32>> {
        match self.found.as_ref().map(Receiver::try_recv) {
            Some(Ok(Found::Windows(all))) => {
                for id in self.desks.all.iter().map(|desk| desk.id).filter(|id| *id != self.desks.all[self.desks.now].id).collect::<Vec<_>>() {
                    let little = |far: &desks::Far| {
                        let at = Shape { x: far.at.left as f32 - corner.0, y: far.at.top as f32 - corner.1, w: (far.at.right - far.at.left) as f32, h: (far.at.bottom - far.at.top) as f32, r: 0.0 };
                        Little { window: far.window, app: far.app.clone(), at: self.small(at) }
                    };
                    let windows = all.iter().filter(|far| far.desk == id).map(little).collect();
                    self.fill(id, windows, kit)?;
                }
                kit.icons.fetch(crate::icons_came);
            }
            Some(Ok(Found::Wall(id, image))) => {
                if let Some(card) = self.cards.iter_mut().find(|card| card.id == id && !card.walled) {
                    let (w, h) = (self.plan.picture.w, self.plan.picture.h);
                    let wall = Surface::new(kit.painter, w as u32, h as u32)?;
                    wall.paint(|dc| cover(dc, &image.bgra, (image.w, image.h), Shape { x: 0.0, y: 0.0, w, h, r: 0.0 }))?;
                    card.mini.ground(wall.visual())?;
                    wall.enter(0.0, 0.0)?;
                    card.walled = true;
                    card.painted.push(wall);
                }
            }
            Some(Err(TryRecvError::Disconnected)) => self.found = None,
            _ => {}
        }
        // (One that Windows has no picture of stays as its icon, or as the ground there is.)
        match self.chores.pop_front() {
            Some(Chore::Wall(id)) => {
                if let Some(card) = self.cards.iter_mut().find(|card| card.id == id && !card.walled) {
                    card.walled = true;
                    card.painted.extend(small_wall(&card.mini, kit)?);
                }
            }
            Some(Chore::Window(id, window, at)) => {
                if let Some(card) = self.cards.iter_mut().find(|card| card.id == id) {
                    card.painted.extend(small_window(&card.mini, window, shape(at, kit.px(2.0)), kit)?);
                }
            }
            None => {}
        }
        Ok(if !self.chores.is_empty() { Some(NEXT) } else { self.found.as_ref().map(|_| LOOK) })
    }

    /// An icon came that wasn't there when it was painted.
    pub fn refresh(&self, kit: &mut Kit) -> Result<()> {
        self.cards.iter().filter_map(|card| Some((card.plates.as_ref()?, &card.windows))).try_for_each(|(plates, windows)| plate(plates, windows, kit))
    }

    /// Where a window that is there on the monitor is in a card's picture.
    pub fn small(&self, at: Shape) -> Cell {
        plan::small(Cell { x: at.x, y: at.y, w: at.w, h: at.h }, self.by)
    }

    // ---- The pointer

    /// Where a card's X is on the page.
    fn cross_at(&self, n: usize, kit: &Kit) -> Shape {
        let (cell, p, side, off) = (self.plan.cards[n], self.plan.picture, self.cross.size().0 as f32, kit.px(IN));
        Shape { x: cell.x + p.x + p.w - side - off, y: cell.y + p.y + off, w: side, h: side, r: 0.0 }
    }

    /// What is at that point of the monitor: none, it isn't on the glass; and on this, one of the cards or none.
    pub fn spot(&self, x: f32, y: f32, kit: &Kit) -> Option<Option<Chip>> {
        let at = self.glass.to();
        if !within(at, x, y) {
            return None;
        }
        let (x, y) = (x - at.x, y - at.y);
        let n = self.plan.cards.iter().position(|cell| within(shape(*cell, 0.0), x, y));
        Some(n.map(|n| match n {
            n if n == self.cards.len() => Chip::New,
            n if self.cards.len() > 1 && within(self.cross_at(n, kit), x, y) => Chip::Close(n),
            n => Chip::Desk(n),
        }))
    }

    /// The light is under that card, with its X on it; or under none.
    pub fn light(&mut self, on: Option<Chip>, kit: &Kit) -> Result<()> {
        if self.over == on {
            return Ok(());
        }
        let was = std::mem::replace(&mut self.over, on);
        let crossed = |chip| match chip {
            Some(Chip::Desk(n) | Chip::Close(n)) if self.cards.len() > 1 => Some(n),
            _ => None,
        };
        let Some(chip) = on else {
            self.cross.fade(0.0)?;
            return self.light.show(0.0, 120);
        };
        let at = shape(self.plan.cards[if let Chip::Desk(n) | Chip::Close(n) = chip { n } else { self.cards.len() }], self.light.to().r);
        if self.light.seen() == 0.0 { self.light.put(at)? } else { self.light.go(at)? }
        self.light.show(1.0, 100)?;
        match crossed(on) {
            Some(n) => {
                let at = self.cross_at(n, kit);
                if crossed(was).is_some() { self.cross.slide(at.x, at.y)? } else { self.cross.put(at.x, at.y)? }
                self.cross.fade(1.0)
            }
            None => self.cross.fade(0.0),
        }
    }

    /// What is in the hand would go into that card: it is lit, with no X on it.
    pub fn aim(&mut self, on: Option<Chip>, kit: &Kit) -> Result<()> {
        if self.over == on {
            return Ok(());
        }
        self.light(on, kit)?;
        self.cross.fade(0.0)
    }

    /// Where a window that is at `home` on the monitor is in a card, on the monitor too. (In that of a new one, that has no picture yet, as well.)
    pub fn inside(&self, chip: Chip, home: Shape) -> Shape {
        let n = if let Chip::Desk(n) | Chip::Close(n) = chip { n } else { self.cards.len() };
        let (at, card, p, small) = (self.glass.to(), self.plan.cards[n], self.plan.picture, self.small(home));
        Shape { x: at.x + card.x + p.x + small.x, y: at.y + card.y + p.y + small.y, w: small.w, h: small.h, r: 0.0 }
    }

    /// How big a card's picture is.
    pub fn picture(&self) -> Cell {
        self.plan.picture
    }

    /// That window is of that desktop from now on, over those it had: its app's icon comes at once, and its picture when it is there.
    pub fn take(&mut self, id: Id, window: Little, kit: &mut Kit) -> Result<()> {
        let Some(card) = self.cards.iter_mut().find(|card| card.id == id && !card.windows.iter().any(|w| w.window == window.window)) else { return Ok(()) };
        let on = Surface::new(kit.painter, self.plan.picture.w as u32, self.plan.picture.h as u32)?;
        plate(&on, std::slice::from_ref(&window), kit)?;
        card.mini.hold(on.visual())?;
        on.enter(0.0, 0.0)?;
        card.painted.push(on);
        card.given = true;
        self.chores.push_back(Chore::Window(id, window.window, window.at));
        card.windows.insert(0, window);
        Ok(())
    }

    // ---- What changes

    /// The mark goes to that one: it is gone to.
    pub fn go(&self, n: usize) -> Result<()> {
        self.mark.go(shape(self.plan.cards[n], self.mark.to().r))
    }

    /// The desktops are these now: a new one grows in its place, one that closed shrinks in its own, and the others and the mark go to theirs.
    pub fn turn(&mut self, desks: Desks, found: Option<Receiver<Found>>, free: Shape, kit: &mut Kit) -> Result<()> {
        self.light(None, kit)?;
        let (plan, at) = plan(desks.all.len(), free, kit);
        // (With no more than one Windows may not have it written: it is the first of those it writes with the second.)
        if let [only] = &mut self.cards[..]
            && only.id == Id::default()
        {
            only.id = desks.all[0].id;
        }
        let same = plan.picture == self.plan.picture && plan.cards[0] == self.plan.cards[0];
        let moved = desks.all[desks.now].id != self.desks.all[self.desks.now].id && desks.all.iter().any(|desk| desk.wall != desks.all[0].wall);
        (self.plan, self.desks, self.found) = (plan, desks, found);
        self.by = self.plan.picture.w / kit.bar.screen.size().0;
        let mut old = std::mem::take(&mut self.cards);
        for n in 0..self.desks.all.len() {
            let cell = self.plan.cards[n];
            let known = old.iter().position(|card| same && card.id == self.desks.all[n].id);
            let card = if let Some(k) = known {
                let mut card = old.remove(k);
                card.card.slide(cell.x, cell.y)?;
                self.say(&mut card, n, kit)?;
                card
            } else {
                let card = self.card(n, kit)?;
                self.chores.rotate_right(self.desks.as_now(n) as usize); // (first of all what one looks at)
                if same { card.card.pop()? } else { card.card.enter(0.0, 0.0)? }
                card
            };
            self.cards.push(card);
        }
        for card in old {
            if same { card.card.shrink()? } else { card.card.leave()? }
            kit.bar.bin(card);
        }
        if !same {
            let new = another(&self.plan, kit)?;
            self.page.visual().Children()?.InsertBelow(new.visual(), self.cross.visual())?;
            new.enter(0.0, 0.0)?;
            self.new.leave()?;
            kit.bar.bin(std::mem::replace(&mut self.new, new));
        }
        // (The wallpaper that shows is another's: the pictures that were of it are of that one now.)
        if moved {
            (0..self.cards.len()).try_for_each(|n| self.anew(n, kit))?;
        }
        let last = self.plan.cards[self.cards.len()];
        self.new.slide(last.x, last.y)?;
        self.go(self.desks.now)?;
        self.glass.go(at)
    }

    /// It goes, or is back from where it was going.
    pub fn show(&self, on: bool, kit: &Kit) -> Result<()> {
        show(&self.glass, on, kit)
    }

    #[cfg(test)]
    pub fn at(&self) -> Shape {
        self.glass.to()
    }

    /// Where on the monitor each card is, and the X of the one under the pointer.
    #[cfg(test)]
    pub fn cards(&self, kit: &Kit) -> (Vec<Shape>, Option<Shape>) {
        let at = self.glass.to();
        let on = |s: Shape| Shape { x: s.x + at.x, y: s.y + at.y, ..s };
        let cross = if let Some(Chip::Desk(n) | Chip::Close(n)) = self.over.filter(|_| self.cards.len() > 1) { Some(on(self.cross_at(n, kit))) } else { None };
        (self.plan.cards.iter().map(|cell| on(shape(*cell, 0.0))).collect(), cross)
    }

    #[cfg(test)]
    pub fn has(&self, n: usize, window: isize) -> bool {
        self.cards[n].windows.iter().any(|w| w.window == window)
    }

    #[cfg(test)]
    pub fn mark(&self) -> Shape {
        self.mark.to()
    }
}

/// A name in the middle of so many px.
fn named(what: &str, wide: f32, high: f32, now: bool, kit: &Kit) -> Result<Surface> {
    let words = Surface::new(kit.painter, wide as u32, high as u32)?;
    let label = if now { Text::new(kit.painter, 12.5 * kit.bar.screen.scale, 600, WHITE)? } else { kit.bar.dim.clone() };
    let (room, (w, h)) = (wide - 2.0 * kit.px(NEAR), label.measure(what)?);
    words.paint(|dc| label.draw(dc, what, ((wide - w.min(room)) / 2.0).round(), ((high - h) / 2.0).round(), room))?;
    Ok(words)
}

/// The card that makes another desktop, in its place.
fn another(plan: &Plan, kit: &Kit) -> Result<Surface> {
    let (Some(cell), p, r) = (plan.cards.last().copied(), plan.picture, kit.bar.round(ROUND - plan::CARD + 2.0)) else { return Surface::new(kit.painter, 1, 1) };
    let (new, dim, sign) = (Surface::new(kit.painter, cell.w as u32, cell.h as u32)?, &kit.bar.dim, Text::glyphs(kit.painter, 18.0 * kit.bar.screen.scale, Color { A: 210, ..WHITE })?);
    let (what, high) = (crate::say("New desktop", "Nuevo escritorio"), kit.px(plan::CALLED));
    let ((w, h), (gw, gh), room) = (dim.measure(what)?, sign.measure("\u{E710}")?, cell.w - 2.0 * kit.px(NEAR));
    new.paint(|dc| {
        fill(dc, shape(p, r), RAISED)?;
        sign.draw(dc, "\u{E710}", (p.x + (p.w - gw) / 2.0).round(), (p.y + (p.h - gh) / 2.0).round(), f32::MAX)?;
        if cell.w < kit.px(NAMABLE) {
            return Ok(());
        }
        dim.draw(dc, what, ((cell.w - w.min(room)) / 2.0).round(), (cell.h - high + (high - h) / 2.0).round(), room)
    })?;
    new.place(cell.x, cell.y)?;
    Ok(new)
}

/// The windows of a card with their apps' icons, those in front over the others: what there is until their pictures come.
fn plate(plates: &Surface, windows: &[Little], kit: &mut Kit) -> Result<()> {
    let (px, r, big) = (kit.px(1.0), kit.px(2.0), kit.px(APP));
    windows.iter().for_each(|w| _ = kit.icons.get(&w.app, big as u32));
    let (icons, letter) = (&mut *kit.icons, &kit.bar.letter);
    plates.paint(|dc| {
        windows.iter().rev().try_for_each(|w| {
            let at = shape(w.at, r);
            fill(dc, Shape { x: at.x - px, y: at.y - px, w: at.w + 2.0 * px, h: at.h + 2.0 * px, r: r + px }, Color { A: 70, R: 0, G: 0, B: 0 })?;
            fill(dc, at, PLATE)?;
            let side = big.min((at.w * 0.6).round()).min((at.h * 0.6).round());
            if side < 4.0 {
                return Ok(());
            }
            emblem(dc, icons.get(&w.app, big as u32), &w.app, ((at.x + (at.w - side) / 2.0).round(), (at.y + (at.h - side) / 2.0).round()), side, letter)
        })
    })
}
