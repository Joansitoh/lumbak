//! The look of macOS (`docs/MACOS.md`): on each monitor a Dock and a menu bar, each a bar as the others with some of the parts, by the
//! options that `lumbak_core::mac::dress` makes of the user's. The Dock is one island with the apps and Start; the menu bar is our look
//! Base at the top, thinner, with all the rest and, at its left, our mark and the name of the app in front. Here is what the rest of the
//! bar asks for that to be so. (That Windows has no menus of the programs to put there is why there are none.)
use super::*;
use lumbak_core::mac::{self as core, Strip};
use lumbak_core::settings::{Look, Settings, StartIcon};

/// The Dock: from one icon to the next, an icon, from the Dock's end to the first one's place, how high it is, and its corner, which goes
/// around that of an icon.
pub(super) const SLOT: f32 = 62.0;
pub(super) const ICON: f32 = 48.0;
const PAD: f32 = 7.0;
const DOCK: f32 = 76.0;
const ROUND: f32 = 24.0;
/// An open app's dot, and its middle from the Dock's foot.
const DOT: f32 = 4.0;
const FOOT: f32 = 5.5;
/// The menu bar: how high it is; what a sign or an icon of the tray takes; and from the end of a part to what it says, and from the side of
/// the screen to the first part.
const MENU: f32 = 30.0;
pub(super) const CELL: f32 = 28.0;
pub(super) const ENDS: f32 = 10.0;
pub(super) const AIR: f32 = 8.0;
/// Our mark, from the part's end; how big it is; from it to the name; and the longest a name can be.
const MARK: f32 = 12.0;
const SIDE: f32 = 17.0;
const AFTER: f32 = 14.0;
const LONGEST: f32 = 240.0;
/// The Dock's glass: nothing is read on it, so more is seen through it than through ours.
pub(super) const CLEAR: Color = Color { A: 88, R: 44, G: 48, B: 60 };
/// Start's icon in the Dock: how round, and its sign.
const PLATE: Color = Color { A: 240, R: 246, G: 246, B: 248 };
const SIGN: Color = Color { A: 255, R: 46, G: 48, B: 56 };
const TILE: f32 = 11.0;
const TILES: f32 = 24.0;

/// What a bar has across it, in logical px.
pub(super) fn high(strip: Strip) -> f32 {
    match strip {
        Strip::Menu => MENU,
        Strip::Dock => DOCK,
    }
}

pub(super) struct Mac {
    strip: Strip,
    /// What the menu bar says at its left: the mark; and the name, on the first of these. The other had the one before.
    mark: Surface,
    names: [Surface; 2],
    name: String,
}

/// Our mark as a menu bar has one, of one colour: the bar with two eyes, and the line under where it looks.
fn face(side: f32, high: f32) -> [(Shape, Color); 4] {
    let (k, dark) = (side / 24.0, Color { A: 200, R: 16, G: 18, B: 26 });
    let top = ((high - 14.0 * k) / 2.0).round();
    let eye = |x: f32| (Shape { x: x * k, y: top + 3.2 * k, w: 2.4 * k, h: 4.6 * k, r: 1.2 * k }, dark);
    [(Shape { x: 0.0, y: top, w: side, h: 10.8 * k, r: 3.0 * k }, WHITE), eye(12.2), eye(17.4), (Shape { x: 12.0 * k, y: top + 12.4 * k, w: 8.4 * k, h: 1.9 * k, r: 0.95 * k }, WHITE)]
}

impl Mac {
    pub fn new(painter: &Painter, strip: Strip, _scale: f32) -> Result<Mac> {
        Ok(Mac { strip, mark: Surface::new(painter, 1, 1)?, names: [Surface::new(painter, 1, 1)?, Surface::new(painter, 1, 1)?], name: String::new() })
    }
}

impl Bar {
    /// Which of the two of macOS' look it is.
    pub fn mac_strip(&self) -> Option<Strip> {
        self.mac.as_ref().map(|mac| mac.strip)
    }

    pub fn is_dock(&self) -> bool {
        self.mac_strip() == Some(Strip::Dock)
    }

    pub fn is_menu(&self) -> bool {
        self.mac_strip() == Some(Strip::Menu)
    }

    /// Whether, by those options, this bar goes on as it is, if either has to do with this look.
    pub(super) fn strip_suits(&self, chosen: &Settings) -> Option<bool> {
        match (self.mac_strip(), chosen.look == Look::Macos) {
            (None, false) => None,
            (Some(strip), true) => Some(core::dress(chosen, strip).position == self.screen.edge),
            _ => Some(false),
        }
    }

    // ---- The row

    /// From the end of the apps to the first of them.
    pub(super) fn pad(&self) -> f32 {
        if self.is_dock() { PAD } else { super::PAD }
    }

