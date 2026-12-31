//! The trial of what comes out of Windows' bar: opened, used and closed by itself (`--fake-flyouts`).
use super::*;
use crate::{NOTES, SYSTEM, TUNED, Tuned, WM_NOTES_READ, WM_QUICK_READ, WM_STATUS_READ, post};
use lumbak_core::charm::One;
use lumbak_core::quick::{Mode, Tile};
use lumbak_core::toast::{Button, Extra, Go, Reply};
use lumbak_platform::brightness;
use lumbak_platform::outputs::Output;
use lumbak_platform::radios::{Radios, State};
use std::cell::Cell;
use std::time::Duration;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CHAR, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL};

/// Where what is in the flyout that is open, or in the pill's panel, can be clicked, for [`pretend`].
static SPOTS: std::sync::Mutex<Vec<(Spot, f32, f32)>> = std::sync::Mutex::new(Vec::new());

/// `pretend` asked for them.
pub(in crate::bar) fn tell(bar: &Bar) {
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

/// The sound's sign on the bar.
const SOUND: Hit = Hit::Sign(1);
/// Six of one app, two of another, the newest with a long text, and an old one of nobody's.
const SOME: [u32; 9] = [28, 27, 26, 24, 23, 22, 9, 6, 2];

/// What some of them carry, if they do yet: 33 two buttons; 32 a box and two more; 9 a box that nobody answers.
fn extra(id: u32) -> Extra {
    let button = |label: &str| Button { label: label.into(), go: Go::App(format!("{label} {id}")), tone: Default::default() };
    let reply = |to: &str| Some(Reply { input: "box".into(), hint: "Type a made-up reply".into(), go: Go::App(to.into()) });
    match id {
        33 => Extra { launch: Some(Go::App("the body of 33".into())), buttons: vec![Button { label: "Open a link".into(), go: Go::Link("https://example.com".into()), tone: Default::default() }, Button { label: String::new(), go: Go::Dismiss, tone: Default::default() }], ..Extra::default() },
        32 => Extra { buttons: vec![button("Mark as read"), button("Quiet this one for a long while")], reply: reply("the answer to 32"), ..Extra::default() },
        9 => Extra { reply: reply(NOBODY), ..Extra::default() },
        _ => Extra::default(),
    }
}

/// Windows holds these, all made up.
fn hold(ids: &[u32], carry: bool) {
    let long = "Somebody has written something long enough to need more than one line of a card, and then some more of it, so that it is seen how it ends when it takes more than the four lines there are for it: with three dots, and that is all there is to say, though it goes on for a little longer than that";
    let note = |id: &u32| {
        let (app, name) = [(r"C:\Windows\explorer.exe", "Explorer"), (r"C:\Windows\System32\notepad.exe", "Made-up mail"), ("", "Nobody's")][if *id < 20 { *id as usize % 3 } else { 1 }];
        let text = if id % 4 == 1 { long } else { "Nothing of the user's" };
        let when = std::time::SystemTime::now() - Duration::from_secs(if *id < 3 { 200_000 } else { 60 * 31u64.saturating_sub(u64::from(*id)) });
        Note { id: *id, app: app.into(), app_name: name.into(), title: format!("Made-up notification {id}"), text: text.into(), when, extra: Arc::new(if carry { extra(*id) } else { Extra::default() }) }
    };
    *NOTES.lock().unwrap() = Some(ids.iter().map(note).collect());
    post(WM_NOTES_READ);
}

fn hear(seven: bool) {
    let sound = status::Sound { volume: 0.30, muted: false };
    *SYSTEM.lock().unwrap() = (format!("\u{E701}{}{}", status::sound_glyph(&sound), if seven { "\u{EBA8}" } else { "" }), Some(sound), String::from("Wi-Fi"));
    post(WM_STATUS_READ);
}

fn outputs(seven: bool) {
    let names = ["Speakers (Made up)", "Headphones (Made up)", "A television with a very long made-up name indeed"];
    let outputs = (0..3).map(|n| Output { id: n.to_string(), name: names[n].into(), is_default: n == 0 }).collect();
    let screens = vec![brightness::Screen { id: "0".into(), name: "Made-up screen".into(), internal: false, percent: Some(70) }];
    let radios = Radios { wifi: Some(State::On), bluetooth: Some(State::Off) };
    *TUNED.lock().unwrap() = Some(Tuned { outputs, screens, radios, quiet: Some(false), dark: Some(true), mode: seven.then_some(Mode::Balanced), read: true, ..Tuned::default() });
    post(WM_QUICK_READ);
}

fn wait(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// The three of them, opened, used and closed by themselves over made-up things (a sound, outputs, notifications), by
/// messages to the bar's own window. Each step is said on stderr with when it was and how much the one before painted.
/// `ask` has the loop call [`flat::tell`]. `--fake-flyouts volume` (or `calendar`, or `notes`) plays that one alone;
/// with Windows 7's look (`seven`), `network` and `power` as well.
/// Not `flat`, there is only what notifications carry, in the pill's panel, which is open by then.
pub fn pretend(bar: HWND, ask: fn(), flat: bool, seven: bool) {
    let only = std::env::args().skip_while(|arg| arg != "--fake-flyouts").nth(1).filter(|arg| !arg.starts_with("--"));
    if seven {
        let network = status::Network { kind: status::NetworkKind::Wifi { bars: 3 }, internet: true, name: "A made-up network".into() };
        crate::acts::quick::around(network, Some(status::Battery { percent: 82, charging: false, plugged: false }));
    }
    hear(seven);
    outputs(seven);
    hold(if flat { &SOME } else { &[33, 32, 9] }, false);
    UNFOLDED.store(false, Relaxed);
    let bar = bar.0 as isize;
    lumbak_core::aside::spawn(move || {
        let hand = Hand { bar, ask, seven, begun: Instant::now(), before: Cell::new(lumbak_compose::PAINTS.load(Relaxed)) };
        let plays = |what: &str| flat && only.as_deref().is_none_or(|only| only == what);
        wait(2000);
        if plays("volume") {
            hand.volume();
        }
        if seven && plays("network") {
            hand.network();
        }
        if seven && plays("power") {
            hand.power();
        }
        if plays("calendar") {
            hand.calendar();
        }
        if plays("notes") {
            hand.notes();
        }
        if plays("notes") || !flat {
            hand.answers();
        }
        if plays("notes") {
            if hand.spot(Spot::Over(One::Power)).0 >= 0.0 {
                hand.pane();
            } else if seven {
                hand.links();
            } else {
                hand.actions();
            }
        }
        // (Only when asked for.)
        if only.as_deref() == Some("again") {
            hand.again();
        }
        hand.step("the end");
    });
}

/// What plays them, by messages to the window of that bar.
struct Hand {
    bar: isize,
    ask: fn(),
    seven: bool,
    begun: Instant,
    /// How much had been painted at the last step.
    before: Cell<u32>,
}

impl Hand {
    fn step(&self, what: &str) {
        let now = lumbak_compose::PAINTS.load(Relaxed);
        eprintln!("step {:.1} s: {what} (painted {} before it)", self.begun.elapsed().as_secs_f32(), now - self.before.replace(now));
    }

    fn send(&self, message: u32, what: usize, (x, y): (f32, f32)) {
        let at = LPARAM((y as i32 as isize) << 16 | (x as i32 as isize & 0xFFFF));
        unsafe { _ = PostMessageW(Some(HWND(self.bar as _)), message, WPARAM(what), at) };
    }

    fn click(&self, at: (f32, f32)) {
        self.send(WM_MOUSEMOVE, 0, at);
        wait(150);
        self.send(WM_LBUTTONDOWN, 1, at);
        wait(60);
        self.send(WM_LBUTTONUP, 0, at);
    }

    /// The loop tells where things are.
    fn asks(&self) {
        (self.ask)();
        wait(60);
    }

    fn on_bar(&self, on: Hit) -> (f32, f32) {
        self.asks();
        flat::PLACES.lock().unwrap().iter().find(|p| p.0 == on).map_or((-1.0, -1.0), |p| (p.1, p.2))
    }

    fn spot(&self, of: Spot) -> (f32, f32) {
        self.asks();
        SPOTS.lock().unwrap().iter().find(|s| s.0 == of).map_or((-1.0, -1.0), |s| (s.1, s.2))
    }

    fn wheel(&self, at: (f32, f32), notches: i32) {
        self.send(WM_MOUSEWHEEL, ((notches * 120) << 16) as u32 as usize, at);
    }

    fn write(&self, text: &str) {
        text.encode_utf16().for_each(|unit| {
            self.send(WM_CHAR, unit.into(), (0.0, 0.0));
            wait(40)
        });
    }

    fn key(&self, key: usize) {
        self.send(WM_KEYDOWN, key, (0.0, 0.0));
    }

    fn volume(&self) {
        self.step("the volume opens");
        self.click(self.on_bar(SOUND));
        wait(1500);
        self.step("its slider, held");
        // (Windows 8.1's goes up, as Windows 7's, and has no list of outputs.)
        let ((x, y), tall) = (self.spot(Spot::Volume), self.spot(Spot::Outputs).0 < 0.0);
        let along = |far: f32| if tall || self.seven { (x, y - far) } else { (x + far, y) };
        self.send(WM_LBUTTONDOWN, 1, along(-60.0));
        wait(400);
        (0..40).for_each(|i| {
            self.send(WM_MOUSEMOVE, 1, along(-60.0 + 4.0 * i as f32));
            wait(16)
        });
        self.send(WM_LBUTTONUP, 0, along(96.0));
        wait(700);
        self.step("mute, and not");
        self.click(self.spot(Spot::Mute));
        wait(900);
        self.click(self.spot(Spot::Mute));
        wait(700);
        if tall || self.seven {
            self.step("the pointer on its link");
            self.send(WM_MOUSEMOVE, 0, self.spot(Spot::Go(if self.seven { volume7::MIXER } else { volume81::MIXER })));
            wait(900);
        }
        if !tall {
            self.step("the outputs unfold");
            self.click(self.spot(Spot::Outputs));
            wait(1000);
            self.send(WM_MOUSEMOVE, 0, self.spot(Spot::Output(1)));
            wait(600);
            self.step("another one is chosen");
            self.click(self.spot(Spot::Output(2)));
            wait(1200);
        }
        self.step("the volume closes");
        self.click(self.on_bar(SOUND));
        wait(900);
    }

    fn network(&self) {
        self.step("the network opens");
        self.click(self.on_bar(Hit::Sign(0)));
        wait(1500);
        self.step("Bluetooth is switched on, and off");
        self.click(self.spot(Spot::Tile(Tile::Bluetooth)));
        wait(900);
        self.click(self.spot(Spot::Tile(Tile::Bluetooth)));
        wait(900);
        self.step("the pointer on its link");
        self.send(WM_MOUSEMOVE, 0, self.spot(Spot::Go(rows7::SHARING)));
        wait(900);
        self.step("the network closes");
        self.click(self.on_bar(Hit::Sign(0)));
        wait(900);
    }

    fn power(&self) {
        self.step("the battery opens");
        self.click(self.on_bar(Hit::Sign(2)));
        wait(1500);
        self.step("another way of working, and the one it had");
        self.click(self.spot(Spot::Mode(Mode::Performance)));
        wait(900);
        self.click(self.spot(Spot::Mode(Mode::Balanced)));
        wait(900);
        self.step("the pointer on its link");
        self.send(WM_MOUSEMOVE, 0, self.spot(Spot::Go(rows7::PLANS)));
        wait(900);
        self.step("the battery closes");
        self.click(self.on_bar(Hit::Sign(2)));
        wait(900);
    }

    fn calendar(&self) {
        self.step("the calendar opens");
        self.click(self.on_bar(Hit::Clock));
        wait(2500);
        self.step("a month later, and another");
        self.click(self.spot(Spot::Later));
        wait(900);
        self.click(self.spot(Spot::Later));
        wait(900);
        self.step("three earlier, quickly");
        (0..3).for_each(|_| {
            self.click(self.spot(Spot::Earlier));
        });
        wait(900);
        self.step("today");
        self.click(self.spot(Spot::Today));
        wait(900);
        self.step("nothing but the seconds");
        wait(6000);
        self.step("from the calendar to the volume");
        self.click(self.on_bar(SOUND));
        wait(900);
        self.step("and back");
        self.click(self.on_bar(Hit::Clock));
        wait(900);
        self.step("the calendar closes");
        self.click(self.on_bar(Hit::Clock));
        wait(900);
    }

    fn notes(&self) {
        self.step("the notifications open: three apps', one with six");
        self.click(self.on_bar(Hit::Notes));
        wait(1300);
        self.step("the pointer on one, and on its cross");
        self.send(WM_MOUSEMOVE, 0, self.spot(Spot::Note(28)));
        wait(600);
        self.send(WM_MOUSEMOVE, 0, self.spot(Spot::Dismiss(28)));
        wait(500);
        self.step("that one is put away");
        self.click(self.spot(Spot::Dismiss(28)));
        wait(900);
        self.step("another comes");
        hold(&[&[30], &SOME[1..]].concat(), false);
        wait(900);
        self.step("all of the app with six, rolled, and only three again");
        self.click(self.spot(Spot::Group(30)));
        wait(900);
        let over = self.spot(Spot::Note(30));
        (0..3).for_each(|_| {
            self.wheel(over, -1);
            wait(150)
        });
        wait(500);
        self.wheel(over, 9);
        wait(600);
        self.click(self.spot(Spot::Group(30)));
        wait(800);
        self.step("all of that app's are put away");
        self.send(WM_MOUSEMOVE, 0, self.spot(Spot::Group(30)));
        wait(400);
        self.click(self.spot(Spot::Forget(30)));
        wait(1000);
        self.step("two more come");
        hold(&[33, 32, 9, 6, 2], false);
        wait(600);
    }

    /// A notification's buttons, and the box to answer in.
    fn answers(&self) {
        self.step("three have buttons now, or a box to answer in");
        hold(&[33, 32, 9, 6, 2], true);
        wait(1500);
        self.step("the pointer on a button, and it is pressed");
        self.send(WM_MOUSEMOVE, 0, self.spot(Spot::Act(32, 0)));
        wait(500);
        self.send(WM_MOUSEMOVE, 0, self.spot(Spot::Act(33, 0)));
        wait(500);
        self.click(self.spot(Spot::Act(33, 0)));
        wait(1200);
        self.step("a box is opened, and typed in");
        self.click(self.spot(Spot::Answer(32)));
        wait(900);
        self.write("Made up as well");
        wait(700);
        self.step("something is pasted in it, longer than it is");
        self.write("\u{16}");
        wait(900);
        self.step("Esc leaves it, and a click goes back to it");
        self.key(0x1B);
        wait(900);
        self.click(self.spot(Spot::Answer(32)));
        wait(900);
        self.step("Enter sends it");
        self.key(0x0D);
        wait(1800);
        self.step("the answer to another is taken by nobody");
        self.click(self.spot(Spot::Answer(9)));
        wait(600);
        self.write("Is there anybody");
        self.click(self.spot(Spot::Send(9)));
        wait(1800);
        self.step("more is typed, and Esc");
        self.write("?");
        wait(900);
        self.key(0x1B);
        wait(900);
    }

    /// Windows 8.1's six tiles, with boxes over three of them.
    fn pane(&self) {
        for (one, line, says) in [(One::Volume, Spot::Volume, "the volume"), (One::Bright, Spot::Bright(0), "the brightness")] {
            self.step(&format!("{says} over its tile, held, and away"));
            self.click(self.spot(Spot::Over(one)));
            wait(900);
            let (x, y) = self.spot(line);
            self.send(WM_LBUTTONDOWN, 1, (x, y + 40.0));
            wait(300);
            (0..24).for_each(|i| {
                self.send(WM_MOUSEMOVE, 1, (x, y + 40.0 - 4.0 * i as f32));
                wait(16)
            });
            self.send(WM_LBUTTONUP, 0, (x, y - 52.0));
            wait(600);
            self.click(self.spot(Spot::Over(one)));
            wait(600);
        }
        self.step("do not disturb, on and off");
        self.click(self.spot(Spot::Tile(Tile::Quiet)));
        wait(800);
        self.click(self.spot(Spot::Tile(Tile::Quiet)));
        wait(700);
        self.step("the power's choices, the pointer on each, and away");
        self.click(self.spot(Spot::Over(One::Power)));
        wait(700);
        for way in [Spot::Leave(1), Spot::Leave(2), Spot::Leave(0), Spot::Lock] {
            self.send(WM_MOUSEMOVE, 0, self.spot(way));
            wait(300);
        }
        self.click(self.spot(Spot::Over(One::Power)));
        wait(600);
        self.step("all away");
        self.click(self.spot(Spot::Clear));
        wait(1400);
        self.step("the flag closes it, and the network's sign opens it and closes it");
        self.click(self.on_bar(Hit::Notes));
        wait(900);
        self.click(self.on_bar(Hit::Sign(0)));
        wait(1200);
        self.click(self.on_bar(Hit::Sign(0)));
        wait(900);
    }

    /// Windows 7's.
    fn links(&self) {
        self.step("the pointer on its two links");
        self.send(WM_MOUSEMOVE, 0, self.spot(Spot::Go("ms-settings:notifications")));
        wait(700);
        self.send(WM_MOUSEMOVE, 0, self.spot(Spot::Clear));
        wait(700);
        self.step("all away");
        self.click(self.spot(Spot::Clear));
        wait(1400);
        self.step("the flag closes it");
        self.click(self.on_bar(Hit::Notes));
        wait(900);
    }

    /// Windows 10's quick actions.
    fn actions(&self) {
        self.step("the quick actions unfold, and fold");
        self.click(self.spot(Spot::Fold));
        wait(1000);
        self.click(self.spot(Spot::Fold));
        wait(800);
        self.step("one is switched on, and off");
        self.click(self.spot(Spot::Tile(Tile::Quiet)));
        wait(800);
        self.click(self.spot(Spot::Tile(Tile::Quiet)));
        wait(700);
        self.step("the brightness, held");
        let (x, y) = self.spot(Spot::Bright(0));
        self.send(WM_LBUTTONDOWN, 1, (x + 40.0, y));
        wait(300);
        (0..30).for_each(|i| {
            self.send(WM_MOUSEMOVE, 1, (x + 40.0 - 4.0 * i as f32, y));
            wait(16)
        });
        self.send(WM_LBUTTONUP, 0, (x - 76.0, y));
        wait(500);
        self.step("all away");
        self.click(self.spot(Spot::Clear));
        wait(1400);
        self.step("the notifications close");
        self.click(self.on_bar(Hit::Notes));
        wait(900);
    }

    /// What they leave behind.
    fn again(&self) {
        hold(&[14, 13, 12, 11, 10, 9, 8, 7, 5, 4, 3, 2, 1], false);
        (1..=12).for_each(|time| {
            self.step(&format!("all three, time {time}"));
            [SOUND, Hit::Clock, Hit::Notes, Hit::Notes].into_iter().for_each(|on| {
                self.click(self.on_bar(on));
                wait(400);
            });
        });
    }
}
