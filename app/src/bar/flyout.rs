//! What comes out of Windows 10's bar at its right end, for that look (`docs/WINDOWS10.md`, section 3): the volume,
//! the calendar and the notifications. Square and dark, in the corner on the bar's top edge; one at a time, and each
//! only another layout over what v2 already knows and does: a click answers with the same [`Spot`]s as v2's own panels.
//!
//! Each is a [`Rise`], made when it opens and dropped when it has gone: closed there is no surface and no timer.
pub(in crate::bar) use pretend::tell;
pub use pretend::{NOBODY, pretend};
use super::start::Light;
use super::*;
use lumbak_compose::Rise;
use lumbak_platform::notes::Note;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

mod pretend;
mod actions;
mod calendar;
mod charm;
mod frame7;
mod notes;
mod notes7;
mod rows7;
mod volume;
mod volume7;
mod volume81;
mod white;

pub(super) use frame7::{BAND, BANDS, BLACK, CHOSEN, GREY, HOT, INSIDE, LINK, ROUND, light, underline};

/// All the rows of quick actions show under the notifications, not only the first. The loop has it from the state file,
/// and changes it there with a click on [`Spot::Fold`].
pub static UNFOLDED: AtomicBool = AtomicBool::new(false);

pub(super) struct Flyout {
    panel: Panel,
    /// Where it is, px of the screen's window; and all of it, of which the end away from the bar may be folded away.
    at: Shape,
    whole: Shape,
    what: What,
    body: Rise,
    /// Where the pointer was last said to be.
    under: Option<(f32, f32)>,
}

enum What {
    Volume(volume::Volume),
    Tall(volume81::Volume),
    Calendar(Box<calendar::Calendar>),
    // (Much more than the volume.)
    Notes(Box<notes::Notes>),
    // Windows 7's: its volume, and its network and battery.
    Seven(Box<volume7::Volume>),
    Rows(Box<rows7::Rows>),
}

impl Flyout {
    /// What can be clicked, and where in the whole of it.
    fn spots(&self) -> &[(Shape, Spot)] {
        match &self.what {
            What::Volume(volume) => volume.spots(),
            What::Tall(volume) => volume.spots(),
            What::Calendar(calendar) => calendar.spots(),
            What::Notes(notes) => notes.spots(),
            What::Seven(volume) => volume.spots(),
            What::Rows(rows) => rows.spots(),
        }
    }
}

/// Something said, with what is painted of it. Another one takes its place.
struct Said<T> {
    says: T,
    on: Surface,
}

/// It says something else, painted already: one goes as the other comes, or at once in what has just been made (`new`).
/// The old one, to be kept until it has gone.
fn change<T>(what: &mut Said<T>, says: T, on: Surface, new: bool) -> Result<Surface> {
    let old = std::mem::replace(what, Said { says, on }).on;
    if !new {
        what.on.enter(0.0, 0.0)?;
        old.leave()?;
    }
    Ok(old)
}

/// Words by themselves, to be put somewhere.
pub(super) fn words(painter: &Painter, pen: &Text, what: &str) -> Result<Surface> {
    let (w, h) = pen.measure(what)?;
    let on = Surface::new(painter, w as u32, h as u32)?;
    on.paint(|dc| pen.draw(dc, what, 0.0, 0.0, f32::MAX))?;
    Ok(on)
}

/// What answers around a link that starts at `x`: more than its words, on their `middle`.
fn around(link: &Surface, x: f32, middle: f32, scale: f32) -> Shape {
    let (side, h) = ((8.0 * scale).round(), (28.0 * scale).round());
    Shape { x: x - side, y: middle - (h / 2.0).round(), w: link.size().0 as f32 + 2.0 * side, h, r: 0.0 }
}

/// Windows 10's slider: a line, the part of it that is full, and its knob, 8 x 24.
struct Slider {
    scale: f32,
    /// Where the knob goes, from its left side at one end to its right one at the other; and the line's middle.
    from: f32,
    long: f32,
    middle: f32,
    line: [Plate; 2],
    knob: Plate,
}