    /// Between two parts.
    pub(super) fn between_parts(&self) -> f32 {
        if self.is_menu() { 0.0 } else { GAP }
    }

    /// From one app to the next, at the closest.
    pub(super) fn closest(&self) -> f32 {
        if self.is_dock() { ICON + 4.0 } else { fit::CLOSEST }
    }

    /// How long the apps are, with one every `step`; or what the menu bar has in their place.
    pub(super) fn apps_long(&self, step: f32) -> f32 {
        self.apps_long_of(self.shown.len(), step)
    }

    pub(super) fn apps_long_of(&self, apps: usize, step: f32) -> f32 {
        match &self.mac {
            Some(mac) if mac.strip == Strip::Menu => self.px(MARK + SIDE + AFTER) + mac.names[0].size().0 as f32 + self.px(MARK),
            _ => self.px(self.first()) + step * apps as f32 + self.px(self.last()),
        }
    }

    /// That part is on the other bar, or has no place now. (What the main pill says comes and goes: with nothing in particular
    /// to say it has no place in a menu bar. The rest of it is in its panel.)
    pub(super) fn elsewhere(&self, part: Part) -> bool {
        match self.mac_strip() {
            Some(Strip::Dock) => part != Part::Apps,
            Some(Strip::Menu) => part == Part::Pill && self.says_nothing(),
            None => false,
        }
    }

    fn says_nothing(&self) -> bool {
        self.is_menu() && matches!(self.said, None | Some(Face::Idle(_)))
    }

    /// `Bar::fitting` of the Dock, that has only its apps.
    pub(super) fn fitting_dock(&self, apps: usize) -> fit::Given {
        let (slot, over) = (self.px(self.slot()), self.apps_long_of(apps, self.px(self.slot())) + 2.0 * self.air() - self.screen.long());
        lumbak_core::fit::compress(&lumbak_core::fit::Row { over, gaps: (0, 0.0), ends: (0, 0.0), widgets: Default::default(), words: 0.0, apps: (apps, slot - self.px(self.closest())) })
    }

    /// How round a part of the row is that is so high.
    pub(super) fn round_part(&self, high: f32) -> f32 {
        self.corner(if self.is_dock() { self.px(ROUND) } else { high / 2.0 })
    }

    /// Whether that part can be taken: any but our mark, and what is on the Dock.
    pub(super) fn loose_part(&self, part: Part) -> bool {
        self.mac.is_none() || self.is_menu() && part != Part::Apps
    }

    // ---- The Dock

    /// The dot under that app, if it is open: one, however many windows it has.
    pub(super) fn dots(&self, i: usize, marks: Marks) -> Option<Vec<Shape>> {
        let slot = self.px(self.slot());
        let (dot, x) = (self.px(DOT), self.tile_at(i) + slot / 2.0);
        let at = Shape { x: (x - dot / 2.0).round(), y: self.px(self.high()) - self.px(FOOT + DOT / 2.0), w: dot, h: dot, r: dot / 2.0 };
        self.is_dock().then(|| (0..marks.count.min(1)).map(|_| self.stood(at)).collect())
    }

    /// Start, as an icon among the others: a light plate with its mark on it.
    pub(super) fn dock_flag(&self, dc: &Context, (w, h): (f32, f32), of: StartIcon, ink: Color) -> Result<()> {
        let (side, sign) = (self.px(ICON), self.px(TILES));
        let (x, y) = (((w - side) / 2.0).round(), ((h - side) / 2.0).round());
        fill(dc, Shape { x, y, w: side, h: side, r: self.px(TILE) }, PLATE)?;
        let ink = if ink == WHITE { SIGN } else { ink };
        let (x, y) = (((w - sign) / 2.0).round(), ((h - sign) / 2.0).round());
        start::mark(of, x, y, sign, self.screen.scale).into_iter().try_for_each(|(at, tint)| fill(dc, at, if tint == WHITE { ink } else { tint }))
    }

    // ---- The menu bar

    /// Whether that panel is in the corner of the screen, and not under what it is of: the control centre and the notifications.
    pub(super) fn cornered(&self, panel: Panel) -> bool {
        self.is_menu() && matches!(panel, Panel::Quick | Panel::Month)
    }

    /// What the menu bar has where the apps are on another one.
    pub(super) fn mark_menu(&self) -> Result<()> {
        let Some(mac) = self.mac.as_ref().filter(|mac| mac.strip == Strip::Menu) else { return Ok(()) };
        let (side, high) = (self.px(SIDE), self.px(MENU));
        mac.mark.resize(side as u32, high as u32)?;
        mac.mark.paint(|dc| face(side, high).into_iter().try_for_each(|(at, tint)| fill(dc, at, tint)))?;
        mac.mark.place(self.px(MARK), 0.0)?;
        self.apps.hold(mac.mark.visual())?;
        for name in &mac.names {
            name.place(self.px(MARK + SIDE + AFTER), 0.0)?;
            name.visual().SetOpacity(0.0)?;
            self.apps.hold(name.visual())?;
        }
        Ok(())
    }

