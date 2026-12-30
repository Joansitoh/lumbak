use super::super::super::seen::Seen;
use super::*;
use lumbak_compose::Shot;
use lumbak_core::quick::{Mode, State, Tile};
use lumbak_core::settings::Look;
use lumbak_platform::status::{Battery, Network, NetworkKind};

const OUTPUTS: [(&str, &str, bool); 3] = [("a", "Speakers (Made up)", true), ("b", "Headphones (Made up)", false), ("c", "A television with a very long made-up name indeed", false)];

fn tell(trial: &mut Seen, panel: Panel, outputs: &[(&str, &str, bool)], wifi: bool) -> Result<()> {
    let network = Network { kind: if wifi { NetworkKind::Wifi { bars: 3 } } else { NetworkKind::None }, internet: wifi, name: if wifi { "A made-up network".into() } else { String::new() } };
    let state = State { wifi: Some(wifi), bluetooth: Some(false), mode: Some(Mode::Balanced), sound: true, battery: true, ..State::default() };
    let battery = Some(Battery { percent: 82, charging: false, plugged: true });
    let q = Quick { sound: Some(('\u{E994}', 40)), outputs, apps: None, screens: &[], state, network: &network, devices: &[], battery, known: true, leaving: false };
    if panel == Panel::Volume { trial.bar.volume(&trial.painter, &q) } else { trial.bar.rows7(&trial.painter, panel, &q) }
}

/// A Windows 7 bar with that panel open.
fn open(panel: Panel, hangs: bool, scale: f32) -> Result<Seen> {
    open_in(Look::Windows7, panel, hangs, scale)
}

fn open_in(look: Look, panel: Panel, hangs: bool, scale: f32) -> Result<Seen> {
    let mut trial = Seen::new(look, hangs, scale)?;
    trial.bar.sign(&trial.painter, Default::default(), "\u{E701}\u{E994}\u{EBA8}")?;
    trial.bar.open(Some(panel))?;
    tell(&mut trial, panel, &OUTPUTS, true)?;
    Ok(trial)
}

fn point(trial: &mut Seen, spot: Spot) -> Result<()> {
    let at = trial.bar.flyout().and_then(|fly| Some((fly.whole, fly.spots().iter().find(|s| s.1 == spot)?.0)));
    let (whole, at) = at.ok_or(windows::Win32::Foundation::E_FAIL)?;
    let to = (whole.x + at.x + at.w / 2.0, whole.y + at.y + at.h / 2.0);
    assert!(trial.bar.hit(to.0, to.1) == Some(Hit::Quick(spot, 0.0)), "{spot:?}");
    trial.bar.point(Some(to))
}

fn at(trial: &Seen) -> Shape {
    trial.bar.flyout_at().unwrap()
}

/// The dark line of its frame is there, its white sheet and its band, 8 px from the bar.
fn framed(trial: &Seen, seen: &Shot) {
    let (at, k) = (at(trial), trial.bar.screen.scale);
    let bar = trial.bar.ground();
    let gap = if trial.bar.screen.hangs() { at.y - bar.y - bar.h } else { bar.y - at.y - at.h };
    assert_eq!(gap, (8.0 * k).round());
    let px = |x: f32, y: f32| seen.at((at.x + x) as i32, (at.y + y) as i32);
    assert!(px(at.w / 2.0, 0.0)[0] < 90, "{:?}", px(at.w / 2.0, 0.0));
    assert_eq!(px(11.0 * k, 11.0 * k), [255; 4]);
    assert_eq!(px(11.0 * k, at.h - 11.0 * k), [0xFB, 0xF5, 0xF1, 255]);
}

#[test]
fn each_panel_is_a_white_sheet_in_glass_over_its_sign() -> Result<()> {
    for (panel, name, on) in [(Panel::Volume, "volume", Spot::Outputs), (Panel::Network, "network", Spot::Tile(Tile::Bluetooth)), (Panel::Power, "power", Spot::Go("powercfg.cpl"))] {
        let mut trial = open(panel, false, 1.0)?;
        point(&mut trial, on)?;
        framed(&trial, &trial.seen(&format!("fly-{name}"))?);
    }
    Ok(())
}

#[test]
fn they_hang_from_a_bar_at_the_top_at_another_scale() -> Result<()> {
    let mut trial = open(Panel::Volume, true, 1.5)?;
    point(&mut trial, Spot::Mute)?;
    framed(&trial, &trial.seen("fly-top")?);
    Ok(())
}