impl Slider {
    fn new(painter: &Painter, scale: f32, accent: Tint, from: f32, long: f32, middle: f32) -> Result<Self> {
        let plate = |tint| Plate::new(painter, Shape::default(), tint);
        Ok(Slider { scale, from, long, middle, line: [plate(Color { A: 102, ..WHITE }.into())?, plate(accent)?], knob: plate(accent)? })
    }

    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// What it is made of, for something to hold.
    fn plates(&self) -> impl Iterator<Item = &Plate> {
        self.line.iter().chain([&self.knob])
    }

    /// It shows `part`, 0 to 1: at once, or on its way there.
    fn slide(&self, part: f32, at_once: bool) -> Result<()> {
        let (thick, w, h) = (self.px(2.0), self.px(8.0), self.px(24.0));
        let x = self.from + (self.long - w) * part;
        let line = |w: f32| Shape { x: self.from, y: self.middle - (thick / 2.0).round(), w, h: thick, r: 0.0 };
        let knob = Shape { x, y: self.middle - (h / 2.0).round(), w, h, r: self.px(4.0) };
        let all = [(&self.line[0], line(self.long)), (&self.line[1], line(x - self.from)), (&self.knob, knob)];
        all.into_iter().try_for_each(|(plate, to)| if at_once { plate.put(to) } else { plate.go(to) })
    }

    /// Its length, for the pointer: its ends are at the middle of the knob's (`home::along`).
    fn bar(&self) -> Shape {
        Shape { x: self.from, y: self.middle, w: self.long, h: self.px(8.0), r: 0.0 }
    }

    /// Where it can be taken: more than what shows.
    fn answers(&self) -> Shape {
        let (side, h) = (self.px(4.0), self.px(40.0));
        Shape { x: self.from - side, y: self.middle - self.px(20.0), w: self.long + 2.0 * side, h, r: 0.0 }
    }
}

/// The notifications a click there puts away, by Windows' ids.
pub fn put_away(spot: Spot, held: &[Note]) -> Vec<u32> {
    let sender = |id| held.iter().find(|n| n.id == id).map(Note::sender);
    let goes = |n: &&Note| match spot {
        Spot::Clear => true,
        Spot::Dismiss(id) => n.id == id,
        Spot::Forget(id) => sender(id) == Some(n.sender()),
        _ => false,
    };
    held.iter().filter(goes).map(|n| n.id).collect()
}

/// The battery's sign among the system's.
fn of_power(sign: char) -> bool {
    matches!(sign, '\u{EBA0}'..='\u{EBB5}' | '\u{EC02}')
}

/// The sound's sign among the system's.
fn of_sound(sign: char) -> bool {
    matches!(sign, '\u{E992}'..='\u{E995}' | '\u{E74F}')
}

/// What one of the system's signs is about, as the tray keeps its place by (`drawer::SIGN`).
pub(super) fn kind(sign: char) -> &'static str {
    match sign {
        _ if crate::feeds::writing::is(sign) => "language",
        _ if of_sound(sign) || sign == '\u{E767}' => "sound",
        _ if of_power(sign) => "battery",
        _ => "network",
    }
}

impl Bar {
    /// Which of these a click there opens, if it does.
    pub fn flyout_of(&self, on: Hit) -> Option<Panel> {
        match on {
            _ if self.writes(on) => None,
            Hit::Sign(n) if self.system.chars().nth(n).is_some_and(of_sound) => Some(Panel::Volume),
            Hit::Sign(n) if self.skin()?.aero() => Some(if self.system.chars().nth(n).is_some_and(of_power) { Panel::Power } else { Panel::Network }),
            Hit::Clock if self.flat() => Some(Panel::Calendar),
            Hit::Clock if self.joined() => None,
            Hit::Clock if self.month_apart() || self.news_panel() == Panel::Month => Some(Panel::Month),
            Hit::Widget(Widget::Notes) => Some(Panel::Widget(Widget::Notes)),
            // (By the time, in the status pill, or the button of a flat bar.)
            Hit::Notes => Some(self.news_panel()),
            // (Windows 8.1's pane is of the network and the battery too.)
            Hit::Sign(_) if self.windows81() => Some(Panel::Notes),
            _ => None,
        }
    }

