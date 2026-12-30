//! The Start menu's pins are put in order with the mouse, and together: the one that is dragged goes with the pointer over the
//! rest, which make room as it goes, and where it is let go is its place. Held for a moment over the middle of another, the two
//! are a folder. An app of an open one has its place among those on its card, and out of that it is a pin again. The rules are the
//! bar's (`lumbak_core::folders`). Windows 7's list has no order of its own hand.
// ponytail: at the end of a list that is longer than what shows it doesn't roll by itself: the wheel does. A timer if that is missed.
use super::folder::Lane;
use super::*;
use lumbak_core::folders::{self, HOLD, Over};
use lumbak_core::order;
use lumbak_core::state::State;
use lumbak_core::tiles;

/// Over what a pin that is held there goes in with.
const RING: Color = Color { A: 60, ..WHITE };

/// A pin with the button down on it, or an app of the open folder.
pub(super) struct Hand {
    /// What it was when the button went down; and, once it moves, the app or the folder it is.
    was: Key,
    held: String,
    /// Where the button went down, from the pin's corner to there, and where the pointer is.
    from: (f32, f32),
    off: (f32, f32),
    at: (f32, f32),
    /// It has gone far enough not to be a click.
    moves: bool,
    /// The menu's pins and folders, as they are now.
    own: State,
    /// Over the middle of which it waits, since when, and the light on that.
    onto: Option<(String, Instant, Plate)>,
}

/// A tile whose corner is in the hand (`start81.rs`): which, where it was, and where the button went down.
pub(super) struct Sizing {
    app: String,
    at: Shape,
    from: (f32, f32),
    moves: bool,
}

/// What one that is dragged asks for.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Aim {
    Stay,
    /// That place among the pins, or among the apps of the folder it is in.
    To(usize),
    /// It waits over that one.
    On(usize),
    /// Out of the open folder.
    Out,
}

/// What `held` asks for, with its middle at that point; it `joins` some of the pins.
fn aim(places: &[Place], held: Key, (x, y): (f32, f32), joins: impl Fn(usize) -> bool) -> Aim {
    let within = |p: &&Place| x >= p.at.x && x < p.at.x + p.at.w && y >= p.at.y && y < p.at.y + p.at.h;
    // (The most used go after the pins, and are none.)
    let pins = places.iter().take_while(|p| p.key != Key::Used && !matches!(p.key, Key::Shelf(pad::Shelf::Used, _)));
    let under = pins.filter(within).find(|p| matches!(p.key, Key::In(_) | Key::Pin(_)));
    match (held, under.map(|p| (p.key, p.at))) {
        (Key::In(n), Some((Key::In(k), _))) if k != n => Aim::To(k),
        (Key::Pin(n), Some((Key::Pin(k), at))) if k != n && joins(k) => {
            let far = ((x - at.x - at.w / 2.0) / at.w, (y - at.y - at.h / 2.0) / at.h);
            let way = places.iter().find(|p| p.key == held).map_or((0.0, 0.0), |p| (at.x - p.at.x, at.y - p.at.y));
            match folders::over_one(n, k, far, way) {
                Over::On(k) => Aim::On(k),
                Over::Place(to) if to != n => Aim::To(to),
                _ => Aim::Stay,
            }
        }
        (Key::Pin(n), Some((Key::Pin(k), _))) if k != n => Aim::To(k),
        _ => Aim::Stay,
    }
}

/// Where the one in the hand is on the strip, for the pointer to have it where it took it; as far as what shows goes.
fn follows(lane: &Lane, at: Shape, hand: &Hand) -> (f32, f32) {
    let ((left, top), down) = (lane.from(), lane.roll.to());
    let (x, y) = (hand.at.0 - hand.off.0 - left, hand.at.1 - hand.off.1 - top);
    let (from, to) = if lane.aside { ((down, 0.0), (down + lane.size.0 - at.w, lane.size.1 - at.h)) } else { ((0.0, down), (lane.size.0 - at.w, down + lane.size.1 - at.h)) };
    (x.clamp(from.0, to.0.max(from.0)), y.clamp(from.1, to.1.max(from.1)))
}

/// And the point its middle asks for a place with: it goes up to the sides of what shows, or it could never be let go past what
/// is at one of them.
fn asks(lane: &Lane, at: Shape, hand: &Hand) -> (f32, f32) {
    let ((left, top), down) = (lane.from(), lane.roll.to());
    let (x, y) = (hand.at.0 - hand.off.0 - left + at.w / 2.0, hand.at.1 - hand.off.1 - top + at.h / 2.0);
    let from = if lane.aside { (down, 0.0) } else { (0.0, down) };
    let within = |v: f32, from: f32, size: f32| v.clamp(from + 1.0, from + size.max(3.0) - 1.0);
    (within(x, from.0, lane.size.0), within(y, from.1, lane.size.1))
}

impl Start {
    /// The pins that are the user's, each as a button of the bar.
    pub(super) fn buttons(&self) -> Vec<String> {
        self.pins[..self.pinned].iter().map(|p| p.0.clone()).collect()
    }

