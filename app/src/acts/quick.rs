//! The quick settings' tiles, done: what a press on one does to the PC, for the status pill's panel and for Windows 10's
//! alike, and what is made up of all of it for a trial.
use crate::bar::{Bar, Panel, Sheet, Spot, themes};
use crate::{Tuned, WM_PICKED, WM_QUICK, WM_NOTES, WM_QUICK_READ, WM_STATUS_READ, MAIN, SYSTEM, post, really, say};
use lumbak_compose::Painter;
use lumbak_core::pill::Notification;
use lumbak_core::quick::{Change, Does, Mode, Section, State, Tile};
use lumbak_core::settings::Settings;
use lumbak_core::shortcut::{self, Shortcut};
use lumbak_platform::status::{self, Battery, Network, NetworkKind};
use lumbak_platform::{brightness, clipboard, eyedrop, notes, outputs, quick, radios, wins};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostThreadMessageW;
use windows::core::Result;

/// The network and the battery, as last read for the signs of the bar.
pub static AROUND: Mutex<(Network, Option<Battery>)> = Mutex::new((Network { kind: NetworkKind::None, internet: false, name: String::new() }, None));
/// What the colour picker has to say on the pill.
static SAYS: Mutex<Option<Notification>> = Mutex::new(None);

/// What the PC has of what the tiles are about.
pub fn state(tuned: &Tuned, sound: bool) -> State {
    let on = |radio: Option<radios::State>| radio.map(|state| state == radios::State::On);
    let battery = AROUND.lock().unwrap_or_else(|e| e.into_inner()).1.is_some();
    State { wifi: on(tuned.radios.wifi), bluetooth: on(tuned.radios.bluetooth), quiet: tuned.quiet, dark: tuned.dark, awake: tuned.awake, mode: tuned.mode, sound, battery }
}

/// A press on that tile of `bar`'s. What switches does at once, in what shows too, and Windows is asked again once it has
/// done it: it may not have obeyed. What is left is for when the panel is away: it opens something ([`open`]).
pub fn press(tile: Tile, bar: &mut Bar, tuned: &mut Tuned, sound: bool) -> Option<Does> {
    match state(tuned, sound).does(tile) {
        Does::Switch(on) => turn(tile, on, tuned),
        // (The tiles under Windows 10's notifications have no subview: they open Windows' own.)
        Does::View if bar.opened() == Some(Panel::Notes) => return tile.page().map(Does::Open),
        Does::View => bar.quick_view(tile),
        does => return Some(does),
    }
    None
}

/// What such a tile is about goes on or off.
pub fn turn(tile: Tile, on: bool, tuned: &mut Tuned) {
    let radio = Some(if on { radios::State::On } else { radios::State::Off });
    let (what, job): (_, fn(bool)) = match tile {
        Tile::Network => (&mut tuned.radios.wifi, |on| _ = radios::set(radios::Kind::Wifi, on)),
        Tile::Bluetooth => (&mut tuned.radios.bluetooth, |on| _ = radios::set(radios::Kind::Bluetooth, on)),
        Tile::Quiet => {
            tuned.quiet = Some(on);
            return really((tile, on), move || {
                notes::set_quiet(on);
                post(WM_NOTES);
            });
        }
        Tile::Dark => {
            tuned.dark = Some(on);
            return really((tile, on), move || {
                quick::set_dark(on);
                post(WM_QUICK);
            });
        }
        Tile::Awake => {
            // (Not by `really`: it is of the thread that asks, and only the loop's stays.)
            if crate::only_said() {
                eprintln!("would do: {:?}", (tile, on));
                tuned.awake = on;
            } else {
                quick::keep_awake(on);
                tuned.awake = quick::awake();
            }
            return;
        }
        _ => return,
    };
    *what = radio;
    really((tile, on), move || {
        job(on);
        post(WM_QUICK);
    });
}

/// The PC is to work as hard as that.
pub fn work(mode: Mode, tuned: &mut Tuned) {
    tuned.mode = Some(mode);
    really(mode, move || {
        quick::set_mode(mode);
        post(WM_QUICK);
    });
}

/// What a tile leaves for when its panel is going away.
pub fn open(tile: Tile, does: Does) {
    match does {
        Does::Open(page) => really((tile, page), move || {
            if tile == Tile::Snip {
                // (Not with the panel, which is still going, in the picture.)
                std::thread::sleep(Duration::from_millis(250));
            }
            wins::launch(page);
        }),
        Does::Pick => really(tile, pick),
        Does::Switch(_) | Does::View => {}
    }
}