    /// The sound's sign on the bar.
    pub(super) fn sound_sign(&self) -> Option<Hit> {
        self.system.chars().position(of_sound).map(Hit::Sign)
    }

    /// The network's, which is neither that nor the battery's.
    pub(super) fn network_sign(&self) -> Option<Hit> {
        self.system.chars().position(|c| kind(c) == "network").map(Hit::Sign)
    }

    pub(super) fn power_sign(&self) -> Option<Hit> {
        self.system.chars().position(of_power).map(Hit::Sign)
    }

    /// The frame one of these has in that look, with a band for a link or for two.
    fn glazed(&self, two: bool) -> &'static lumbak_compose::Coat {
        match (self.titled(), two) {
            (false, false) => &skin::FRAME,
            (false, true) => &skin::FRAMES,
            (true, false) => &skin::VISTA_FRAME,
            (true, true) => &skin::VISTA_FRAMES,
        }
    }

    /// A frame of Windows 7's glass, for one of these.
    fn rise7(&self, painter: &Painter, at: Shape, frame: &'static lumbak_compose::Coat) -> Result<Rise> {
        let f = self.flat.as_ref().ok_or(windows::Win32::Foundation::E_UNEXPECTED)?;
        f.dye().rise(painter, &self.screen, Shape { r: self.curve(Kind::Board), ..at }, frame)
    }

    fn flyout(&self) -> Option<&Flyout> {
        self.flat.as_ref()?.flyout.as_ref()
    }

    fn take_flyout(&mut self, panel: Panel) -> Option<Flyout> {
        self.flat.as_mut()?.flyout.take_if(|fly| fly.panel == panel)
    }

    fn put_flyout(&mut self, fly: Flyout) {
        if let Some(flat) = &mut self.flat {
            flat.flyout = Some(fly);
        }
    }

    pub(super) fn flyout_at(&self) -> Option<Shape> {
        self.flyout().map(|fly| fly.at)
    }

    /// In the corner at the bar's end, `w` x `h` px: where such a thing stands. (Where the bar is when it is in: it comes back
    /// for it.)
    fn corner_of(&self, w: f32, h: f32) -> Shape {
        self.on_foot(self.ten_foot(), f32::MAX, (w, h), 0.0)
    }

    /// `w` x `h` px over that sign of the bar, `away` px from the bar: within the screen's sides.
    fn over_sign(&self, on: Option<Hit>, (w, h): (f32, f32), away: f32) -> Shape {
        self.on_foot(self.ten_foot() - away, on.map_or(f32::MAX, |on| self.middle(on)), (w, h), away)
    }

    /// The one that is open goes, unless it is `to`.
    pub(super) fn flyout_away(&mut self, to: Option<Panel>) -> Result<()> {
        let aside = !self.aero();
        if let Some(mut fly) = self.flat.as_mut().and_then(|flat| flat.flyout.take_if(|fly| to != Some(fly.panel))) {
            // (As each came.)
            if fly.panel == Panel::Notes && aside { fly.body.go_aside()? } else { fly.body.go()? }
            if let What::Calendar(calendar) = &mut fly.what {
                calendar.stop();
            }
            self.bin(fly);
        }
        Ok(())
    }

    /// What of it is at that point of the screen's window.
    pub(super) fn hit_flyout(&self, x: f32, y: f32) -> Option<Hit> {
        let fly = self.flyout().filter(|fly| fly.at.has(x, y))?;
        let (x, y) = (x - fly.whole.x, y - fly.whole.y);
        let spot = fly.spots().iter().find(|(at, _)| at.has(x, y)).map(|(_, spot)| *spot);
        Some(match spot {
            None | Some(Spot::Ground) => Hit::Flyout,
            // What the quick settings have too. (Where the slider is and how far along it the pointer is, `Bar::grab`
            // works out.)
            Some(spot @ (Spot::Mute | Spot::Volume | Spot::Outputs | Spot::Output(_) | Spot::Bright(_) | Spot::Tile(_) | Spot::Fold | Spot::Mode(_) | Spot::Go(_) | Spot::Over(_) | Spot::Lock | Spot::Leave(_))) => Hit::Quick(spot, 0.0),
            Some(spot) => Hit::Home(spot),
        })
    }

    /// Where the slider of the one that is open is in the screen's window, if it has one.
    pub(super) fn slider_at(&self) -> Option<Shape> {
        let fly = self.flyout()?;
        let bar = match &fly.what {
            What::Volume(volume) => volume.slider().bar(),
            What::Tall(volume) => volume.slider().bar(),
            What::Notes(notes) => notes.below().bar()?,
            What::Seven(volume) => volume.slider().bar(),
            What::Calendar(_) | What::Rows(_) => return None,
        };
        Some(Shape { x: fly.whole.x + bar.x, y: fly.whole.y + bar.y, ..bar })
    }

    /// It shows `part`, 0 to 1: at once, or on its way there.
    pub(super) fn slide_flyout(&self, part: f32, at_once: bool) -> Result<()> {
        match self.flyout().map(|fly| &fly.what) {
            Some(What::Volume(volume)) => volume.slide(part, at_once),
            Some(What::Seven(volume)) => volume.slide(part, at_once),
            Some(What::Tall(volume)) => volume.slide(part, at_once),
            Some(What::Notes(notes)) => notes.below().slide(part, at_once),
            _ => Ok(()),
        }
    }

    /// The pointer is there: what it is on is lit.
    pub(super) fn point_flyout(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        let Some(fly) = self.flat.as_mut().and_then(|flat| flat.flyout.as_mut()) else { return Ok(()) };
        fly.under = at;
        let on = at.filter(|(x, y)| fly.at.has(*x, *y)).and_then(|(x, y)| fly.spots().iter().copied().find(|(at, _)| at.has(x - fly.whole.x, y - fly.whole.y)));
        match &mut fly.what {
            What::Volume(volume) => volume.point(on),
            What::Tall(volume) => volume.point(on),
            What::Calendar(calendar) => calendar.point(on),
            What::Notes(notes) => notes.point(on),
            What::Seven(volume) => volume.point(on),
            What::Rows(rows) => rows.point(on),
        }
    }

    /// How long one took to open, for whoever asked to know.
    fn timed(&self, what: &str, begun: Instant) {
        if std::env::args().any(|arg| arg == "--timing") {
            eprintln!("{what}: open in {:.1} ms", begun.elapsed().as_secs_f64() * 1e3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three held, the first and the last from the same app.
    fn held() -> Vec<Note> {
        let note = |id, app: &str| Note { id, app: app.into(), app_name: String::new(), title: String::new(), text: String::new(), when: std::time::SystemTime::UNIX_EPOCH, extra: Arc::default() };
        vec![note(3, "mail"), note(2, "chat"), note(1, "mail")]
    }

    #[test]
    fn the_cross_of_one_puts_that_one_away() {
        assert_eq!(put_away(Spot::Dismiss(3), &held()), [3]);
    }

    #[test]
    fn the_cross_of_an_app_puts_all_of_its_away() {
        assert_eq!(put_away(Spot::Forget(3), &held()), [3, 1]);
    }

    #[test]
    fn an_app_whose_notification_has_gone_takes_none_with_it() {
        assert_eq!(put_away(Spot::Forget(9), &held()), [0u32; 0]);
    }

    #[test]
    fn clearing_puts_them_all_away() {
        assert_eq!(put_away(Spot::Clear, &held()), [3, 2, 1]);
    }
}
