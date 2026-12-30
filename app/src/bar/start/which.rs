//! Which menu is open: lumbak's own, or that of one of the looks. All that the rest asks of the Start menu comes here, and goes
//! on to the one there is, whose own file has what it does with it. An open folder's card goes before all of them.
use super::*;

#[derive(Clone, Copy, PartialEq)]
enum Which {
    /// lumbak's; or none, which does nothing of what it is told.
    Own,
    Ten,
    Eight,
    Seven,
    Pad,
}

impl Bar {
    /// (One menu at a time: the one there is goes before another comes.)
    fn which(&self) -> Which {
        match () {
            _ if self.ten.is_some() => Which::Ten,
            _ if self.eight.is_some() => Which::Eight,
            _ if self.seven.is_some() => Which::Seven,
            _ if self.pad.is_some() => Which::Pad,
            _ => Which::Own,
        }
    }

    /// That menu, taken out of the bar for both to be worked with, and put back whatever comes of it.
    fn lent<M, T: Default>(&mut self, of: fn(&mut Bar) -> &mut Option<M>, work: impl FnOnce(&mut Bar, &mut M) -> Result<T>) -> Result<T> {
        let Some(mut menu) = of(self).take() else { return Ok(T::default()) };
        let done = work(self, &mut menu);
        *of(self) = Some(menu);
        done
    }

    /// Whether the Start menu shows, on a glass of its own or on the pill's.
    pub fn starting(&self) -> bool {
        self.start.is_some() || self.which() != Which::Own
    }

    /// Windows 8.1's is open, which has all of the screen.
    pub(in crate::bar) fn start_covers(&self) -> bool {
        self.which() == Which::Eight
    }

    /// Where the menu is, while it shows.
    pub(in crate::bar) fn start_at(&self) -> Option<Shape> {
        match self.which() {
            Which::Own => self.start.as_ref().map(|open| if open.glass.is_some() { open.at } else { self.panel_at(Panel::Home) }),
            Which::Ten => self.ten.as_ref().map(|ten| ten.at),
            Which::Eight => self.eight.as_ref().map(|eight| eight.at),
            Which::Seven => self.seven.as_ref().map(|seven| seven.at),
            Which::Pad => self.pad.as_ref().map(|pad| pad.at),
        }
    }

    /// What is typed now.
    pub fn start_text(&self) -> &str {
        let field = match self.which() {
            Which::Own => self.start.as_ref().map(|open| &open.field),
            Which::Ten => self.ten.as_ref().map(|ten| &ten.field),
            Which::Eight => self.eight.as_ref().map(|eight| &eight.field),
            Which::Seven => self.seven.as_ref().map(|seven| &seven.field),
            Which::Pad => self.pad.as_ref().map(|pad| &pad.field),
        };
        field.map_or("", Field::text)
    }

    /// An Enter that was waiting for the apps isn't any more.
    pub(super) fn start_calm(&mut self) {
        let hurry = match self.which() {
            Which::Own => self.start.as_mut().map(|open| &mut open.hurry),
            Which::Ten => self.ten.as_mut().map(|ten| &mut ten.hurry),
            Which::Eight => self.eight.as_mut().map(|eight| &mut eight.hurry),
            Which::Seven => self.seven.as_mut().map(|seven| &mut seven.hurry),
            Which::Pad => self.pad.as_mut().map(|pad| &mut pad.hurry),
        };
        hurry.into_iter().for_each(|hurry| *hurry = false);
    }

    /// The pins are these, or what is most used is other, with the menu open: what is no longer there leaves, what
    /// comes, comes, and the rest makes room. (In the pill, the panel is told after this: `head`.)
    pub fn start_pinned(&mut self, painter: &Painter, start: &mut Start, pins: &[String]) -> Result<()> {
        match self.which() {
            Which::Own => self.start_shows(painter, start, pins)?,
            Which::Ten => self.ten_pinned(painter, start, pins)?,
            Which::Eight => self.eight_pinned(painter, start, pins)?,
            Which::Seven => self.seven_pinned(painter, start, pins)?,
            Which::Pad => self.pad_pinned(painter, start, pins)?,
        }
        self.start_turned(painter, start)
    }

