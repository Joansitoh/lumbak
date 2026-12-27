//! What Windows 8.1's white boxes share, the volume's and the clock's (docs/WINDOWS81.md): the line around, the grey foot
//! with a link in it, and the slider that goes up and down, which is the pane's too.
use super::*;

/// The grey of the foot and the line over it, how high it is, and its words.
const GREY: Color = Color { A: 255, R: 0xF0, G: 0xF4, B: 0xF9 };
const LINE: Color = Color { A: 255, R: 0xCC, G: 0xD9, B: 0xEA };
pub const FOOT: f32 = 42.0;
/// The knob, pointed at its right; and how wide the track is.
const KNOB: (f32, f32) = (20.0, 12.0);
const TRACK: f32 = 4.0;

/// What is around a white box and at its foot. It goes under what the box says, and stays as it is.
pub struct White {
    _parts: ([Plate; 3], Surface),
    /// Where the link answers.
    pub at: Shape,
}

impl White {
    /// In `body`, `wide` x `high` px, with `says` in the colour `accent` in the middle of its foot.
    pub fn new(painter: &Painter, scale: f32, body: &Rise, (wide, high): (f32, f32), accent: Color, says: &str) -> Result<White> {
        let px = |v: f32| (v * scale).round();
        let (thin, top) = (px(1.0).max(1.0), high - px(FOOT));
        let plate = |at: Shape, tint: Color| -> Result<Plate> {
            let plate = Plate::new(painter, at, tint)?;
            body.hold(plate.visual())?;
            Ok(plate)
        };
        let foot = plate(Shape { x: 0.0, y: top, w: wide, h: px(FOOT), r: 0.0 }, GREY)?;
        let line = plate(Shape { x: 0.0, y: top, w: wide, h: thin, r: 0.0 }, LINE)?;
        let around = plate(Shape { x: 0.0, y: 0.0, w: wide, h: high, r: 0.0 }, Color::default())?;
        around.edge(thin, accent)?;
        let link = words(painter, &Text::plain(painter, px(12.0), 400, accent)?, says)?;
        let (w, h) = (link.size().0 as f32, link.size().1 as f32);
        let x = ((wide - w) / 2.0).round();
        link.place(x, top + ((px(FOOT) - h) / 2.0).round())?;
        body.hold(link.visual())?;
        let at = super::around(&link, x, top + px(FOOT / 2.0), scale);
        Ok(White { _parts: ([foot, line, around], link), at })
    }
}

/// A slider that goes up: its track, and a knob painted once, which the compositor moves.
pub struct Tall {
    scale: f32,
    /// The middle of the track, its top, and how long it is.
    middle: f32,
    top: f32,
    long: f32,
    pub track: Plate,
    pub knob: Surface,
}

impl Tall {
    /// `colours`: the track's and the knob's.
    pub fn new(painter: &Painter, scale: f32, colours: [Color; 2], (middle, top): (f32, f32), long: f32) -> Result<Tall> {
        let px = |v: f32| (v * scale).round();
        let track = Plate::new(painter, Shape { x: middle - px(TRACK / 2.0), y: top, w: px(TRACK), h: long, r: 0.0 }, colours[0])?;
        let knob = Surface::new(painter, px(KNOB.0) as u32, px(KNOB.1) as u32)?;
        // (In a box of 24, as every drawing.)
        knob.paint(|dc| logo(dc, "M0 0H14L20 6L14 12H0z", (0.0, 0.0), 24.0 * scale, colours[1]))?;
        Ok(Tall { scale, middle, top, long, track, knob })
    }

    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// It shows `part`, 0 to 1 from its foot up: at once, or on its way there.
    pub fn slide(&self, part: f32, at_once: bool) -> Result<()> {
        let (x, y) = (self.middle - self.px(KNOB.0 / 2.0), self.top + (self.long - self.px(KNOB.1)) * (1.0 - part));
        if at_once { self.knob.put(x, y.round()) } else { self.knob.slide(x, y) }
    }

    /// Its length, for the pointer: its ends are at the middle of the knob's (`quick::part`).
    pub fn bar(&self) -> Shape {
        Shape { x: self.middle - self.px(KNOB.1 / 2.0), y: self.top, w: self.px(KNOB.1), h: self.long, r: 0.0 }
    }

    /// Where it can be taken: more than what shows.
    pub fn answers(&self) -> Shape {
        let (side, over) = (self.px(20.0), self.px(4.0));
        Shape { x: self.middle - side, y: self.top - over, w: 2.0 * side, h: self.long + 2.0 * over, r: 0.0 }
    }
}
