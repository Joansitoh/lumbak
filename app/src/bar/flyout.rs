//! What comes out of Windows 10's bar at its right end, for that look (`docs/WINDOWS10.md`, section 3): the volume,
//! the calendar and the notifications. Square and dark, in the corner on the bar's top edge; one at a time, and each
//! only another layout over what v2 already knows and does: a click answers with the same [`Spot`]s as v2's own panels.
//!
//! Each is a [`Rise`], made when it opens and dropped when it has gone: closed there is no surface and no timer.
use super::start::Light;
use super::*;
use lumbak_compose::Rise;
use lumbak_platform::notes::Note;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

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
        let plate = |tint| Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, tint);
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

fn within(at: Shape, x: f32, y: f32) -> bool {
    x >= at.x && x < at.x + at.w && y >= at.y && y < at.y + at.h
}

/// The battery's sign among the system's.
fn of_power(sign: char) -> bool {
    matches!(sign, '\u{EBA0}'..='\u{EBB5}' | '\u{EC02}')
}

/// The sound's sign among the system's.
fn of_sound(sign: char) -> bool {
    matches!(sign, '\u{E992}'..='\u{E995}' | '\u{E74F}')
}

impl Bar {
    /// Which of these a click there opens, if it does.
    pub fn flyout_of(&self, on: Hit) -> Option<Panel> {
        match on {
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
        self.system.chars().position(|c| !of_sound(c) && !of_power(c)).map(Hit::Sign)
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
        let fly = self.flyout().filter(|fly| within(fly.at, x, y))?;
        let (x, y) = (x - fly.whole.x, y - fly.whole.y);
        let spot = fly.spots().iter().find(|(at, _)| within(*at, x, y)).map(|(_, spot)| *spot);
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
        let on = at.filter(|(x, y)| within(fly.at, *x, *y)).and_then(|(x, y)| fly.spots().iter().copied().find(|(at, _)| within(*at, x - fly.whole.x, y - fly.whole.y)));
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

/// Where what is in the flyout that is open, or in the pill's panel, can be clicked, for [`pretend`].
static SPOTS: std::sync::Mutex<Vec<(Spot, f32, f32)>> = std::sync::Mutex::new(Vec::new());

/// `pretend` asked for them.
pub(super) fn tell(bar: &Bar) {
    let mut all = Vec::new();
    if let Some(fly) = bar.flyout() {
        all.extend(fly.spots().iter().map(|(at, spot)| (*spot, fly.whole.x + at.x + at.w / 2.0, fly.whole.y + at.y + at.h / 2.0)));
    }
    if bar.open == Some(Panel::Home) {
        let on = bar.panel_at(Panel::Home);
        all.extend(bar.spots.iter().map(|(at, spot)| (*spot, on.x + at.x + at.w / 2.0, on.y + at.y + at.h / 2.0)));
    }
    *SPOTS.lock().unwrap() = all;
}

/// What a made-up notification asks for when nobody is to take it.
pub const NOBODY: &str = "nobody";

/// The three of them, opened, used and closed by themselves over made-up things (a sound, outputs, notifications), by
/// messages to the bar's own window. Each step is said on stderr with when it was and how much the one before painted.
/// `ask` has the loop call [`flat::tell`]. `--fake-flyouts volume` (or `calendar`, or `notes`) plays that one alone;
/// with Windows 7's look (`seven`), `network` and `power` as well.
/// Not `flat`, there is only what notifications carry, in the pill's panel, which is open by then.
pub fn pretend(bar: windows::Win32::Foundation::HWND, ask: fn(), flat: bool, seven: bool) {
    use crate::{NOTES, SYSTEM, TUNED, Tuned, WM_NOTES_READ, WM_QUICK_READ, WM_STATUS_READ, post};
    use lumbak_core::charm::One;
    use lumbak_core::quick::{Mode, Tile};
    use lumbak_core::toast::{Button, Extra, Go, Reply};
    use lumbak_platform::brightness;
    use lumbak_platform::outputs::Output;
    use lumbak_platform::radios::{Radios, State};
    use std::time::Duration;
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CHAR, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL};
    let only = std::env::args().skip_while(|arg| arg != "--fake-flyouts").nth(1).filter(|arg| !arg.starts_with("--"));
    // What some of them carry, if they do yet: 33 two buttons; 32 a box and two more; 9 a box that nobody answers.
    let extra = |id: u32| {
        let button = |label: &str| Button { label: label.into(), go: Go::App(format!("{label} {id}")), tone: Default::default() };
        let reply = |to: &str| Some(Reply { input: "box".into(), hint: "Type a made-up reply".into(), go: Go::App(to.into()) });
        match id {
            33 => Extra { launch: Some(Go::App("the body of 33".into())), buttons: vec![Button { label: "Open a link".into(), go: Go::Link("https://example.com".into()), tone: Default::default() }, Button { label: String::new(), go: Go::Dismiss, tone: Default::default() }], ..Extra::default() },
            32 => Extra { buttons: vec![button("Mark as read"), button("Quiet this one for a long while")], reply: reply("the answer to 32"), ..Extra::default() },
            9 => Extra { reply: reply(NOBODY), ..Extra::default() },
            _ => Extra::default(),
        }
    };
    // Windows holds these, all made up.
    let hold = move |ids: &[u32], carry: bool| {
        let long = "Somebody has written something long enough to need more than one line of a card, and then some more of it, so that it is seen how it ends when it takes more than the four lines there are for it: with three dots, and that is all there is to say, though it goes on for a little longer than that";
        let note = |id: &u32| {
            let (app, name) = [(r"C:\Windows\explorer.exe", "Explorer"), (r"C:\Windows\System32\notepad.exe", "Made-up mail"), ("", "Nobody's")][if *id < 20 { *id as usize % 3 } else { 1 }];
            let text = if id % 4 == 1 { long } else { "Nothing of the user's" };
            let when = std::time::SystemTime::now() - Duration::from_secs(if *id < 3 { 200_000 } else { 60 * 31u64.saturating_sub(u64::from(*id)) });
            Note { id: *id, app: app.into(), app_name: name.into(), title: format!("Made-up notification {id}"), text: text.into(), when, extra: Arc::new(if carry { extra(*id) } else { Extra::default() }) }
        };
        *NOTES.lock().unwrap() = Some(ids.iter().map(note).collect());
        post(WM_NOTES_READ);
    };
    let hear = |volume: f32, muted: bool| {
        let sound = status::Sound { volume, muted };
        *SYSTEM.lock().unwrap() = (format!("\u{E701}{}{}", status::sound_glyph(&sound), if seven { "\u{EBA8}" } else { "" }), Some(sound), String::from("Wi-Fi"));
        post(WM_STATUS_READ);
    };
    let outputs = |many: usize| {
        let names = ["Speakers (Made up)", "Headphones (Made up)", "A television with a very long made-up name indeed"];
        let outputs = (0..many).map(|n| Output { id: n.to_string(), name: names[n].into(), is_default: n == 0 }).collect();
        let screens = vec![brightness::Screen { id: "0".into(), name: "Made-up screen".into(), internal: false, percent: Some(70) }];
        let radios = Radios { wifi: Some(State::On), bluetooth: Some(State::Off) };
        *TUNED.lock().unwrap() = Some(Tuned { outputs, screens, radios, quiet: Some(false), dark: Some(true), mode: seven.then_some(Mode::Balanced), read: true, ..Tuned::default() });
        post(WM_QUICK_READ);
    };
    if seven {
        let network = status::Network { kind: status::NetworkKind::Wifi { bars: 3 }, internet: true, name: "A made-up network".into() };
        crate::quick::around(network, Some(status::Battery { percent: 82, charging: false, plugged: false }));
    }
    hear(0.30, false);
    outputs(3);
    // (Six of one app, two of another, the newest with a long text, and an old one of nobody's.)
    let some = [28, 27, 26, 24, 23, 22, 9, 6, 2];
    hold(if flat { &some } else { &[33, 32, 9] }, false);
    UNFOLDED.store(false, Relaxed);
    let bar = bar.0 as isize;
    std::thread::spawn(move || {
        let begun = Instant::now();
        let painted = || lumbak_compose::PAINTS.load(Relaxed);
        let before = std::cell::Cell::new(painted());
        let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
        let step = |what: &str| {
            let now = painted();
            eprintln!("step {:.1} s: {what} (painted {} before it)", begun.elapsed().as_secs_f32(), now - before.replace(now));
        };
        let send = |message, what: usize, (x, y): (f32, f32)| {
            let at = LPARAM((y as i32 as isize) << 16 | (x as i32 as isize & 0xFFFF));
            unsafe { _ = PostMessageW(Some(HWND(bar as _)), message, WPARAM(what), at) };
        };
        let click = |at: (f32, f32)| {
            send(WM_MOUSEMOVE, 0, at);
            wait(150);
            send(WM_LBUTTONDOWN, 1, at);
            wait(60);
            send(WM_LBUTTONUP, 0, at);
        };
        let ask = || {
            ask();
            wait(60);
        };
        let on_bar = |on: Hit| {
            ask();
            flat::PLACES.lock().unwrap().iter().find(|p| p.0 == on).map_or((-1.0, -1.0), |p| (p.1, p.2))
        };
        let spot = |of: Spot| {
            ask();
            SPOTS.lock().unwrap().iter().find(|s| s.0 == of).map_or((-1.0, -1.0), |s| (s.1, s.2))
        };
        let wheel = |(x, y): (f32, f32), notches: i32| send(WM_MOUSEWHEEL, ((notches * 120) << 16) as u32 as usize, (x, y));
        let write = |text: &str| text.encode_utf16().for_each(|unit| {
            send(WM_CHAR, unit.into(), (0.0, 0.0));
            wait(40)
        });
        let key = |key: usize| send(WM_KEYDOWN, key, (0.0, 0.0));
        let plays = |what: &str| flat && only.as_deref().is_none_or(|only| only == what);
        wait(2000);
        let sound = Hit::Sign(1);
        if plays("volume") {
            step("the volume opens");
            click(on_bar(sound));
            wait(1500);
            step("its slider, held");
            // (Windows 8.1's goes up, as Windows 7's, and has no list of outputs.)
            let ((x, y), tall) = (spot(Spot::Volume), spot(Spot::Outputs).0 < 0.0);
            let along = |far: f32| if tall || seven { (x, y - far) } else { (x + far, y) };
            send(WM_LBUTTONDOWN, 1, along(-60.0));
            wait(400);
            (0..40).for_each(|i| {
                send(WM_MOUSEMOVE, 1, along(-60.0 + 4.0 * i as f32));
                wait(16)
            });
            send(WM_LBUTTONUP, 0, along(96.0));
            wait(700);
            step("mute, and not");
            click(spot(Spot::Mute));
            wait(900);
            click(spot(Spot::Mute));
            wait(700);
            if tall || seven {
                step("the pointer on its link");
                send(WM_MOUSEMOVE, 0, spot(Spot::Go(if seven { volume7::MIXER } else { volume81::MIXER })));
                wait(900);
            }
            if !tall {
                step("the outputs unfold");
                click(spot(Spot::Outputs));
                wait(1000);
                send(WM_MOUSEMOVE, 0, spot(Spot::Output(1)));
                wait(600);
                step("another one is chosen");
                click(spot(Spot::Output(2)));
                wait(1200);
            }
            step("the volume closes");
            click(on_bar(sound));
            wait(900);
        }
        if seven && plays("network") {
            step("the network opens");
            click(on_bar(Hit::Sign(0)));
            wait(1500);
            step("Bluetooth is switched on, and off");
            click(spot(Spot::Tile(Tile::Bluetooth)));
            wait(900);
            click(spot(Spot::Tile(Tile::Bluetooth)));
            wait(900);
            step("the pointer on its link");
            send(WM_MOUSEMOVE, 0, spot(Spot::Go(rows7::SHARING)));
            wait(900);
            step("the network closes");
            click(on_bar(Hit::Sign(0)));
            wait(900);
        }
        if seven && plays("power") {
            step("the battery opens");
            click(on_bar(Hit::Sign(2)));
            wait(1500);
            step("another way of working, and the one it had");
            click(spot(Spot::Mode(Mode::Performance)));
            wait(900);
            click(spot(Spot::Mode(Mode::Balanced)));
            wait(900);
            step("the pointer on its link");
            send(WM_MOUSEMOVE, 0, spot(Spot::Go(rows7::PLANS)));
            wait(900);
            step("the battery closes");
            click(on_bar(Hit::Sign(2)));
            wait(900);
        }
        if plays("calendar") {
            step("the calendar opens");
            click(on_bar(Hit::Clock));
            wait(2500);
            step("a month later, and another");
            click(spot(Spot::Later));
            wait(900);
            click(spot(Spot::Later));
            wait(900);
            step("three earlier, quickly");
            (0..3).for_each(|_| {
                click(spot(Spot::Earlier));
            });
            wait(900);
            step("today");
            click(spot(Spot::Today));
            wait(900);
            step("nothing but the seconds");
            wait(6000);
            step("from the calendar to the volume");
            click(on_bar(sound));
            wait(900);
            step("and back");
            click(on_bar(Hit::Clock));
            wait(900);
            step("the calendar closes");
            click(on_bar(Hit::Clock));
            wait(900);
        }
        if plays("notes") {
            step("the notifications open: three apps', one with six");
            click(on_bar(Hit::Notes));
            wait(1300);
            step("the pointer on one, and on its cross");
            send(WM_MOUSEMOVE, 0, spot(Spot::Note(28)));
            wait(600);
            send(WM_MOUSEMOVE, 0, spot(Spot::Dismiss(28)));
            wait(500);
            step("that one is put away");
            click(spot(Spot::Dismiss(28)));
            wait(900);
            step("another comes");
            hold(&[&[30], &some[1..]].concat(), false);
            wait(900);
            step("all of the app with six, rolled, and only three again");
            click(spot(Spot::Group(30)));
            wait(900);
            let over = spot(Spot::Note(30));
            (0..3).for_each(|_| {
                wheel(over, -1);
                wait(150)
            });
            wait(500);
            wheel(over, 9);
            wait(600);
            click(spot(Spot::Group(30)));
            wait(800);
            step("all of that app's are put away");
            send(WM_MOUSEMOVE, 0, spot(Spot::Group(30)));
            wait(400);
            click(spot(Spot::Forget(30)));
            wait(1000);
            step("two more come");
            hold(&[33, 32, 9, 6, 2], false);
            wait(600);
        }
        if plays("notes") || !flat {
            step("three have buttons now, or a box to answer in");
            hold(&[33, 32, 9, 6, 2], true);
            wait(1500);
            step("the pointer on a button, and it is pressed");
            send(WM_MOUSEMOVE, 0, spot(Spot::Act(32, 0)));
            wait(500);
            send(WM_MOUSEMOVE, 0, spot(Spot::Act(33, 0)));
            wait(500);
            click(spot(Spot::Act(33, 0)));
            wait(1200);
            step("a box is opened, and typed in");
            click(spot(Spot::Answer(32)));
            wait(900);
            write("Made up as well");
            wait(700);
            step("something is pasted in it, longer than it is");
            write("\u{16}");
            wait(900);
            step("Esc leaves it, and a click goes back to it");
            key(0x1B);
            wait(900);
            click(spot(Spot::Answer(32)));
            wait(900);
            step("Enter sends it");
            key(0x0D);
            wait(1800);
            step("the answer to another is taken by nobody");
            click(spot(Spot::Answer(9)));
            wait(600);
            write("Is there anybody");
            click(spot(Spot::Send(9)));
            wait(1800);
            step("more is typed, and Esc");
            write("?");
            wait(900);
            key(0x1B);
            wait(900);
        }
        // (Windows 8.1's pane has six tiles instead, and boxes over three of them.)
        let pane = plays("notes") && spot(Spot::Over(One::Power)).0 >= 0.0;
        if pane {
            for (one, line, says) in [(One::Volume, Spot::Volume, "the volume"), (One::Bright, Spot::Bright(0), "the brightness")] {
                step(&format!("{says} over its tile, held, and away"));
                click(spot(Spot::Over(one)));
                wait(900);
                let (x, y) = spot(line);
                send(WM_LBUTTONDOWN, 1, (x, y + 40.0));
                wait(300);
                (0..24).for_each(|i| {
                    send(WM_MOUSEMOVE, 1, (x, y + 40.0 - 4.0 * i as f32));
                    wait(16)
                });
                send(WM_LBUTTONUP, 0, (x, y - 52.0));
                wait(600);
                click(spot(Spot::Over(one)));
                wait(600);
            }
            step("do not disturb, on and off");
            click(spot(Spot::Tile(Tile::Quiet)));
            wait(800);
            click(spot(Spot::Tile(Tile::Quiet)));
            wait(700);
            step("the power's choices, the pointer on each, and away");
            click(spot(Spot::Over(One::Power)));
            wait(700);
            for way in [Spot::Leave(1), Spot::Leave(2), Spot::Leave(0), Spot::Lock] {
                send(WM_MOUSEMOVE, 0, spot(way));
                wait(300);
            }
            click(spot(Spot::Over(One::Power)));
            wait(600);
            step("all away");
            click(spot(Spot::Clear));
            wait(1400);
            step("the flag closes it, and the network's sign opens it and closes it");
            click(on_bar(Hit::Notes));
            wait(900);
            click(on_bar(Hit::Sign(0)));
            wait(1200);
            click(on_bar(Hit::Sign(0)));
            wait(900);
        } else if seven && plays("notes") {
            step("the pointer on its two links");
            send(WM_MOUSEMOVE, 0, spot(Spot::Go("ms-settings:notifications")));
            wait(700);
            send(WM_MOUSEMOVE, 0, spot(Spot::Clear));
            wait(700);
            step("all away");
            click(spot(Spot::Clear));
            wait(1400);
            step("the flag closes it");
            click(on_bar(Hit::Notes));
            wait(900);
        } else if plays("notes") {
            step("the quick actions unfold, and fold");
            click(spot(Spot::Fold));
            wait(1000);
            click(spot(Spot::Fold));
            wait(800);
            step("one is switched on, and off");
            click(spot(Spot::Tile(Tile::Quiet)));
            wait(800);
            click(spot(Spot::Tile(Tile::Quiet)));
            wait(700);
            step("the brightness, held");
            let (x, y) = spot(Spot::Bright(0));
            send(WM_LBUTTONDOWN, 1, (x + 40.0, y));
            wait(300);
            (0..30).for_each(|i| {
                send(WM_MOUSEMOVE, 1, (x + 40.0 - 4.0 * i as f32, y));
                wait(16)
            });
            send(WM_LBUTTONUP, 0, (x - 76.0, y));
            wait(500);
            step("all away");
            click(spot(Spot::Clear));
            wait(1400);
            step("the notifications close");
            click(on_bar(Hit::Notes));
            wait(900);
        }
        // (Only when asked for: what they leave behind.)
        if only.as_deref() == Some("again") {
            hold(&[14, 13, 12, 11, 10, 9, 8, 7, 5, 4, 3, 2, 1], false);
            (1..=12).for_each(|time| {
                step(&format!("all three, time {time}"));
                [sound, Hit::Clock, Hit::Notes, Hit::Notes].into_iter().for_each(|on| {
                    click(on_bar(on));
                    wait(400);
                });
            });
        }
        step("the end");
    });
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