/// The user takes a colour of the screen, and its code is in the clipboard.
fn pick() {
    let took = eyedrop::pick(|colour| {
        let Some(code) = colour.map(eyedrop::code) else { return };
        match clipboard::copy(&code) {
            Ok(()) => tell(code, say("Copied: paste it anywhere.", "Copiado: pégalo donde quieras.")),
            Err(_) => tell(code, say("Windows didn't let it be copied.", "Windows no ha dejado copiarlo.")),
        }
    });
    if took {
        tell(say("Click on a colour", "Haz clic en un color").into(), say("Esc or the right button leaves it.", "Esc o el botón derecho lo dejan."));
    }
}

/// Said in passing, on the pill.
pub fn tell(title: String, text: &str) {
    if let Ok(mut says) = SAYS.lock() {
        *says = Some(crate::ours(title, text.into()));
    }
    post(WM_PICKED);
}

/// What there is to say on the pill since the last time.
pub fn picked() -> Option<Notification> {
    SAYS.lock().ok()?.take()
}

/// The edit mode did that to the user's tiles: they are so on every bar, in the settings window if it is open, and written
/// down (`keep`: where, if anywhere). The same settings as that window's card.
pub fn edit(change: &Change, chosen: &mut Settings, bars: &mut [Bar], sheet: Option<&mut Sheet>, painter: &Painter, keep: Option<&Path>) -> Result<()> {
    let was = (chosen.quick_wide.clone(), chosen.quick_small.clone());
    change.done(&mut chosen.quick_wide, &mut chosen.quick_small);
    chosen.keys_follow();
    if was == (chosen.quick_wide.clone(), chosen.quick_small.clone()) {
        return Ok(());
    }
    kept(chosen, bars, sheet, painter, keep)
}

/// The tile whose keys are being chosen on that bar has these from now on, or none, and that bar says whose they were.
pub fn give(i: usize, keys: Option<Shortcut>, chosen: &mut Settings, bars: &mut [Bar], sheet: Option<&mut Sheet>, painter: &Painter, keep: Option<&Path>) -> Result<()> {
    let Some(tile) = bars[i].keys_of() else { return Ok(()) };
    let was = shortcut::give(&mut chosen.quick_keys, tile, keys);
    bars[i].keys_were(was);
    kept(chosen, bars, sheet, painter, keep)
}

/// Something was chosen among the themes, in the panel. (The slider is written down when it is let go.)
pub fn dress(spot: Spot, part: f32, chosen: &mut Settings, bars: &mut [Bar], sheet: Option<&mut Sheet>, painter: &Painter, keep: Option<&Path>) -> Result<()> {
    let of = |n: usize| lumbak_core::theme::all().get(n).map_or(chosen.quick_theme, |theme| theme.id);
    match spot {
        Spot::Theme(n) => chosen.quick_theme = of(n),
        Spot::Hue(hue) => chosen.quick_accent = hue,
        Spot::Black => {
            let to = (part * 100.0 / f32::from(themes::NOTCH)).round() as u8 * themes::NOTCH;
            if to == chosen.quick_black && keep.is_none() {
                return Ok(());
            }
            chosen.quick_black = to;
        }
        _ => return Ok(()),
    }
    kept(chosen, bars, sheet, painter, keep)
}

/// That card of the notification center comes, or goes.
pub fn card(card: lumbak_core::mac::Card, chosen: &mut Settings, bars: &mut [Bar], sheet: Option<&mut Sheet>, painter: &Painter, keep: Option<&Path>) -> Result<()> {
    match chosen.center_cards.iter().position(|one| *one == card) {
        Some(n) => _ = chosen.center_cards.remove(n),
        None => chosen.center_cards.push(card),
    }
    kept(chosen, bars, sheet, painter, keep)
}

fn kept(chosen: &Settings, bars: &mut [Bar], sheet: Option<&mut Sheet>, painter: &Painter, keep: Option<&Path>) -> Result<()> {
    if let Some(Err(e)) = keep.map(|dir| std::fs::create_dir_all(dir).and_then(|_| chosen.save(dir))) {
        eprintln!("lumbak: the settings weren't saved: {e}");
    }
    bars.iter_mut().try_for_each(|bar| bar.set(chosen))?;
    sheet.map_or(Ok(()), |open| open.tell(painter, chosen))
}

// ---- Made up

/// What a step of the made-up run has at hand.
pub struct Stage<'a> {
    pub bar: &'a mut Bar,
    pub tuned: &'a mut Tuned,
    pub leaving: &'a mut bool,
    pub chosen: &'a mut Settings,
}