    /// An icon the menu asked for was read.
    pub fn start_icons(&mut self, painter: &Painter, start: &mut Start) -> Result<()> {
        start.icons.arrived();
        self.card_icons(painter, start)?;
        match self.which() {
            Which::Own => self.own_icons(painter, start),
            Which::Ten => self.ten_icons(painter, start),
            Which::Eight => self.eight_icons(painter, start),
            Which::Seven => self.seven_icons(painter, start),
            Which::Pad => self.pad_icons(painter, start),
        }
    }

    /// What there is to find, or the user's name, was read. An Enter that was waiting for it is answered.
    pub fn start_read(&mut self, painter: &Painter, start: &mut Start, other: Option<bool>) -> Result<Option<Ask>> {
        match self.which() {
            Which::Own => self.own_read(painter, start, other),
            Which::Ten => self.ten_read(painter, start, other),
            Which::Eight => self.eight_read(painter, start, other),
            Which::Seven => self.seven_read(painter, start, other),
            Which::Pad => self.pad_read(painter, start, other),
        }
    }

    /// Something was typed: a letter, or what Windows makes of Backspace and the like.
    pub fn start_typed(&mut self, painter: &Painter, start: &mut Start, unit: u16) -> Result<()> {
        // (An open folder closes, and what is typed goes on as with none.)
        if self.start_card() {
            if unit < 0x20 || unit == 0x7F {
                return Ok(());
            }
            start.shut();
            self.start_pinned(painter, start, &start.buttons())?;
        }
        match self.which() {
            Which::Own => self.own_typed(painter, start, unit),
            Which::Ten => self.ten_typed(painter, start, unit),
            Which::Eight => self.eight_typed(painter, start, unit),
            Which::Seven => self.seven_typed(painter, start, unit),
            Which::Pad => self.pad_typed(painter, start, unit),
        }
    }

    /// A key that isn't text: Esc empties the field and then closes the menu, Enter does what is chosen, and the arrows and
    /// their like choose.
    pub fn start_key(&mut self, painter: &Painter, start: &mut Start, key: usize) -> Result<Option<Ask>> {
        if self.start_card() {
            return self.card_key(start, key);
        }
        match self.which() {
            Which::Own => self.own_key(painter, start, key),
            Which::Ten => self.lent(|bar| &mut bar.ten, |bar, ten| bar.ten_key(painter, start, ten, key)),
            Which::Eight => self.lent(|bar| &mut bar.eight, |bar, eight| bar.eight_key(painter, start, eight, key)),
            Which::Seven => self.lent(|bar| &mut bar.seven, |bar, seven| bar.seven_key(painter, start, seven, key)),
            Which::Pad => self.lent(|bar| &mut bar.pad, |bar, pad| bar.pad_key(painter, start, pad, key)),
        }
    }

    /// The wheel turned over the menu, with the pointer at `at`: the list rolls, and the light is under whatever comes to be there.
    pub fn start_wheel(&mut self, painter: &Painter, start: &mut Start, at: (f32, f32), notches: f32) -> Result<()> {
        if self.start_card() {
            return self.card_wheel(at, notches);
        }
        match self.which() {
            Which::Own => self.own_wheel(painter, start, at, notches),
            Which::Ten => self.ten_wheel(painter, start, at, notches),
            Which::Eight => self.eight_wheel(painter, start, at, notches),
            Which::Seven => self.seven_wheel(painter, start, at, notches),
            Which::Pad => self.pad_wheel(painter, start, at, notches),
        }
    }

    /// The pointer moved, with the menu open or not: what it is on is chosen.
    pub(in crate::bar) fn point_start(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        if self.start_card() {
            return self.card_point(at);
        }
        match self.which() {
            Which::Own => self.own_point(at),
            Which::Ten => self.ten_point(at),
            Which::Eight => self.eight_point(at),
            Which::Seven => self.seven_point(at),
            Which::Pad => self.pad_point(at),
        }
    }