    /// The menu bar says whose the window in front is. (With none, the desktop is what is in front.)
    pub(super) fn name_front(&mut self, apps: &[Button], front: isize) -> Result<()> {
        let window = apps.iter().flat_map(|app| &app.windows).find(|window| window.hwnd == front);
        let name = window.map_or_else(|| crate::say("Desktop", "Escritorio").to_string(), |window| wins::name(&window.app, Some(front)));
        let Some(mac) = self.mac.as_mut().filter(|mac| mac.name != name) else { return Ok(()) };
        mac.name = name;
        mac.names.swap(0, 1);
        let (high, on) = (self.px(MENU), self.mac.as_ref().map(|mac| (&mac.names, &mac.name)));
        let Some((names, name)) = on else { return Ok(()) };
        let (w, h) = self.face.measure(name)?;
        let most = self.px(LONGEST);
        names[0].resize(w.min(most).ceil() as u32 + 1, high as u32)?;
        names[0].paint(|dc| self.face.draw(dc, name, 0.0, ((high - h) / 2.0).round(), most))?;
        names[1].leave()?;
        names[0].arrive()?;
        self.lay()
    }
}

/// Of those bars, the first `on` says yes to that has the apps and Start: in this look a monitor has another, and first. (With none, the
/// first that has them.)
pub fn with_apps(bars: &[Bar], on: impl Fn(&Bar) -> bool) -> usize {
    let first = |on: &dyn Fn(&Bar) -> bool| bars.iter().position(|bar| !bar.is_menu() && on(bar));
    first(&on).or_else(|| first(&|_| true)).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::seen::{Seen, looked_at};
    use super::*;
    use lumbak_compose::shaded;
    use lumbak_core::settings::Load;
    use lumbak_platform::icons::Icon;
    use lumbak_platform::wins::Win;

    const SIZE: (i32, i32) = (1440, 900);
    const NAMES: [&str; 9] = ["Browser", "Letters", "Notes", "Music", "Photos", "Terminal", "Drawing", "Maps", "Paper"];

    /// A made-up app's icon: a round plate from one colour to another, with something light on it.
    fn icon(side: u32, n: usize) -> Icon {
        const HUES: [[u32; 2]; 9] = [[0x3BA9FF, 0x0B62E8], [0x5AD1FF, 0x1784F5], [0xFFE27A, 0xF5B81C], [0xFF6A88, 0xF02040], [0xFDFDFD, 0xDCE1EA], [0x3A3D46, 0x15171C], [0xC58BFF, 0x6C35D8], [0x7BE495, 0x1FA95A], [0xFFB067, 0xF0681E]];
        let (all, r) = (side as f32, side as f32 * 0.23);
        let px = |i: u32| {
            let (x, y) = ((i % side) as f32 + 0.5, (i / side) as f32 + 0.5);
            let within = |x: f32, y: f32, half: f32, r: f32| {
                let (dx, dy) = (((x - all / 2.0).abs() - half + r).max(0.0), ((y - all / 2.0).abs() - half + r).max(0.0));
                (r - dx.hypot(dy) + 0.5).clamp(0.0, 1.0)
            };
            let (part, on) = (within(x, y, all / 2.0, r), match n % 3 {
                0 => within(x, y, all * 0.24, all * 0.24),
                1 => within(x, y * 1.35 - all * 0.175, all * 0.28, all * 0.07),
                _ => within(x, y, all * 0.22, all * 0.09),
            });
            let of = |shift: u32| {
                let [a, b] = HUES[n % HUES.len()].map(|v| ((v >> shift) & 255) as f32);
                let (sign, ground) = (if n == 4 { [90.0, 150.0, 240.0][shift as usize / 8] } else { 250.0 }, a + (b - a) * y / all);
                ((ground + (sign - ground) * on * 0.92) * part) as u8
            };
            [of(0), of(8), of(16), (part * 255.0) as u8]
        };
        Icon { w: side, h: side, bgra: (0..side * side).flat_map(px).collect() }
    }

    /// One of the two over a desktop, with nine apps: five of them open, and the third in front.
    fn made(chosen: &Settings, strip: Strip, scale: f32, light: bool) -> Result<Seen> {
        let size = ((SIZE.0 as f32 * scale) as i32, (SIZE.1 as f32 * scale) as i32);
        let mut t = Seen::on(core::dress(&Settings { look: Look::Macos, ..chosen.clone() }, strip), scale, size)?;
        t.wall.paint(|dc| {
            let (w, h) = (size.0 as f32, size.1 as f32);
            let of = |v: u32| Color { A: 255, R: (v >> 16) as u8, G: (v >> 8) as u8, B: v as u8 };
            let hues = if light { [0xBFE3F5, 0xF3E6D8, 0xF7C9A8, 0xE9F1F7] } else { [0x141B3C, 0x46306E, 0x9C3F63, 0x1D2C55] };
            shaded(dc, Shape { x: 0.0, y: 0.0, w, h, r: 0.0 }, &[(0.0, of(hues[0])), (0.55, of(hues[1])), (1.0, of(hues[2]))])?;
            fill(dc, Shape { x: -0.1 * w, y: 0.62 * h, w: 0.7 * w, h: 0.7 * w, r: 0.35 * w }, of(hues[3]))?;
            fill(dc, Shape { x: 0.55 * w, y: -0.35 * w, w: 0.5 * w, h: 0.5 * w, r: 0.25 * w }, Color { A: 90, ..of(hues[2]) })
        })?;
        for n in 0..NAMES.len() {
            for side in [ICON, 72.0, 44.0, 32.0, 24.0, 22.0, 16.0] {
                let side = (side * scale).round() as u32;
                for dressed in [true, false] {
                    t.icons.have.insert((Seen::app(n + 10), side, dressed), Some(icon(side, n)));
                }
            }
        }
        let windows: [&[isize]; 9] = [&[1], &[], &[2, 3], &[4], &[], &[5], &[], &[6], &[]];
        let apps: Vec<Button> = windows.iter().enumerate().map(|(n, all)| Button { app: Seen::app(n + 10), windows: all.iter().map(|hwnd| Win { hwnd: *hwnd, title: NAMES[n].into(), app: Seen::app(n + 10), minimized: false }).collect(), recent: 0 }).collect();
        t.bar.show(&t.painter, &mut t.icons, &apps, 2)?;
        Ok(t)
    }

    /// What the big panels have, made up.
    fn told(t: &mut Seen) -> Result<()> {
        let one = lumbak_core::pill::Track { title: "A made-up song".into(), artist: "Nobody".into(), app: Seen::app(13), playing: true };
        let day = Home { among: None, greeting: "Good evening", date: "Wednesday, 30 December", time: "12:34", today: lumbak_core::month::Date { year: 2026, month: 12, day: 30 }, shown: (2026, 12), month: "December 2026", days: ["M", "T", "W", "T", "F", "S", "S"], track: Some(&one), cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None };
        t.bar.head(&t.painter, &day, &mut t.icons)?;
        t.bar.aside(&t.painter, Panel::Month, &day, &mut t.icons)?;
        let network = status::Network { kind: status::NetworkKind::Wifi { bars: 4 }, internet: true, name: "Home".into() };
        let state = lumbak_core::quick::State { wifi: Some(true), bluetooth: Some(true), quiet: Some(false), dark: Some(true), sound: true, ..Default::default() };
        t.bar.quick(&t.painter, &Quick { sound: Some(('\u{E767}', 60)), outputs: &[("a", "Speakers", true)], apps: None, screens: &[("0", "Screen", 70)], state, network: &network, devices: &[], battery: None, known: true, leaving: false })
    }

    /// For somebody to look at.
    #[test]
    fn how_it_looks() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        let all = Settings { widgets: vec![Widget::Load, Widget::Devices], load_values: vec![Load::Cpu, Load::Ram], ..Settings::default() };
        for (scale, light) in [(1.0, false), (1.5, false), (1.0, true)] {
            let name = |what: &str| format!("mac-{what}-{}{}", (scale * 100.0) as u32, if light { "-light" } else { "" });
            let mut t = made(&all, Strip::Dock, scale, light)?;
            looked_at(&t, &name("dock"))?;
            t.bar.look(lumbak_compose::Look::Liquid)?;
            looked_at(&t, &name("dock-liquid"))?;
            drop(t); // (one engine at a time in a thread)
            let mut t = made(&all, Strip::Menu, scale, light)?;
            looked_at(&t, &name("menu"))?;
            t.bar.busy(&t.painter, &crate::load::Loads::made_up(|_| {}).history, &[])?;
            t.bar.devices(&t.painter, &crate::devices::made_up())?;
            let track = lumbak_core::pill::Track { title: "A made-up song".into(), artist: "Nobody".into(), app: Seen::app(13), playing: true };
            t.bar.say(&Face::Media(track), &mut t.icons, None)?;
            looked_at(&t, &name("menu-full"))?;
            t.bar.history(&t.painter, &crate::load::Loads::made_up(|_| {}).history)?;
            for (panel, what) in [(Panel::Widget(Widget::Load), "load"), (Panel::Quick, "quick"), (Panel::Month, "month"), (Panel::Home, "home")] {
                told(&mut t)?;
                t.bar.open(Some(panel))?;
                looked_at(&t, &name(what))?;
            }
        }
        Ok(())
    }
}