impl Stage<'_> {
    fn press(&mut self, tile: Tile) {
        if let Some(does) = press(tile, self.bar, self.tuned, true) {
            open(tile, does);
        }
    }

    fn choose(&mut self, change: impl FnOnce(&mut Settings)) -> Result<()> {
        change(self.chosen);
        self.bar.set(self.chosen)
    }

    fn outputs(&mut self, many: usize, chosen: usize) {
        let names = ["Speakers (Made up)", "Headphones (Made up)", "A television with a very long made-up name indeed"];
        self.tuned.outputs = names.into_iter().take(many).enumerate().map(|(n, name)| outputs::Output { id: n.to_string(), name: name.into(), is_default: n == chosen }).collect();
    }

    fn screens(&mut self, many: usize) {
        self.tuned.screens = (0..many).map(|n| brightness::Screen { id: n.to_string(), name: format!("Made-up screen {}", n + 1), internal: false, percent: Some(70 - 8 * n as u8) }).collect();
    }

    /// A laptop with all of it.
    fn laptop(&mut self) {
        let on = Some(radios::State::On);
        *self.tuned = Tuned { radios: radios::Radios { wifi: on, bluetooth: on }, devices: vec!["Made-up mouse".into()], quiet: Some(false), dark: Some(true), mode: Some(Mode::Balanced), read: true, ..Tuned::default() };
        self.outputs(3, 0);
        self.screens(1);
        around(Network { kind: NetworkKind::Wifi { bars: 4 }, internet: true, name: "A made-up network".into() }, Some(Battery { percent: 82, charging: false, plugged: false }));
    }
}

/// As if they had been read.
pub fn around(network: Network, battery: Option<Battery>) {
    if let Ok(mut around) = AROUND.lock() {
        *around = (network, battery);
    }
}

fn hear(volume: f32, muted: bool) {
    let sound = status::Sound { volume, muted };
    if let Ok(mut system) = SYSTEM.lock() {
        *system = (format!("\u{E701}{}", status::sound_glyph(&sound)), Some(sound), String::from("Wi-Fi"));
    }
    post(WM_STATUS_READ);
}