    /// How big each pin's tile is.
    pub(super) fn sizes_of(&self) -> Vec<tiles::Size> {
        self.pins.iter().map(|pin| self.sizes.iter().find(|one| one.0.eq_ignore_ascii_case(folders::own(&pin.0))).map_or((1, 1), |one| one.1)).collect()
    }

    /// That one is to be as big as that. Whether it was of another size.
    fn sized(&mut self, app: &str, to: tiles::Size) -> bool {
        let was = self.sizes.iter().position(|one| one.0.eq_ignore_ascii_case(app));
        if was.map_or((1, 1), |n| self.sizes[n].1) == to {
            return false;
        }
        was.map(|n| self.sizes.remove(n));
        // (Those that are pinned no more are forgotten with it.)
        let pins = &self.pins;
        self.sizes.retain(|one| pins.iter().any(|pin| folders::own(&pin.0).eq_ignore_ascii_case(&one.0)));
        if to != (1, 1) {
            self.sizes.push((app.to_string(), to));
        }
        true
    }

    /// Where that one is now: one of them, or of the open folder's.
    fn place_of(&self, held: &str) -> Option<Key> {
        let there = |p: &(String, String)| p.0.eq_ignore_ascii_case(held);
        self.folding.inside.iter().position(there).map(Key::In).or_else(|| self.pins[..self.pinned].iter().position(there).map(Key::Pin))
    }
}

impl Bar {
    /// The button went down there. If that is a pin of the Start menu, it may be about to be dragged. Whether it is.
    pub fn take_pin(&mut self, start: &Start, x: f32, y: f32) -> bool {
        let Some(Hit::Found(pick @ Some(_))) = self.hit(x, y) else { return false };
        let Some((was @ (Key::Pin(_) | Key::In(_)), at)) = self.start_place(pick) else { return false };
        if self.lane().is_none() {
            return false;
        }
        // (By its corner it is made bigger. Not one that is lent, nor of the card.)
        if let (Some((i, at)), Key::Pin(_)) = (self.eight_corner((x, y)).filter(|corner| corner.0 < start.pinned), was) {
            self.starts.sizing = Some(Sizing { app: folders::own(&start.pins[i].0).to_string(), at, from: (x, y), moves: false });
            return true;
        }
        self.starts.hand = Some(Hand { was, held: String::new(), from: (x, y), off: (x - at.x, y - at.y), at: (x, y), moves: false, own: State::default(), onto: None });
        true
    }

    /// The pointer is there, with a pin in the hand: it goes along, and the others make room. Whether there is one.
    pub fn drag_pin(&mut self, painter: &Painter, start: &mut Start, (x, y): (f32, f32)) -> Result<bool> {
        let far = self.px(order::TRAVEL);
        if let Some(mut sizing) = self.starts.sizing.take() {
            sizing.moves |= (x - sizing.from.0).hypot(y - sizing.from.1) >= far;
            // (By as much as the corner has gone from where it was taken.)
            let to = (x + sizing.at.x + sizing.at.w - sizing.from.0, y + sizing.at.y + sizing.at.h - sizing.from.1);
            if sizing.moves && start.sized(&sizing.app, self.eight_cells(sizing.at, to)) {
                self.start_pinned(painter, start, &start.buttons())?;
            }
            self.starts.sizing = Some(sizing);
            return Ok(true);
        }
        let Some(mut hand) = self.starts.hand.take() else { return Ok(false) };
        hand.at = (x, y);
        if !hand.moves && (x - hand.from.0).hypot(y - hand.from.1) < far {
            self.starts.hand = Some(hand);
            return Ok(true);
        }
        if !std::mem::replace(&mut hand.moves, true) {
            // (One of the most used is no pin, nor one that is lent.)
            let Some((held, _)) = start.pin(hand.was).filter(|_| !matches!(hand.was, Key::Pin(i) if i >= start.pinned)) else { return Ok(false) };
            hand.held = held.clone();
            hand.own = State { pins: folders::unfold(&start.buttons()), folders: start.folding.all.clone(), tile_sizes: start.sizes.clone(), ..State::default() };
            self.start_unlit()?;
        }
        // (With the list gone, by a key, there is nothing to drag.)
        let Some(aim) = self.aimed(start, &hand) else { return Ok(false) };
        let buttons = start.buttons();
        let onto = if let Aim::On(k) = aim { Some(&buttons[k]) } else { None };
        if hand.onto.as_ref().map(|o| &o.0) != onto {
            if let Some(old) = hand.onto.take() {
                old.2.fade(0.0)?;
                self.bin(old);
            }
            if let (Some(onto), Some(lane), Aim::On(k)) = (onto, self.lane(), aim)
                && let Some(at) = lane.place(Key::Pin(k))
            {
                let ring = Plate::new(painter, at, RING)?.hidden()?;
                lane.roll.hold(ring.visual())?;
                ring.fade_after(HOLD.as_millis() as u32, 1.0)?;
                hand.onto = Some((onto.clone(), Instant::now(), ring));
            }
        }
        let own = &mut hand.own;
        match (aim, start.place_of(&hand.held)) {
            (Aim::To(to), Some(Key::Pin(n))) => {
                let mut buttons = buttons;
                order::shift(&mut buttons, n, to);
                own.pins = folders::unfold(&buttons);
            }
            (Aim::To(to), _) => folders::shift(own, &hand.held, to),
            (Aim::Out, _) => {
                folders::take_out(own, &hand.held);
                start.shut(); // (the card goes, and it is in the hand over the pins)
            }
            _ => {}
        }
        if !matches!(aim, Aim::Stay | Aim::On(_)) {
            self.start_ordered(painter, start, &hand.own)?;
            self.start_unlit()?;
        }
        if let (Some(key), Some(lane)) = (start.place_of(&hand.held), self.lane())
            && let Some(thing) = lane.things.iter().find(|t| t.key == key)
        {
            let all = lane.roll.visual().Children()?;
            all.Remove(thing.face.visual())?;
            all.InsertAtTop(thing.face.visual())?;
            let (x, y) = follows(&lane, thing.at, &hand);
            thing.face.put(x, y)?;
        }
        self.starts.hand = Some(hand);
        Ok(true)
    }

