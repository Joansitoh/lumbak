//! The trial of what comes out of Windows' bar: opened, used and closed by itself (`--fake-flyouts`).
use super::*;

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
        crate::acts::quick::around(network, Some(status::Battery { percent: 82, charging: false, plugged: false }));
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
