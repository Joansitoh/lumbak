//! The pieces a panel of the pill is made of: what they are, which is under the pointer, and how they come, go and slide.
use super::*;

pub(in crate::bar) type Spots = Vec<(Shape, Spot)>;

pub(in crate::bar) struct Part {
    pub key: Key,
    /// What is painted on it.
    pub says: String,
    pub piece: Piece,
    /// Where it goes: from the panel's left and from its top.
    pub x: f32,
    pub y: f32,
    /// What a click on it can land on, from its own top.
    pub spots: Spots,
    /// The box to answer in, of a notification that has one.
    pub answer: Option<Answer>,
    /// What moves on the line of what is playing.
    pub along: Option<Along>,
    /// The volume's line and number, in the head.
    pub(super) loud: Option<Loud>,
    /// The timer's ring, or that of a card of the notification center, and how full it is.
    pub ring: Option<(Level, Ring)>,
    /// On a notification's card: when it came, in words; and once all of it has been asked for, what shows more or less of it.
    pub(super) when: Option<(String, Surface)>,
    pub whole: Option<Whole>,
    pub pane: Option<crate::bar::main_pill::center::Pane>,
    /// The day that is shown in the place of what is over the month.
    pub daily: Option<Box<crate::bar::quick::Daily>>,
    pub new: bool,
    pub way: Way,
}

/// A notification's card that can be all of it: painted whole, behind what shows so much. And its text, on a line and on all it takes: one goes
/// through the other.
pub(in crate::bar) struct Whole {
    pub sash: Sash,
    pub high: f32,
    pub(super) open: bool,
    pub(super) text: Option<(String, [Surface; 2])>,
}

/// It is of what plays: on the card, and goes across with it.
pub(in crate::bar) fn on_card(key: &Key) -> bool {
    matches!(key, Key::Cover(_) | Key::Song(..) | Key::Mark(_) | Key::Length(_) | Key::Along | Key::Keys(_) | Key::Sign(..) | Key::Own(..))
}

/// How one comes or goes, if not as the rest of its kind.
#[derive(Clone, Copy, Default)]
pub(in crate::bar) enum Way {
    #[default]
    Own,
    /// From so far over the foot, on the panel's own swing; in the place of another, over it; and it is on its way already, and fades in so many ms.
    From(f32),
    Over,
    Back(u32),
    /// It is on what comes, and seen already.
    Faced,
}

/// The volume in the head: its line and its number. The compositor moves both: a step paints nothing.
pub(super) struct Loud {
    pub(super) rail: Rail,
    pub(super) figures: Digits,
}

/// The panel: its pieces as last shown, standing on the pill's foot.
pub(in crate::bar) struct Pieces {
    pub stand: Stand,
    pub parts: Vec<Part>,
    /// The card of what is playing, where there is one.
    pub deck: Option<Deck>,
    /// Rings when the time played says another second (`song.rs`); 0 with nothing to count.
    pub timer: usize,
    /// When something else in it is due (a line of the big player's lyrics).
    pub due: Option<Instant>,
    pub size: (f32, f32),
    /// The room the Start menu takes of it, over the head and under the month, px (`Bar::start_room`).
    pub over: f32,
    pub under: f32,
    /// The stacks of notifications as last shown; whose are unfolded, in the order they were; and how much higher the panel is for that,
    /// and whether it grew up (`stacks.rs`).
    pub piles: Vec<crate::bar::main_pill::stacks::Pile>,
    pub unfolded: Vec<String>,
    pub grown: (f32, bool),
    /// How many of the newest of each of those the wheel has gone past, and the one it was just over; how many stacks it has; how many notifications there are in each one there is,
    /// and whether there is a line for those that don't fit; and what is left of a notch.
    pub past: Vec<(String, usize)>,
    pub rolled: Option<String>,
    pub skipped: std::cell::Cell<usize>,
    pub every: std::cell::RefCell<Vec<usize>>,
    pub line: std::cell::Cell<bool>,
    pub notch: f32,
    /// The notifications of which all shows, in the order they were opened, and the one that is to be; and the one the pointer is on.
    pub whole: Vec<u32>,
    pub asked: Option<u32>,
    pub near: Option<u32>,
    /// Under the pointer, over what a click would land on; and that.
    pub(super) light: Plate,
    pub(super) hot: Option<Spot>,
}