/// Windows Vista's have a grey band, nearer the bar; its clock is smaller and all in its sheet.
#[test]
fn vistas_are_the_same_in_its_frame() -> Result<()> {
    for (panel, name) in [(Panel::Volume, "volume"), (Panel::Network, "network"), (Panel::Power, "power")] {
        let trial = open_in(Look::WindowsVista, panel, false, 1.0)?;
        let (seen, at) = (trial.seen(&format!("vista-{name}"))?, at(&trial));
        assert_eq!(at.y + at.h, trial.bar.ground().y - 4.0);
        assert_eq!(seen.at((at.x + 11.0) as i32, (at.y + at.h - 11.0) as i32), [0xF0, 0xF0, 0xF0, 255]);
    }
    let mut trial = Seen::new(Look::WindowsVista, false, 1.0)?;
    clock(&mut trial)?;
    trial.seen("vista-clock")?;
    assert_eq!((at(&trial).w, at(&trial).h), (285.0, 229.0));
    // (One at a time on a thread.)
    drop(trial);
    let mut trial = Seen::new(Look::WindowsVista, false, 1.0)?;
    trial.bar.drawer(&trial.engine, &trial.painter)?;
    trial.seen("vista-hidden").map(|_| ())
}

/// The slider stays where it is when the outputs come at its left, and goes back to be narrow.
#[test]
fn the_outputs_come_beside_the_slider() -> Result<()> {
    let mut trial = open(Panel::Volume, false, 1.0)?;
    let (narrow, slider) = (at(&trial), trial.bar.slider_at());
    trial.bar.unfold()?;
    tell(&mut trial, Panel::Volume, &OUTPUTS, true)?;
    assert!(trial.bar.slider_at() == slider && at(&trial).x + at(&trial).w == narrow.x + narrow.w);
    point(&mut trial, Spot::Output(1))?;
    framed(&trial, &trial.seen("fly-outputs")?);
    // With one alone there is nothing to choose.
    tell(&mut trial, Panel::Volume, &OUTPUTS[..1], true)?;
    assert!(at(&trial) == narrow);
    Ok(())
}

fn note(id: u32, app: &str, text: &str, extra: lumbak_core::toast::Extra) -> Note {
    Note { id, app: String::new(), app_name: app.into(), title: format!("Made-up notification {id}"), text: text.into(), when: std::time::SystemTime::now(), extra: Arc::new(extra) }
}

/// The flag's: as high as what it has to say needs, what it lists on its sheet and nothing over the band.
#[test]
fn the_flag_lists_what_there_is() -> Result<()> {
    use lumbak_core::toast::{Button, Extra, Go, Reply};
    let go = || Go::App("made up".into());
    let button = |label: &str| Button { label: label.into(), go: go(), tone: Default::default() };
    let carries = Extra { buttons: vec![button("Mark as read"), button("Later")], reply: Some(Reply { input: "box".into(), hint: "Type a reply".into(), go: go() }), ..Extra::default() };
    let long = "Somebody has written something long enough to need more than one line of a card, and then some more of it";
    let some = [note(5, "Made-up mail", "Nothing of the user's", carries), note(4, "Chat", long, Extra::default())];
    let many: Vec<Note> = (0..9).rev().map(|id| note(id, "Made-up mail", long, Extra::default())).collect();
    for (name, scale, hangs, held) in [("fly-notes", 1.0, false, &some[..]), ("fly-notes-none", 1.0, false, &[]), ("fly-notes-top", 1.5, true, &many)] {
        let mut trial = Seen::new(Look::Windows7, hangs, scale)?;
        trial.bar.open(Some(Panel::Notes))?;
        trial.bar.notes(&trial.painter, held, &mut Icons::new())?;
        trial.seen(name)?;
        let at = at(&trial);
        assert!(at.h <= (460.0 * scale).round() && at.h >= (200.0 * scale).round(), "{name}: {at:?}");
        framed(&trial, &trial.seen(name)?);
        let spots: Vec<(Shape, Spot)> = trial.bar.flyout().map(|fly| fly.spots().to_vec()).unwrap_or_default();
        assert_eq!(spots.iter().any(|(_, spot)| *spot == Spot::Clear), !held.is_empty());
        let foot = at.h - ((INSIDE + BAND) * scale).round();
        assert!(spots.iter().all(|(on, spot)| matches!(spot, Spot::Go(_)) || on.y + on.h <= foot), "{name}");
    }
    Ok(())
}

