//! The Start menu's pins are put in order with the mouse: the one that is dragged goes with the pointer over the rest, which make
//! room as it goes, and where it is let go is its place. Lumbak's own menus alone: Windows' looks have theirs.
// ponytail: at the end of a list that is longer than what shows it doesn't roll by itself: the wheel does. A timer if that is missed.
use super::*;
use lumbak_core::blocks::Kind;
use lumbak_core::order;

/// A pin with the button down on it.
pub(super) struct Hand {
    /// Its place among the pins, as they are now.
    pin: usize,
    /// Where the button went down, and from the pin's corner to there.
    from: (f32, f32),
    off: (f32, f32),
    /// It has gone far enough not to be a click.
    moves: bool,
}

/// The place among those of the one whose middle is at that point: that of the pin that is there, or its own.
fn lands(places: &[Place], pin: usize, (x, y): (f32, f32)) -> usize {
    let there = |p: &&Place| x >= p.at.x && x < p.at.x + p.at.w && y >= p.at.y && y < p.at.y + p.at.h;
    let pins = places.iter().take_while(|p| p.key != Key::Used);
    pins.filter(there).find_map(|p| if let Key::Pin(i) = p.key { Some(i) } else { None }).unwrap_or(pin)
}

impl Open {
    /// The list the pins are in, where that is in the glass, and how much of it shows; if they show.
    fn pinned(&mut self) -> Option<(&mut Page, (f32, f32), (f32, f32))> {
        let (edge, top, size) = (self.edge, self.top, (self.room.wide, self.room.high));
        if self.page.list != List::Blocks {
            return matches!(self.page.list, List::Row | List::All).then_some((&mut self.page, (edge, top), size));
        }
        let grid = self.grid.as_mut().filter(|grid| !grid.editing())?;
        let at = (edge, top - grid.roll.to());
        grid.list(Kind::Pins).map(|(page, off, size)| (page, (at.0 + off.0, at.1 + off.1), size))
    }
}

impl Bar {
    /// The button went down there. If that is a pin of the Start menu, it may be about to be dragged. Whether it is.
    pub fn take_pin(&mut self, x: f32, y: f32) -> bool {
        let Some(Hit::Found(Some(pick @ (Pick::Thing(_) | Pick::Grid(Touch::Thing(Kind::Pins, _)))))) = self.hit(x, y) else { return false };
        let Some((Key::Pin(pin), at)) = self.start_place(Some(pick)) else { return false };
        let Some(open) = &mut self.start else { return false };
        // (One of the most used is no pin.)
        if matches!(pick, Pick::Thing(i) if open.page.places[..i].iter().any(|p| p.key == Key::Used)) {
            return false;
        }
        open.hand = Some(Hand { pin, from: (x, y), off: (x - at.x, y - at.y), moves: false });
        true
    }

    /// The pointer is there, with a pin in the hand: it goes along, and the others make room. Whether there is one.
    pub fn drag_pin(&mut self, painter: &Painter, start: &mut Start, (x, y): (f32, f32)) -> Result<bool> {
        let (Some(glass), far) = (self.start_at(), self.px(order::TRAVEL)) else { return Ok(false) };
        let Some(open) = &mut self.start else { return Ok(false) };
        let Some(mut hand) = open.hand.take() else { return Ok(false) };
        if !hand.moves && (x - hand.from.0).hypot(y - hand.from.1) < far {
            open.hand = Some(hand);
            return Ok(true);
        }
        // (With the list gone, by a key, there is nothing to drag.)
        let Some((page, corner, size)) = open.pinned() else { return Ok(false) };
        let (left, top) = (glass.x + corner.0, glass.y + corner.1);
        let Some(at) = page.places.iter().find(|p| p.key == Key::Pin(hand.pin)).map(|p| p.at) else { return Ok(false) };
        let down = page.roll.to();
        // (It stays where it can be seen.)
        let to = ((x - hand.off.0 - left).clamp(0.0, (size.0 - at.w).max(0.0)), (y - hand.off.1 - top).clamp(0.0, (size.1 - at.h).max(0.0)) + down);
        let place = lands(&page.places, hand.pin, (to.0 + at.w / 2.0, to.1 + at.h / 2.0));
        if !std::mem::replace(&mut hand.moves, true) {
            page.choose(None)?;
            if let Some(grid) = &mut open.grid {
                grid.unlit()?;
            }
        }
        let was = std::mem::replace(&mut hand.pin, place);
        let pin = hand.pin;
        open.hand = Some(hand);
        if was != pin {
            let mut pins: Vec<String> = start.pins[..start.pinned].iter().map(|p| p.0.clone()).collect();
            order::shift(&mut pins, was, pin);
            self.start_shows(painter, start, &pins)?;
        }
        if let Some((page, ..)) = self.start.as_mut().and_then(Open::pinned)
            && let Some(thing) = page.things.iter().find(|t| t.key == Key::Pin(pin))
        {
            let all = page.roll.visual().Children()?;
            all.Remove(thing.face.visual())?;
            all.InsertAtTop(thing.face.visual())?;
            thing.face.put(to.0, to.1)?;
        }
        Ok(true)
    }

    /// The button came up: the pin in the hand goes to its place. The order there is then, if one was dragged: else it was a click.
    pub fn drop_pin(&mut self, start: &Start) -> Result<Option<Vec<String>>> {
        let Some(open) = &mut self.start else { return Ok(None) };
        let Some(hand) = open.hand.take().filter(|hand| hand.moves) else { return Ok(None) };
        if let Some((page, ..)) = open.pinned()
            && let Some(thing) = page.things.iter().find(|t| t.key == Key::Pin(hand.pin))
        {
            thing.face.slide(thing.at.x, thing.at.y)?;
        }
        let near = open.near.take();
        self.point_start(near)?;
        Ok(Some(start.pins[..start.pinned].iter().map(|p| p.0.clone()).collect()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pin_lands_where_its_middle_is_and_only_among_the_pins() {
        let at = |x, y| Shape { x, y, w: 80.0, h: 80.0, r: 0.0 };
        let places = [(Key::Pinned, at(0.0, -100.0)), (Key::Pin(0), at(0.0, 0.0)), (Key::Pin(1), at(80.0, 0.0)), (Key::Used, at(0.0, 200.0)), (Key::Pin(2), at(0.0, 80.0))].map(|(key, at)| Place { key, at });
        assert_eq!([(40.0, 40.0), (81.0, 40.0), (40.0, 100.0), (40.0, -60.0), (300.0, 40.0)].map(|to| lands(&places, 0, to)), [0, 1, 0, 0, 0]);
    }
}
