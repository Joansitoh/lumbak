//! What Windows 7's panels share (docs/WINDOWS7.md, section 2): the links in the band at their foot, what lights up under
//! the pointer, and the pictures at their top, drawn from boxes, balls and gradients. Their frame of glass with the white
//! sheet in it is a coat of the skin's; they fade in and out where they are.
use super::*;
use lumbak_compose::{Coat, DOWN, ball, shaded};

const fn ink(rgb: u32) -> Color {
    Color { A: 255, R: (rgb >> 16) as u8, G: (rgb >> 8) as u8, B: rgb as u8 }
}

pub const BLACK: Color = ink(0);
pub const GREY: Color = ink(0x6D6D6D);
pub const LINK: Color = ink(0x0066CC);
/// The line between two parts of a sheet.
pub const LINE: Color = ink(0xD6E5F5);
const CLEAR: Color = Color { A: 0, R: 255, G: 255, B: 255 };

/// From the panel's edge to its sheet; the band at its foot, with one link and with two; and from one link to the next.
pub const INSIDE: f32 = 8.0;
pub const BAND: f32 = 43.0;
pub const BANDS: f32 = 61.0;
const NEXT: f32 = 18.0;
/// How round what lights up is.
pub const ROUND: f32 = 3.0;
/// How big its words are.
pub const WORDS: f32 = 12.0;

/// Under the pointer, and behind what is chosen; and a button of pictures under the pointer.
pub const HOT: Coat = Coat { ramp: &[(0.0, ink(0xFAFBFD)), (1.0, ink(0xEBF3FD))], to: DOWN, line: ink(0xB8D6FB), inner: CLEAR, page: None };
pub const CHOSEN: Coat = Coat { ramp: &[(0.0, ink(0xDCEBFC)), (1.0, ink(0xC1DBFC))], to: DOWN, line: ink(0x7DA2CE), inner: ink(0xEBF4FD), page: None };
pub const BUTTON: Coat = Coat { ramp: &[(0.0, ink(0xF9F9F9)), (0.48, ink(0xF4F4F4)), (0.481, ink(0xE8E8E8)), (1.0, ink(0xF1F1F1))], to: DOWN, line: ink(0xB4B4B4), inner: ink(0xFCFCFC), page: None };

/// The words at its foot that lead somewhere.
pub struct Foot {
    links: Vec<Surface>,
    /// Where each answers, and where its words are.
    pub spots: Vec<(Shape, Spot)>,
    words: Vec<Shape>,
}

impl Foot {
    /// In the middle of the last `band` px of the sheet of `body`, which is `wide` x `high` px.
    pub fn new(painter: &Painter, scale: f32, body: &Rise, (wide, high): (f32, f32), band: f32, links: &[(&str, &'static str)]) -> Result<Foot> {
        let px = |v: f32| (v * scale).round();
        let pen = Text::plain(painter, px(WORDS), 400, LINK)?;
        let first = high - px(INSIDE + band / 2.0 + NEXT * (links.len() as f32 - 1.0) / 2.0);
        let mut foot = Foot { links: Vec::new(), spots: Vec::new(), words: Vec::new() };
        for (n, (says, to)) in links.iter().enumerate() {
            let on = words(painter, &pen, says)?;
            let (w, h) = (on.size().0 as f32, on.size().1 as f32);
            let at = Shape { x: ((wide - w) / 2.0).round(), y: first + px(NEXT) * n as f32 - (h / 2.0).round(), w, h, r: 0.0 };
            on.place(at.x, at.y)?;
            body.stick(on.visual())?;
            foot.links.push(on);
            foot.words.push(at);
            foot.spots.push((Shape { x: at.x - px(6.0), w: w + px(12.0), y: at.y - px(1.0), h: h + px(2.0), r: 0.0 }, Spot::Go(to)));
        }
        Ok(foot)
    }

    /// The panel's foot, and they with it, is so many px further down than it was.
    pub fn down(&mut self, by: f32) {
        self.spots.iter_mut().map(|(at, _)| at).chain(&mut self.words).for_each(|at| at.y += by);
    }

    /// The line under the words of what is there, if that is one of its links.
    pub fn under(&self, on: Shape) -> Option<Shape> {
        self.spots.iter().position(|(at, _)| *at == on).map(|n| underline(self.words[n]))
    }
}

/// The line under the words that are at `at`.
pub fn underline(at: Shape) -> Shape {
    Shape { y: at.y + (at.h * 0.86).round(), h: (at.h / 16.0).round().max(1.0), ..at }
}

/// A light with that finish.
pub fn light(painter: &Painter, scale: f32, coat: &'static Coat) -> Result<Light> {
    let mut light = Light::new(painter, CLEAR)?;
    for plate in &mut light.plates {
        let at = Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: (ROUND * scale).round() };
        *plate = Plate::new(painter, at, CLEAR)?.coated(coat)?.hidden()?;
    }
    Ok(light)
}

/// What says where the pointer is: a pale blue box under a thing, and a line under the words of a link.
pub struct Hover {
    round: f32,
    box_: Light,
    line: Light,
}

impl Hover {
    /// For `body` to hold: what comes after it in there goes over it. `button`: the box is a button's.
    pub fn new(painter: &Painter, scale: f32, body: &Rise, button: bool) -> Result<Hover> {
        let hold = |light: &Light| light.plates.iter().try_for_each(|plate| body.hold(plate.visual()));
        let box_ = light(painter, scale, if button { &BUTTON } else { &HOT })?;
        let line = Light::new(painter, LINK)?;
        hold(&box_)?;
        hold(&line)?;
        Ok(Hover { round: (ROUND * scale).round(), box_, line })
    }