    /// What the one in the hand asks for where it is; none if it isn't there any more.
    fn aimed(&self, start: &Start, hand: &Hand) -> Option<Aim> {
        let (key, lane) = (start.place_of(&hand.held)?, self.lane()?);
        let at = lane.place(key)?;
        if self.off_the_card(hand.at) {
            return Some(Aim::Out);
        }
        let point = asks(&lane, at, hand);
        // (Asked about itself: whether it can be in a folder at all.)
        let joins = |k: usize| if key == Key::Pin(k) { !folders::is(&hand.held) } else { folders::joins(&hand.held, &start.pins[k].0) };
        Some(aim(lane.places, key, point, joins))
    }

    /// The menu shows its pins and its folders as they are in the hand.
    fn start_ordered(&mut self, painter: &Painter, start: &mut Start, own: &State) -> Result<()> {
        start.folding.all.clone_from(&own.folders);
        self.start_pinned(painter, start, &own.start_buttons())
    }

    /// The button came up: the pin in the hand goes to its place, or into what it was held over. The pins and the folders there are
    /// then, if one was dragged: else it was a click.
    pub fn drop_pin(&mut self, painter: &Painter, start: &mut Start) -> Result<Option<State>> {
        if let Some(sizing) = self.starts.sizing.take() {
            let own = State { pins: folders::unfold(&start.buttons()), folders: start.folding.all.clone(), tile_sizes: start.sizes.clone(), ..State::default() };
            return Ok(sizing.moves.then_some(own));
        }
        let Some(mut hand) = self.starts.hand.take().filter(|hand| hand.moves) else { return Ok(None) };
        if let Some(onto) = hand.onto.take() {
            onto.2.fade(0.0)?;
            if onto.1.elapsed() >= HOLD {
                folders::put(&mut hand.own, &hand.held, &onto.0, &start.buttons());
                self.start_ordered(painter, start, &hand.own)?;
            }
            self.bin(onto);
        }
        if let (Some(key), Some(lane)) = (start.place_of(&hand.held), self.lane())
            && let Some(thing) = lane.things.iter().find(|t| t.key == key)
        {
            thing.face.slide(thing.at.x, thing.at.y)?;
        }
        self.point_start(None)?;
        self.point_start(Some(hand.at))?;
        Ok(Some(hand.own))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pin_goes_where_its_middle_is_and_waits_over_another() {
        let at = |x, y| Shape { x, y, w: 80.0, h: 80.0, r: 0.0 };
        let places = vec![(Key::Pinned, at(0.0, -100.0)), (Key::Pin(0), at(0.0, 0.0)), (Key::Pin(1), at(80.0, 0.0)), (Key::Used, at(0.0, 200.0)), (Key::Pin(2), at(0.0, 80.0))].into_iter().map(|(key, at)| Place { key, at }).collect::<Vec<_>>();
        let to = |places: &[Place], held, to| aim(places, held, to, |_| true);
        assert_eq!([(40.0, 40.0), (81.0, 40.0), (120.0, 40.0), (150.0, 40.0), (40.0, 100.0), (40.0, -60.0), (300.0, 40.0)].map(|p| to(&places, Key::Pin(0), p)), [Aim::Stay, Aim::Stay, Aim::On(1), Aim::To(1), Aim::Stay, Aim::Stay, Aim::Stay]);
        // One that goes with none changes places at once.
        assert_eq!(aim(&places, Key::Pin(0), (81.0, 40.0), |_| false), Aim::To(1));
        // On an open folder's card, about its apps.
        let places = [Place { key: Key::In(0), at: at(0.0, 0.0) }, Place { key: Key::In(1), at: at(80.0, 0.0) }];
        assert_eq!([(120.0, 40.0), (40.0, 40.0), (200.0, 40.0)].map(|p| to(&places, Key::In(0), p)), [Aim::To(1), Aim::Stay, Aim::Stay]);
    }
}