impl Pieces {
    pub fn new(painter: &Painter, scale: f32) -> Result<Self> {
        Self::of(painter, (WIDE * scale).round())
    }

    /// For something else than a panel, `wide` px.
    pub fn of(painter: &Painter, wide: f32) -> Result<Self> {
        let stand = Stand::new(painter, wide)?;
        let light = Plate::new(painter, Shape::default(), Color { A: 22, ..WHITE })?;
        light.visual().SetOpacity(0.0)?;
        stand.visual().hold(light.visual())?;
        Ok(Pieces { stand, parts: Vec::new(), deck: None, timer: 0, due: None, size: (1.0, 1.0), over: 0.0, under: 0.0, piles: Vec::new(), unfolded: Vec::new(), grown: (0.0, false), past: Vec::new(), rolled: None, skipped: Default::default(), every: Default::default(), line: Default::default(), notch: 0.0, whole: Vec::new(), asked: None, near: None, light, hot: None })
    }

    /// What is under the pointer is lit so, on another ground.
    pub fn lit_by(&self, tint: Color) -> Result<()> {
        self.light.tint_now(tint)
    }

    /// Where the light goes for `spot` of those (`Bar::spots`): they count from the panel's top, and it from its foot.
    pub(super) fn lit(&self, spots: &[(Shape, Spot)], spot: Spot) -> Option<Shape> {
        spots.iter().rev().find(|(_, s)| *s == spot).map(|(at, _)| Shape { y: at.y - self.size.1, ..*at })
    }

    /// The pointer is on `spot` of those, or on none: the light goes there. (The line of what is playing and a box
    /// to write in show by themselves that they have it.)
    pub fn point(&mut self, spots: &[(Shape, Spot)], spot: Option<Spot>) -> Result<()> {
        // (On a card, its keys come where it says when it came.)
        // (The key of a stack is on one of its cards.)
        let near = spot.and_then(|spot| if let Spot::Group(id) = spot { self.piles.iter().find_map(|p| p.key_on(id, self.grown.1)) } else { card_of(spot) });
        let was = std::mem::replace(&mut self.near, near);
        self.parts.iter().filter_map(|p| p.daily.as_ref()).try_for_each(|day| day.near(spot))?;
        if was != near {
            for part in &self.parts {
                match (&part.key, &part.when) {
                    (Key::Tools(id), _) if [was, near].contains(&Some(*id)) => part.piece.surface.fade(if near == Some(*id) { 1.0 } else { 0.0 })?,
                    (Key::Note(id, _), Some((_, when))) if [was, near].contains(&Some(*id)) => when.fade(if near == Some(*id) { 0.0 } else { 1.0 })?,
                    _ => {}
                }
            }
        }
        let spot = spot.filter(|s| !matches!(s, Spot::Seek | Spot::Answer(_) | Spot::Bring | Spot::App(_) | Spot::Verses | Spot::Ground | Spot::Plan(Does::Write)));
        if spot == self.hot {
            return Ok(());
        }
        pointer::follow(&self.light, self.hot.is_some(), spot.is_some(), spot.and_then(|s| self.lit(spots, s)))?;
        self.hot = spot;
        Ok(())
    }

    /// What the light is on.
    #[cfg(test)]
    pub fn lights(&self) -> Option<Spot> {
        self.hot
    }

    /// It has those parts now, which go to their places on `swing`. The light is over everything; and it goes out if what it was on is no longer there.
    pub fn relight(&mut self, parts: &[Part], spots: &[(Shape, Spot)], swing: Swing) -> Result<()> {
        if parts.iter().any(|p| p.new) {
            let all = self.stand.visual().Children()?;
            all.Remove(self.light.visual())?;
            all.InsertAtTop(self.light.visual())?;
        }
        let Some(spot) = self.hot else { return Ok(()) };
        let was = self.light.to();
        match self.lit(spots, spot) {
            Some(at) if at == was => Ok(()),
            // (A card, as it opens or makes room for another.)
            Some(at) if card_of(spot).is_some() => self.light.go_as(at, swing),
            // (The same place, with something longer or shorter in it: the name of another month.)
            Some(at) if (at.x, at.y, at.h) == (was.x, was.y, was.h) => self.light.go(at),
            _ => self.point(spots, None),
        }
    }