/// What it says, ms to the next one, and what happens, in the loop.
type Step = (&'static str, u64, fn(&mut Stage) -> Result<()>);

const STEPS: [Step; 55] = [
    ("the panel opens: a laptop with all of it", 2600, |s| {
        s.laptop();
        hear(0.30, false);
        Ok(())
    }),
    ("the volume goes up", 900, |_| {
        hear(0.80, false);
        Ok(())
    }),
    ("muted", 900, |_| {
        hear(0.80, true);
        Ok(())
    }),
    ("and not", 900, |_| {
        hear(0.80, false);
        Ok(())
    }),
    ("the sound's subview opens", 1400, |s| {
        s.press(Tile::Sound);
        Ok(())
    }),
    ("the apps are known", 1500, |_| {
        crate::feeds::mixer::pretend(3);
        Ok(())
    }),
    ("two more apps sound", 1300, |_| {
        crate::feeds::mixer::pretend(5);
        Ok(())
    }),
    ("one is louder, and another muted", 1000, |_| {
        crate::feeds::mixer::loud(3, 0.9);
        crate::feeds::mixer::hush(0);
        Ok(())
    }),
    ("only one is left", 1100, |_| {
        crate::feeds::mixer::pretend(1);
        Ok(())
    }),
    ("none", 1100, |_| {
        crate::feeds::mixer::pretend(0);
        Ok(())
    }),
    ("on a low screen, with five: it rolls", 1500, |s| {
        s.bar.quick_low(Some(480.0));
        crate::feeds::mixer::pretend(5);
        Ok(())
    }),
    ("back", 1000, |s| {
        s.bar.quick_back();
        Ok(())
    }),
    ("the sound's again", 1500, |s| {
        s.bar.quick_view(Tile::Sound);
        Ok(())
    }),
    ("the screen as it is", 1200, |s| {
        s.bar.quick_low(None);
        Ok(())
    }),
    ("another output is chosen", 1100, |s| {
        s.outputs(3, 2);
        Ok(())
    }),
    ("one goes, and the first is chosen", 1100, |s| {
        s.outputs(2, 0);
        Ok(())
    }),
    ("back again", 1000, |s| {
        s.bar.quick_back();
        Ok(())
    }),
    ("the power's subview", 1400, |s| {
        s.press(Tile::Power);
        Ok(())
    }),
    ("another mode is chosen", 1000, |s| {
        work(Mode::Performance, s.tuned);
        Ok(())
    }),
    ("the network's", 1400, |s| {
        s.bar.quick_view(Tile::Network);
        Ok(())
    }),
    ("Wi-Fi off, by its switch", 900, |s| {
        s.press(Tile::Network);
        Ok(())
    }),
    ("and on, from the tile", 1200, |s| {
        s.bar.quick_back();
        s.press(Tile::Network);
        Ok(())
    }),
    ("Wi-Fi off", 900, |s| {
        s.press(Tile::Network);
        Ok(())
    }),
    ("Wi-Fi on", 900, |s| {
        s.press(Tile::Network);
        Ok(())
    }),
    ("quiet on, dark off, awake on", 1100, |s| {
        [Tile::Quiet, Tile::Dark, Tile::Awake].into_iter().for_each(|tile| s.press(tile));
        Ok(())
    }),
    ("quiet off, dark on, awake off", 1000, |s| {
        [Tile::Quiet, Tile::Dark, Tile::Awake].into_iter().for_each(|tile| s.press(tile));
        Ok(())
    }),
    ("one that opens something, and the colour picker", 600, |s| {
        [Tile::Night, Tile::Picker].into_iter().for_each(|tile| s.press(tile));
        Ok(())
    }),
    ("in the settings: every small tile there is", 1500, |s| s.choose(|to| to.quick_small = Tile::ALL.map(|(tile, _)| tile).into_iter().filter(|tile| !to.quick_wide.contains(tile)).collect())),
    ("a low screen: the small ones go in pages", 1600, |s| {
        s.bar.quick_low(Some(480.0));
        Ok(())
    }),
    ("the second page", 1000, |s| {
        s.bar.quick_page(1);
        Ok(())
    }),
    ("and the first", 1000, |s| {
        s.bar.quick_page(0);
        Ok(())
    }),
    ("the screen as it is, and three to dim", 1400, |s| {
        s.bar.quick_low(None);
        s.screens(3);
        Ok(())
    }),
    ("one again", 1200, |s| {
        s.screens(1);
        Ok(())
    }),
    ("in the settings: the small ones first, then the sliders", 1500, |s| s.choose(|to| to.quick_sections = vec![Section::Small, Section::Sliders, Section::Wide, Section::Foot])),
    ("in the settings: four small, in another order", 1500, |s| s.choose(|to| to.quick_small = vec![Tile::Cast, Tile::Dark, Tile::Snip, Tile::Quiet])),
    ("in the settings: three wide, and the last one has its row", 1300, |s| s.choose(|to| to.quick_wide.retain(|tile| *tile != Tile::Bluetooth))),
    ("in the settings: neither the wide ones nor the foot", 1300, |s| s.choose(|to| to.quick_sections = vec![Section::Small, Section::Sliders])),
    ("in the settings: as they were at first", 1600, |s| {
        let first = Settings::default();
        s.choose(|to| (to.quick_sections, to.quick_wide, to.quick_small) = (first.quick_sections, first.quick_wide, first.quick_small))
    }),
    ("the pencil: the tiles are edited", 1600, |s| {
        s.bar.quick_edit(true);
        Ok(())
    }),
    ("two go away, one of each kind", 1300, |s| s.choose(|to| [Tile::Bluetooth, Tile::Cast].map(Change::Away).iter().for_each(|change| change.done(&mut to.quick_wide, &mut to.quick_small)))),
    ("two are added", 1300, |s| s.choose(|to| [Change::Add(Tile::Bluetooth, true), Change::Add(Tile::Sharing, false)].iter().for_each(|change| change.done(&mut to.quick_wide, &mut to.quick_small)))),
    ("the last goes first", 1300, |s| s.choose(|to| to.quick_small.rotate_right(1))),
    ("one is made wide, and another small", 1500, |s| s.choose(|to| [Change::Add(Tile::Dark, true), Change::Add(Tile::Sound, false)].iter().for_each(|change| change.done(&mut to.quick_wide, &mut to.quick_small)))),
    ("on a low screen those to add go in pages", 1500, |s| {
        s.bar.quick_low(Some(480.0));
        Ok(())
    }),
    ("the second page of them", 1100, |s| {
        s.bar.quick_shelf(1);
        Ok(())
    }),
    ("done", 1500, |s| {
        s.bar.quick_low(None);
        s.bar.quick_edit(false);
        let first = Settings::default();
        s.choose(|to| (to.quick_wide, to.quick_small) = (first.quick_wide, first.quick_small))
    }),
    ("another PC: no radio, no battery, no power mode, one output", 1700, |s| {
        (s.tuned.radios, s.tuned.mode) = (radios::Radios::default(), None);
        s.outputs(1, 0);
        around(Network { kind: NetworkKind::Ethernet, internet: true, name: "Ethernet".into() }, None);
        Ok(())
    }),
    ("the laptop again", 1500, |s| {
        s.laptop();
        Ok(())
    }),
    ("the ways of leaving", 1100, |s| {
        *s.leaving = true;
        Ok(())
    }),
    ("and back", 1100, |s| {
        *s.leaving = false;
        Ok(())
    }),
    ("all at once: a subview opens", 80, |s| {
        s.press(Tile::Sound);
        Ok(())
    }),
    ("back, while it still moves", 80, |s| {
        s.bar.quick_back();
        Ok(())
    }),
    ("another, and an output goes", 80, |s| {
        s.press(Tile::Power);
        s.outputs(2, 1);
        Ok(())
    }),
    ("and back", 1000, |s| {
        s.bar.quick_back();
        Ok(())
    }),
    ("the end", 0, |_| Ok(())),
];

/// The made-up run after its first step, which the loop has [`play`]ed: each step is said on stderr, and when.
pub fn pretend() {
    lumbak_core::aside::spawn(|| {
        let begun = Instant::now();
        for (n, (says, wait, _)) in STEPS.iter().enumerate() {
            eprintln!("quick step {n}, {:.1} s: {says}", begun.elapsed().as_secs_f32());
            if n > 0 {
                unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_QUICK_READ, WPARAM(0), LPARAM(n as isize)) };
            }
            std::thread::sleep(Duration::from_millis(*wait));
        }
    });
}