    /// A click on something of the menu.
    pub fn start_pick(&mut self, painter: &Painter, start: &mut Start, pick: Pick) -> Result<Option<Ask>> {
        match pick {
            Pick::In(i) => Ok(start.starts(Key::In(i))),
            Pick::Name => self.name_start(painter, start).map(|()| None),
            Pick::Out => Ok(self.card_shuts(start)),
            Pick::Ten(spot) => self.lent(|bar| &mut bar.ten, |bar, ten| bar.ten_do(painter, start, ten, spot, false)),
            Pick::Eight(spot) => self.lent(|bar| &mut bar.eight, |bar, eight| bar.eight_do(painter, start, eight, spot, false)),
            Pick::Seven(spot) => self.lent(|bar| &mut bar.seven, |bar, seven| bar.seven_do(painter, start, seven, spot, false)),
            Pick::Pad(spot) => self.lent(|bar| &mut bar.pad, |bar, pad| bar.pad_do(painter, start, pad, spot)),
            Pick::Grid(touch) => self.grid_pick(painter, start, touch),
            _ => self.own_pick(painter, start, pick),
        }
    }

    /// The place of the list `pick` is, or that of what Enter is for: what is there, and its box on the screen.
    pub(super) fn start_place(&mut self, pick: Option<Pick>) -> Option<(Key, Shape)> {
        if self.start_card() {
            return self.card_spot(pick);
        }
        match (self.which(), pick) {
            (Which::Own, _) => self.own_spot(pick),
            (Which::Ten, None) => self.ten_place(None),
            (Which::Ten, Some(Pick::Ten(spot))) => self.ten_place(Some(spot)),
            (Which::Eight, None) => self.eight_place(None),
            (Which::Eight, Some(Pick::Eight(spot))) => self.eight_place(Some(spot)),
            (Which::Seven, None) => self.seven_place(None),
            (Which::Seven, Some(Pick::Seven(spot))) => self.seven_place(Some(spot)),
            (Which::Pad, None) => self.pad_place(None),
            (Which::Pad, Some(Pick::Pad(spot))) => self.pad_place(Some(spot)),
            _ => None,
        }
    }

    /// Where the pins are, if they show. (Windows 7's have no order of the user's, nor folders.)
    pub(super) fn pins_lane(&self) -> Option<folder::Lane<'_>> {
        match self.which() {
            Which::Own => self.own_lane(),
            Which::Ten => self.ten.as_ref()?.lane(),
            Which::Eight => self.eight.as_ref()?.lane(),
            Which::Seven => None,
            Which::Pad => self.pad.as_ref()?.lane(),
        }
    }

    /// Nothing of the menu is lit.
    pub(super) fn start_unlit(&mut self) -> Result<()> {
        if let Some(done) = self.card_unlit() {
            return done;
        }
        match self.which() {
            Which::Own => self.own_unlit(),
            Which::Ten => self.ten_point(None),
            Which::Eight => self.eight_lights(None),
            Which::Seven => self.seven_point(None),
            Which::Pad => self.pad_lights(None),
        }
    }

    /// The light goes under that pin.
    pub(super) fn start_light(&mut self, key: Key) -> Result<()> {
        let Some(i) = self.pins_lane().and_then(|lane| lane.places.iter().position(|p| p.key == key)) else { return Ok(()) };
        match self.which() {
            Which::Own => self.own_light(i),
            Which::Ten => self.ten_lights(i),
            Which::Eight => self.eight_lights(Some(i)),
            Which::Seven => Ok(()),
            Which::Pad => self.pad_lights(Some(i)),
        }
    }

    /// An app of the open folder, as the menu it is in has its pins; and its icon on it.
    pub(super) fn card_thing(&self, painter: &Painter, start: &mut Start, place: &Place) -> Result<Thing> {
        match (&self.ten, &self.eight) {
            (Some(ten), _) => self.ten_thing(painter, start, &ten.pens, place, false),
            (_, Some(eight)) => self.eight_thing(painter, start, &eight.pens, place),
            _ => self.thing(painter, start, place, false),
        }
    }

    pub(super) fn card_dress(&self, painter: &Painter, start: &mut Start, thing: &mut Thing, late: bool) -> Result<()> {
        match self.which() {
            Which::Ten => self.ten_dress(painter, start, thing, late),
            Which::Eight => self.eight_dress(painter, start, thing, late),
            _ => self.dress(painter, start, thing, late),
        }
    }

    /// The menu of one of Windows' looks is played by itself, after `first`; else nothing is, and it says so. (`--fake-start`)
    pub fn pretend_ten(&self, first: impl FnOnce() + Send + 'static) -> bool {
        match self.which() {
            Which::Ten => self.play_ten(first),
            Which::Eight => self.play_eight(first),
            Which::Seven => self.play_seven(first),
            Which::Own | Which::Pad => return false,
        }
        true
    }
}