    /// The box to answer that notification in.
    pub fn answer(&mut self, id: u32) -> Option<&mut Answer> {
        self.parts.iter_mut().find(|p| matches!(p.key, Key::Note(of, _) if of == id) || id == TODO && p.key == Key::Write)?.answer.as_mut()
    }
}

/// A panel being told again: the pieces it had, and those it has now.
pub(in crate::bar) struct Told<'a> {
    pub stand: &'a Stand,
    pub old: Vec<Part>,
    pub parts: Vec<Part>,
}

impl Told<'_> {
    /// The piece `key` at that place, of that size: the one there was, painted again only if it says
    /// something else now.
    pub fn show(&mut self, key: Key, at: (f32, f32), size: (f32, f32), says: String, draw: &mut dyn FnMut(&Context, &mut Spots) -> Result<()>) -> Result<()> {
        self.shows(None, key, at, size, says, draw)
    }

    /// The same on another piece, if it isn't there yet.
    pub fn show_on(&mut self, on: &Piece, key: Key, at: (f32, f32), size: (f32, f32), says: String, draw: &mut dyn FnMut(&Context, &mut Spots) -> Result<()>) -> Result<()> {
        self.shows(Some(on), key, at, size, says, draw)
    }

    pub(super) fn shows(&mut self, on: Option<&Piece>, key: Key, (x, y): (f32, f32), (w, h): (f32, f32), says: String, draw: &mut dyn FnMut(&Context, &mut Spots) -> Result<()>) -> Result<()> {
        let mut part = match self.old.iter().position(|p| p.key == key) {
            Some(i) => Part { x, y, new: false, way: Way::Own, ..self.old.swap_remove(i) },
            None => Part { key, says: String::new(), piece: on.map_or_else(|| self.stand.piece(w as u32, h as u32), |on| self.stand.within(on, w as u32, h as u32))?, x, y, spots: Vec::new(), answer: None, along: None, loud: None, ring: None, when: None, whole: None, pane: None, daily: None, new: true, way: Way::Own },
        };
        if part.new || part.says != says {
            part.spots.clear();
            part.piece.surface.resize(w as u32, h as u32)?;
            part.piece.surface.paint(|dc| draw(dc, &mut part.spots))?;
            part.says = says;
        }
        self.parts.push(part);
        Ok(())
    }
}

/// What a click can land on in those, from the panel's top. The light is as big as that, so it is as round as `soft` says (`Bar::soft`).
pub(in crate::bar) fn spots_of(parts: &[Part], soft: f32) -> Spots {
    parts.iter().flat_map(|p| p.spots.iter().map(|(s, spot)| (softened(Shape { x: s.x + p.x, y: s.y + p.y, ..*s }, soft), *spot))).collect()
}

/// No rounder than what is painted there: a whole pill's ends, by `soft`.
pub(in crate::bar) fn softened(at: Shape, soft: f32) -> Shape {
    Shape { r: at.r.min(at.h / 2.0 * soft), ..at }
}

/// Those of the last time; `opening`, without the cards that were unfolded: they begin again as the rest.
pub(in crate::bar) fn kept(mut old: Vec<Part>, opening: bool) -> Vec<Part> {
    old.retain(|p| !opening || p.whole.is_none());
    old
}

/// How far the month shown now comes from, where another was: a later one from the right, an earlier one from the left,
/// and from nowhere the same one in another accent.
pub(in crate::bar) fn turned(old: &[Part], shown: (i32, u8), by: f32) -> f32 {
    match old.iter().find_map(|p| if let Key::Month(year, month, _) = p.key { Some((year, month)) } else { None }) {
        Some(was) if was == shown => 0.0,
        Some(was) if was > shown => -by,
        _ => by,
    }
}

fn month_comes(month: &Surface, way: f32) -> Result<()> {
    if way == 0.0 { month.enter(0.0, 0.0) } else { month.enter_after(15, way, 0.0) }
}

/// (The two are seen together for a moment: that is what tells the way.)
fn month_goes(month: &Surface, way: f32) -> Result<()> {
    if way == 0.0 { month.leave() } else { month.exit(-way, 0.0).and(month.fade(0.0)) }
}