/// That step happens. What shows is told after.
pub fn play(n: usize, mut stage: Stage) -> Result<()> {
    STEPS.get(n).map_or(Ok(()), |(.., step)| step(&mut stage))
}

/// Whether a click on that spot closes the panel, and is done with it away.
pub fn closes(spot: Spot) -> bool {
    matches!(spot, Spot::Settings | Spot::Connect | Spot::Updates | Spot::Lock | Spot::Leave(_))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bar::Panel;
    use lumbak_compose::{Engine, Painter, Screen, Sound};
    use lumbak_core::accent::Accent;
    use lumbak_core::settings::Look;

    /// What the edit mode does is written where the settings are, on every bar, and nowhere if it changes nothing.
    #[test]
    fn a_change_of_the_tiles_is_kept() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("lumbak-tiles-{}", std::process::id()));
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let mut chosen = Settings { look: Look::Islands, ..Settings::default() };
        let mut bars = [Bar::new(&engine, &painter, &Sound::new(&painter)?, Screen::unseen(&engine, 1920, 1080, 1.0)?, 10.0, &chosen)?];
        edit(&Change::Add(Tile::Dark, false), &mut chosen, &mut bars, None, &painter, Some(&dir))?;
        assert!(!dir.exists());
        edit(&Change::Away(Tile::Dark), &mut chosen, &mut bars, None, &painter, Some(&dir))?;
        let kept = Settings::load(&dir).quick_small;
        _ = std::fs::remove_dir_all(&dir);
        assert!(!kept.contains(&Tile::Dark) && kept.len() == Tile::FIRST.len() - 1);
        assert!(kept == chosen.quick_small && kept == bars[0].chosen().quick_small);
        Ok(())
    }

    /// All of the made-up run on a bar of a monitor that isn't there, 1080 px high: every step can be shown, and the panel
    /// is never higher than its room.
    #[test]
    fn the_made_up_run_can_be_shown_all_of_it() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        for scale in [1.0, 1.5] {
            let mut chosen = Settings { look: Look::Islands, ..Settings::default() };
            let mut bar = Bar::new(&engine, &painter, &Sound::new(&painter)?, Screen::unseen(&engine, 1920, 1080, scale)?, 10.0, &chosen)?;
            bar.set(&chosen)?;
            let (mut tuned, mut leaving) = (Tuned::default(), false);
            let heard = Some(status::Sound { volume: 0.3, muted: false });
            for (n, (says, ..)) in STEPS.iter().enumerate() {
                play(n, Stage { bar: &mut bar, tuned: &mut tuned, leaving: &mut leaving, chosen: &mut chosen })?;
                // (On a light accent half of the time: what is on a tile that is on is painted again, dark.)
                let accent = if n % 2 == 0 { Accent::Own } else { Accent::Fixed([255, 230, 0]) };
                painter.recolour(crate::accent::follow(accent, true))?;
                crate::tune_one(&mut bar, &painter, heard, &tuned, leaving)?;
                if n == 0 {
                    bar.open(Some(Panel::Quick))?;
                }
                bar.quick_is_sound(says);
            }
            assert!(chosen == Settings { look: Look::Islands, ..Settings::default() } && !leaving);
        }
        Ok(())
    }
}