    pub fn go(&mut self, on: Option<Shape>, foot: &Foot) -> Result<()> {
        self.mark(on, on.and_then(|at| foot.under(at)))
    }

    /// The same with the line for words that aren't at a foot.
    pub fn mark(&mut self, on: Option<Shape>, line: Option<Shape>) -> Result<()> {
        self.box_.go(on.filter(|_| line.is_none()).map(|at| Shape { r: self.round, ..at }))?;
        self.line.go(line)
    }
}

/// A loudspeaker, in a square of `side` px.
pub fn speaker(dc: &Context, (x, y): (f32, f32), side: f32) -> Result<()> {
    let k = side / 24.0;
    let at = |l: f32, t: f32, w: f32, h: f32| Shape { x: x + l * k, y: y + t * k, w: w * k, h: h * k, r: 0.0 };
    ball(dc, at(2.0, 19.5, 20.0, 4.0), (0.5, 0.5), &[(0.0, Color { A: 90, ..BLACK }), (1.0, Color { A: 0, ..BLACK })])?;
    // Its side, its front, and the light on the front's edge.
    logo(dc, "M15 1.5L21 4.5V18.5L15 22.5z", (x, y), side, ink(0x39424C))?;
    logo(dc, "M2.5 4L15 1.5V22.5L2.5 19.5z", (x, y), side, ink(0x8E9BA8))?;
    logo(dc, "M3.3 4.7L14.2 2.5V21.4L3.3 18.8z", (x, y), side, ink(0x66727F))?;
    ball(dc, at(3.9, 6.6, 10.2, 11.6), (0.35, 0.3), &[(0.0, ink(0xFFFFFF)), (0.55, ink(0xB9C2CB)), (0.85, ink(0x7C8894)), (1.0, ink(0x3C4650))])?;
    ball(dc, at(6.0, 8.9, 6.0, 7.0), (0.6, 0.65), &[(0.0, ink(0xDCE2E8)), (0.7, ink(0x8894A0)), (1.0, ink(0x4B5560))])?;
    ball(dc, at(7.6, 10.7, 2.8, 3.3), (0.35, 0.3), &[(0.0, ink(0xFFFFFF)), (1.0, ink(0x9AA6B2))])
}

/// Two screens and the world, in a square of `side` px; grey when it isn't reached.
pub fn network(dc: &Context, (x, y): (f32, f32), side: f32, reached: bool) -> Result<()> {
    let k = side / 24.0;
    let at = |l: f32, t: f32, w: f32, h: f32| Shape { x: x + l * k, y: y + t * k, w: w * k, h: h * k, r: k };
    let screen = |l: f32, t: f32| -> Result<()> {
        shaded(dc, at(l + 4.5, t + 9.5, 4.5, 2.5), &[(0.0, ink(0x8A949E)), (1.0, ink(0xC6CDD4))])?;
        shaded(dc, at(l + 2.5, t + 11.6, 8.5, 1.4), &[(0.0, ink(0xE2E6EA)), (1.0, ink(0x98A2AC))])?;
        shaded(dc, at(l, t, 13.5, 10.0), &[(0.0, ink(0xF2F4F6)), (1.0, ink(0x8C97A2))])?;
        shaded(dc, Shape { r: 0.0, ..at(l + 1.0, t + 1.0, 11.5, 8.0) }, &[(0.0, ink(0x9FDCFF)), (0.48, ink(0x3F9FE6)), (0.481, ink(0x1C74C8)), (1.0, ink(0x4FC0F4))])
    };
    screen(1.0, 1.5)?;
    screen(7.5, 8.0)?;
    let (light, dark, land) = if reached { (ink(0xC8F0FF), ink(0x1766B8), ink(0x4CB04A)) } else { (ink(0xF4F4F4), ink(0x8A8A8A), ink(0xB4B4B4)) };
    ball(dc, at(1.0, 12.5, 10.5, 10.5), (0.35, 0.28), &[(0.0, light), (0.45, Color { A: 255, R: (light.R / 2) + dark.R / 2, G: light.G / 2 + dark.G / 2, B: light.B / 2 + dark.B / 2 }), (1.0, dark)])?;
    logo(dc, "M4 14.6C5.4 13.6 7 13.5 7.6 14.4C8 15.2 6.6 15.6 6.4 16.4C6.2 17.3 5 17.2 4.4 18C3.4 17.8 2.6 16.4 4 14.6zM8 17.6C9.2 17 10.4 17.2 10.6 18.2C10.4 19.8 9.6 21 8.6 21.6C7.8 21 8 20 7.4 19.2C7.2 18.4 7.4 18 8 17.6z", (x, y), side, Color { A: 220, ..land })
}

/// A battery that stands, so full, in a square of `side` px.
pub fn battery(dc: &Context, (x, y): (f32, f32), side: f32, percent: u8) -> Result<()> {
    let k = side / 24.0;
    let at = |l: f32, t: f32, w: f32, h: f32, r: f32| Shape { x: x + l * k, y: y + t * k, w: w * k, h: h * k, r: r * k };
    let across = [(0.0, ink(0xF6F7F8)), (0.35, ink(0xD5D9DD)), (1.0, ink(0x8B939B))];
    shaded(dc, at(9.5, 1.0, 5.0, 3.0, 1.0), &across)?;
    shaded(dc, at(5.5, 3.0, 13.0, 20.0, 3.0), &[(0.0, ink(0x9AA2AA)), (1.0, ink(0x5C656E))])?;
    shaded(dc, at(6.5, 4.0, 11.0, 18.0, 2.2), &across)?;
    let most = 16.0;
    let high = (most * f32::from(percent.min(100)) / 100.0).max(1.5);
    let full = if percent > 10 { [(0.0, ink(0xB8F58C)), (0.5, ink(0x4CC61E)), (1.0, ink(0x2C9410))] } else { [(0.0, ink(0xFFB9A0)), (0.5, ink(0xE8481C)), (1.0, ink(0xA82208))] };
    shaded(dc, at(7.5, 5.0 + most - high, 9.0, high, 1.4), &full)?;
    // The light along its left side.
    fill(dc, at(8.3, 5.0, 2.0, most, 1.0), Color { A: 110, ..WHITE })
}

/// The hands' colour.
pub const HAND: Color = ink(0x2B4A56);

/// The face of the clock, `side` px across: a ring of metal, a mark for each minute, and glass over all.
pub fn face(dc: &Context, side: f32) -> Result<()> {
    let k = side / 24.0;
    let round = |by: f32| Shape { x: by * k, y: by * k, w: side - 2.0 * by * k, h: side - 2.0 * by * k, r: side };
    for (by, colours) in [
        (0.0, [(0.0, ink(0x9BA5AC)), (1.0, ink(0x6E7A82))]),
        (0.2, [(0.0, ink(0xFFFFFF)), (1.0, ink(0xA9B4BB))]),
        (0.9, [(0.0, ink(0x8E9AA2)), (1.0, ink(0xF4F7F8))]),
        (1.2, [(0.0, ink(0xD3DCE0)), (1.0, ink(0xFBFCFD))]),
    ] {
        shaded(dc, round(by), &colours)?;
    }
    // The minutes: every fifth is longer, and every fifteenth the longest. All one drawing.
    let mut marks = String::new();
    for n in 0..60 {
        let (sin, cos) = (n as f32 * std::f32::consts::TAU / 60.0).sin_cos();
        let (long, half) = if n % 15 == 0 { (1.5, 0.13) } else if n % 5 == 0 { (1.1, 0.1) } else { (0.35, 0.07) };
        let at = |far: f32, aside: f32| format!("{:.3} {:.3}", 12.0 + sin * far + cos * aside, 12.0 - cos * far + sin * aside);
        marks += &format!("M{}L{}L{}L{}z", at(10.0, -half), at(10.0, half), at(10.0 - long, half), at(10.0 - long, -half));
    }
    logo(dc, &marks, (0.0, 0.0), side, ink(0x4B7D92))?;
    // The light on the glass: all of it but what a curve cuts from the left's middle to the right's.
    logo(dc, "M1.4 12.6A10.6 10.6 0 0 1 22.6 11C17 8.6 8 9.4 1.4 12.6z", (0.0, 0.0), side, Color { A: 120, ..WHITE })
}

/// Five bars that say how good the signal is, of 0 to 4, in a square of `side` px.
pub fn bars(dc: &Context, (x, y): (f32, f32), side: f32, good: u8) -> Result<()> {
    let k = side / 24.0;
    (0..5u8).try_for_each(|n| {
        let high = 5.0 + 4.5 * f32::from(n);
        let at = Shape { x: x + (1.0 + 4.6 * f32::from(n)) * k, y: y + (23.0 - high) * k, w: 3.6 * k, h: high * k, r: 0.0 };
        let [top, end] = if n <= good { [ink(0x8FD88A), ink(0x2C8C34)] } else { [ink(0xE8E8E8), ink(0xBDBDBD)] };
        shaded(dc, at, &[(0.0, top), (1.0, end)])
    })
}

#[cfg(test)]
mod tests {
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
}