/// Those there are now go to their places as `swing` says, counted from `high` px over the foot, and the new ones come in: what needs
/// room, `after` px from there, and another month `way` px from its side.
pub(in crate::bar) fn comes(parts: &[Part], old: &[Part], high: f32, how: (Swing, f32, f32), px: impl Fn(f32) -> f32) -> Result<()> {
    come(parts, old, high, how, &px)
}

/// (Once in the program, and not once for each panel.)
fn come(parts: &[Part], old: &[Part], high: f32, (swing, after, way): (Swing, f32, f32), px: &dyn Fn(f32) -> f32) -> Result<()> {
    let new = |key: Key| parts.iter().any(|p| p.new && p.key == key);
    let (card, title) = (new(Key::Card), new(Key::Title));
    // (What was there before the day comes back once that has mostly gone.)
    let day = old.iter().any(|p| p.key == Key::Daily);
    for p in parts {
        if let (true, Way::From(up)) = (p.new, p.way) {
            p.piece.put(p.x, up)?;
            p.piece.go(p.x, high - p.y, swing)?;
            p.pane.as_ref().map_or_else(|| p.piece.surface.enter(0.0, 0.0), |pane| pane.glass.appear())?;
        } else if p.new {
            p.piece.put(p.x, high - p.y)?;
            if let Some(pane) = &p.pane {
                pane.glass.appear()?;
                continue;
            }
            match p.key {
                _ if matches!(p.way, Way::Faced) => {}
                Key::Tools(_) => {} // (unseen until the pointer is on its card)
                _ if day && !matches!(p.key, Key::Month(..)) => p.piece.surface.enter_after(100, 0.0, 0.0)?,
                _ if matches!(p.way, Way::Over) => p.piece.surface.enter(0.0, -px(10.0))?,
                // These need room: they wait until what is over them has mostly left it, and follow it.
                Key::Card | Key::Title | Key::Note(..) | Key::Daily => p.piece.surface.enter_after(100, 0.0, after)?,
                Key::Many(_) | Key::Clear | Key::Gear | Key::Post | Key::Quiet(_) if title => p.piece.surface.enter_after(100, 0.0, after)?,
                // (And all that is on the card with it.)
                Key::Dots(_) if card => p.piece.surface.enter_after(100, 0.0, after)?,
                _ if card && on_card(&p.key) => p.piece.surface.enter_after(100, 0.0, after)?,
                Key::Cover(_) => match old.iter().find(|o| matches!(o.key, Key::Cover(_))) {
                    Some(last) => {
                        last.piece.go(p.x, high - p.y, swing)?;
                        p.piece.surface.cross(&last.piece.surface, 260)?;
                    }
                    None => p.piece.surface.enter(0.0, 0.0)?,
                },
                Key::Month(..) => month_comes(&p.piece.surface, way)?,
                // The volume comes from under who it greets, who come back from over it.
                Key::Loud => p.piece.surface.enter(0.0, px(10.0))?,
                Key::Greets => p.piece.surface.enter(0.0, -px(10.0))?,
                // The rest take the place of another.
                _ => p.piece.surface.enter(0.0, 0.0)?,
            }
        } else {
            p.piece.go(p.x, high - p.y, swing)?;
        }
    }
    Ok(())
}

/// And one that is no more goes. `card`: what is playing has just come; `stays`: something is.
pub(in crate::bar) fn goes(p: &Part, card: bool, stays: bool, way: f32, px: impl Fn(f32) -> f32) -> Result<()> {
    let up = px(10.0);
    go(p, card, stays, way, up)
}

fn go(p: &Part, card: bool, stays: bool, way: f32, up: f32) -> Result<()> {
    if let Some(pane) = &p.pane {
        return pane.glass.fade(0.0);
    }
    if let Way::Back(ms) = p.way {
        return lumbak_compose::leave_in(p.piece.surface.visual(), ms);
    }
    match p.key {
        // (Seen through the one that crosses it, if the card stays.)
        Key::Cover(_) if !card && stays => Ok(()),
        Key::Month(..) => month_goes(&p.piece.surface, way),
        Key::Greets => p.piece.surface.exit(0.0, -up),
        Key::Loud => p.piece.surface.exit(0.0, up),
        _ => p.piece.surface.leave(),
    }
}