/// What lights up in it: a card with its cross, a button, the box, and the two links; and it says how many are left.
#[test]
fn the_flags_list_answers_to_the_pointer() -> Result<()> {
    use lumbak_core::toast::{Button, Extra, Go, Reply};
    let go = || Go::App("made up".into());
    let carries = Extra { buttons: vec![Button { label: "Mark as read".into(), go: go(), tone: Default::default() }, Button { label: "Later".into(), go: go(), tone: Default::default() }], reply: Some(Reply { input: "box".into(), hint: "Type a reply".into(), go: go() }), ..Extra::default() };
    let some = [note(5, "Made-up mail", "Nothing of the user's", carries), note(4, "Chat", "Nor this", Extra::default())];
    let mut trial = Seen::new(Look::Windows7, false, 1.0)?;
    trial.bar.open(Some(Panel::Notes))?;
    trial.bar.notes(&trial.painter, &some, &mut Icons::new())?;
    let whole = at(&trial);
    for (n, spot) in [Spot::Dismiss(5), Spot::Act(5, 0), Spot::Clear, Spot::Go("ms-settings:notifications")].into_iter().enumerate() {
        let on = trial.bar.flyout().and_then(|fly| Some(fly.spots().iter().find(|s| s.1 == spot)?.0)).ok_or(windows::Win32::Foundation::E_FAIL)?;
        trial.bar.point(Some((whole.x + on.x + on.w / 2.0, whole.y + on.y + on.h / 2.0)))?;
        trial.seen(&format!("fly-notes-on-{n}"))?;
    }
    trial.bar.answer(&trial.painter, 5)?;
    trial.bar.answer_typed(&trial.painter, "Made up as well".encode_utf16())?;
    trial.seen("fly-notes-typed")?;
    // One is put away: the panel is as high as what is left, with its foot where it was; and all of it answers there.
    trial.bar.notes(&trial.painter, &some[1..], &mut Icons::new())?;
    trial.seen("fly-notes-one")?;
    let less = at(&trial);
    assert!(less.h < whole.h && (less.x, less.w, less.y + less.h) == (whole.x, whole.w, whole.y + whole.h));
    point(&mut trial, Spot::Go("ms-settings:notifications"))?;
    trial.bar.notes(&trial.painter, &[], &mut Icons::new())?;
    trial.seen("fly-notes-none-left")?;
    // And with many it is as high as before, and no more than it may be.
    let apps = ["Chat", "Mail", "Photos", "Music", "News"];
    let many: Vec<Note> = (0..20).map(|n| note(10 + n, apps[n as usize % 5], "One of many", Extra::default())).collect();
    trial.bar.notes(&trial.painter, &many, &mut Icons::new())?;
    trial.seen("fly-notes-many")?;
    assert_eq!((at(&trial).h, at(&trial).y + at(&trial).h), (460.0, whole.y + whole.h));
    Ok(())
}

/// The clock's panel is open, on a made-up day.
fn clock(trial: &mut Seen) -> Result<()> {
    let day = |day| lumbak_core::month::Date { year: 2026, month: 12, day };
    let home = Home { among: None, greeting: "", date: "", time: "", today: day(26), shown: (2026, 12), month: "", days: [""; 7], track: None, cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None };
    trial.bar.open(Some(Panel::Calendar))?;
    trial.bar.calendar(&trial.painter, &home)
}

/// The clock's: its hands are over its face, and the light goes under the words of the day.
#[test]
fn the_clock_has_a_month_and_hands() -> Result<()> {
    let mut trial = Seen::new(Look::Windows7, false, 1.0)?;
    clock(&mut trial)?;
    let at = at(&trial);
    for (name, aside) in [("fly-clock", (263.0, 235.0)), ("fly-clock-day", (176.0, 29.0)), ("fly-clock-next", (178.0, 66.0))] {
        trial.bar.point(Some((at.x + aside.0, at.y + aside.1)))?;
        framed(&trial, &trial.seen(name)?);
    }
    Ok(())
}

/// The icons kept away are three to a row on the same sheet, and under them the way to choose them.
#[test]
fn the_hidden_icons_have_a_sheet_with_a_link() -> Result<()> {
    let mut trial = Seen::new(Look::Windows7, false, 1.0)?;
    trial.bar.drawer(&trial.engine, &trial.painter)?;
    let at = trial.bar.tray.at().unwrap();
    assert_eq!((at.w, at.h), (3.0 * 32.0 + 28.0, 32.0 + 28.0 + BAND));
    let icon = trial.bar.tray_cell(1);
    assert!(trial.bar.hit(icon.x + 16.0, icon.y + 16.0) == Some(Hit::Tray(1)));
    trial.bar.point(Some((icon.x + 16.0, icon.y + 16.0)))?;
    let seen = trial.seen("fly-hidden-icon")?;
    assert_eq!(seen.at((at.x + 100.0) as i32, (at.y + 20.0) as i32), [255; 4]);
    let link = (at.x + at.w / 2.0, at.y + at.h - INSIDE - BAND / 2.0);
    assert!(trial.bar.hit(link.0, link.1) == Some(Hit::Choose(true)));
    trial.bar.point(Some(link))?;
    trial.seen("fly-hidden-link")?;
    Ok(())
}

/// Told the same again nothing is painted: only what is another comes, in the same panel.
#[test]
fn what_is_told_again_stays() -> Result<()> {
    let mut trial = open(Panel::Network, false, 1.0)?;
    let (whole, left) = (at(&trial), trial.bar.gone.len());
    tell(&mut trial, Panel::Network, &[], true)?;
    assert_eq!(trial.bar.gone.len(), left);
    tell(&mut trial, Panel::Network, &[], false)?;
    assert!(trial.bar.gone.len() == left + 1 && at(&trial) == whole);
    framed(&trial, &trial.seen("fly-offline")?);
    Ok(())
}
