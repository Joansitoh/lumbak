//! The look of macOS (`docs/MACOS.md`): on each monitor a Dock and a menu bar, each a bar as the others with some of the parts, by the
//! options that `lumbak_core::mac::dress` makes of the user's. The Dock is one island with the apps and Start; the menu bar is our look
//! Base at the top, thinner, with all the rest and, at its left, our mark and the name of the app in front. Here is what the rest of the
//! bar asks for that to be so. (That Windows has no menus of the programs to put there is why there are none.)
use crate::bar::looks::words::Word;
use crate::bar::*;
use lumbak_compose::{BIG, Swell};
use lumbak_core::mac::{self as core, Growth, Strip};
use lumbak_core::settings::{Look, Settings, StartIcon};
use std::cell::RefCell;

/// The Dock: from one icon to the next, an icon, from the Dock's end to the first one's place, how high it is, and its corner, which goes
/// around that of an icon.
pub(in crate::bar) const SLOT: f32 = 62.0;
pub(in crate::bar) const ICON: f32 = 48.0;
const PAD: f32 = 7.0;
const DOCK: f32 = 76.0;
const ROUND: f32 = 24.0;
/// An open app's dot, and its middle from the Dock's foot.
const DOT: f32 = 4.0;
const FOOT: f32 = 5.5;
/// The line in the Dock.
const RULE: Color = Color { A: 70, ..WHITE };
const LINE: f32 = 44.0;
/// How high the icon of an app that starts, or calls, hops.
const HOP: f32 = 30.0;
/// The menu bar: how high it is; what a sign or an icon of the tray takes; and from the end of a part to what it says, and from the side of
/// the screen to the first part.
const MENU: f32 = 30.0;
pub(in crate::bar) const CELL: f32 = 28.0;
pub(in crate::bar) const ENDS: f32 = 10.0;
pub(in crate::bar) const AIR: f32 = 8.0;
/// Our mark, from the part's end; how big it is; from it to the name; and the longest a name can be.
const MARK: f32 = 12.0;
const SIDE: f32 = 17.0;
const AFTER: f32 = 20.0;
/// From a word of its menus to the side of what lights under it.
const BESIDE: f32 = 10.0;
const LONGEST: f32 = 240.0;
/// What stands for the sign of the control centre among the system's, which no typeface has.
pub(in crate::bar) const CONTROLS: char = '\u{1}';
/// And the magnifier's, before it.
pub(in crate::bar) const SEEK: char = '\u{2}';
/// The Dock's glass: nothing is read on it, so more is seen through it than through ours.
pub(in crate::bar) const CLEAR: Color = Color { A: 88, R: 44, G: 48, B: 60 };
/// Start's icon in the Dock: how round, and its sign.
const PLATE: Color = Color { A: 240, R: 246, G: 246, B: 248 };
const SIGN: Color = Color { A: 255, R: 46, G: 48, B: 56 };
const TILE: f32 = 11.0;
const TILES: f32 = 24.0;

/// What a bar has across it, in logical px.
pub(in crate::bar) fn high(strip: Strip) -> f32 {
    match strip {
        Strip::Menu => MENU,
        Strip::Dock => DOCK,
    }
}

pub(in crate::bar) struct Mac {
    strip: Strip,
    /// What the menu bar says at its left: the mark; and the name, on the first of these. The other had the one before.
    mark: Surface,
    names: [Surface; 2],
    name: String,
    /// What the menus are of and where the word of each is, from the part's end; how they are written; the window in front, or none; the word
    /// the pointer is on, and the one whose menu is open.
    words: Vec<(Word, f32, f32)>,
    plain: Text,
    front: isize,
    over: Option<Word>,
    menu: Option<Word>,
    /// What the Dock's icons grow by, and Start's two pictures at the size they grow to: `Bar::flags`, in that order.
    swell: Option<Swell>,
    pub(in crate::bar) flags: [Surface; 2],
    /// The lines between the pinned apps and those that are there because they are open, and before the bin.
    rules: [Plate; 2],
    /// The card of a volume that is being turned (`bar/looks/hud.rs`).
    pub(in crate::bar) hud: crate::bar::looks::hud::Hud,
    /// The apps' panel opens next as a search alone (`start_pad.rs`). And the pointer is on the magnifier.
    pub(in crate::bar) seek: bool,
    glass_lit: bool,
}

thread_local! {
    /// The apps that are pinned, which the bars aren't told of any other way.
    static PINNED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// These are the pinned apps from now on, for the next time the apps are shown.
pub fn pinned(apps: &[String]) {
    PINNED.with_borrow_mut(|pins| if pins != apps { apps.clone_into(pins) });
}

/// After how many of those apps the line goes: with only pinned ones, or none, there is no line.
fn ruled<'a>(apps: impl DoubleEndedIterator<Item = &'a str> + ExactSizeIterator) -> Option<usize> {
    let all = apps.len();
    let last = PINNED.with_borrow(|pins| apps.rev().position(|app| app == COMING || folding::inside(app).any(|app| pins.iter().any(|pin| wins::same_key(pin, app)))));
    last.map(|n| all - n).filter(|n| *n < all)
}

/// Our mark as a menu bar has one, of one colour: the bar with two eyes, and the line under where it looks.
fn face(side: f32, high: f32) -> [(Shape, Color); 4] {
    let (k, dark) = (side / 24.0, Color { A: 200, R: 16, G: 18, B: 26 });
    let top = ((high - 14.0 * k) / 2.0).round();
    let eye = |x: f32| (Shape { x: x * k, y: top + 3.2 * k, w: 2.4 * k, h: 4.6 * k, r: 1.2 * k }, dark);
    [(Shape { x: 0.0, y: top, w: side, h: 10.8 * k, r: 3.0 * k }, WHITE), eye(12.2), eye(17.4), (Shape { x: 12.0 * k, y: top + 12.4 * k, w: 8.4 * k, h: 1.9 * k, r: 0.95 * k }, WHITE)]
}

impl Mac {
    pub fn new(painter: &Painter, strip: Strip, scale: f32, edge: Edge) -> Result<Mac> {
        let two = |(w, h): (f32, f32)| -> Result<_> { Ok([Surface::new(painter, w as u32, h as u32)?, Surface::new(painter, w as u32, h as u32)?]) };
        let px = |v: f32| (v * scale).round();
        let line = || Plate::new(painter, Shape::default(), RULE)?.hidden();
        let swell = if strip == Strip::Dock { Some(Swell::new(painter, edge, Growth::new(px(SLOT)))?) } else { None };
        let big = if swell.is_some() { edge.pair((BIG * px(SLOT), BIG * px(DOCK))) } else { (1.0, 1.0) };
        Ok(Mac { strip, mark: Surface::new(painter, 1, 1)?, names: two((1.0, 1.0))?, name: String::new(), words: Vec::new(), plain: Text::new(painter, px(13.0), 400, WHITE)?, front: 0, over: None, menu: None, swell, flags: two(big)?, rules: [line()?, line()?], hud: crate::bar::looks::hud::Hud::new(painter, scale)?, seek: false, glass_lit: false })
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
    pub(in crate::bar) fn strip_suits(&self, chosen: &Settings) -> Option<bool> {
        match (self.mac_strip(), chosen.look == Look::Macos) {
            (None, false) => None,
            (Some(strip), true) => Some(core::dress(chosen, strip).position == self.screen.edge),
            _ => Some(false),
        }
    }

    // ---- The row

    /// From the end of the apps to the first of them.
    pub(in crate::bar) fn pad(&self) -> f32 {
        if self.is_dock() { PAD } else { crate::bar::PAD }
    }

    /// Between two parts.
    pub(in crate::bar) fn between_parts(&self) -> f32 {
        if self.is_menu() { 0.0 } else { GAP }
    }

    /// From one app to the next, at the closest.
    pub(in crate::bar) fn closest(&self) -> f32 {
        if self.is_dock() { ICON + 4.0 } else { fit::CLOSEST }
    }

    /// How long the apps are, with one every `step`; or what the menu bar has in their place.
    pub(in crate::bar) fn apps_long(&self, step: f32) -> f32 {
        self.apps_long_of(self.shown.len(), step)
    }

    pub(in crate::bar) fn apps_long_of(&self, apps: usize, step: f32) -> f32 {
        match &self.mac {
            Some(mac) if mac.strip == Strip::Menu => self.px(MARK + SIDE + AFTER) + mac.names[0].size().0 as f32 + self.px(BESIDE),
            _ => self.px(self.first()) + step * apps as f32 + self.px(self.last()),
        }
    }

    /// That part is on the other bar, or has no place now. (What the main pill says comes and goes: with nothing in particular
    /// to say it has no place in a menu bar. The rest of it is in its panel.)
    pub(in crate::bar) fn elsewhere(&self, part: Part) -> bool {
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
    pub(in crate::bar) fn fitting_dock(&self, apps: usize) -> fit::Given {
        let (slot, over) = (self.px(self.slot()), self.apps_long_of(apps, self.px(self.slot())) + 2.0 * self.air() - self.screen.long());
        lumbak_core::fit::compress(&lumbak_core::fit::Row { over, gaps: (0, 0.0), ends: (0, 0.0), widgets: Default::default(), words: 0.0, apps: (apps, slot - self.px(self.closest())) })
    }

    /// How round a part of the row is that is so high.
    pub(in crate::bar) fn round_part(&self, high: f32) -> f32 {
        self.corner(if self.is_dock() { self.px(ROUND) } else { high / 2.0 })
    }

    /// Whether that part can be taken: any but our mark, and what is on the Dock.
    pub(in crate::bar) fn loose_part(&self, part: Part) -> bool {
        self.mac.is_none() || self.is_menu() && part != Part::Apps
    }

    // ---- The Dock

    /// The dot under that app, if it is open: one, however many windows it has.
    pub(in crate::bar) fn dots(&self, i: usize, marks: Marks) -> Option<Vec<Shape>> {
        let slot = self.px(self.slot());
        let (dot, x) = (self.px(DOT), self.tile_at(i) + slot / 2.0);
        let at = Shape { x: (x - dot / 2.0).round(), y: self.px(self.high()) - self.px(FOOT + DOT / 2.0), w: dot, h: dot, r: dot / 2.0 };
        self.is_dock().then(|| (0..marks.count.min(1)).map(|_| self.stood(at)).collect())
    }

    /// Things grow in the Dock's glass, and Start's icon is one of them. Said once, before the glass has its look.
    pub(in crate::bar) fn swells(&self) -> Result<()> {
        let Some((mac, swell)) = self.mac.as_ref().and_then(|mac| Some((mac, mac.swell.as_ref()?))) else { return Ok(()) };
        self.apps.swell(swell)?;
        for rule in &mac.rules {
            self.apps.hold(rule.visual())?;
            swell.carry(rule.visual(), 0.5)?;
        }
        self.flags.iter().zip(&mac.flags).try_for_each(|(flag, big)| {
            swell.grow(flag, self.px(SLOT), self.stand())?;
            swell.sharpen(flag, big, false)
        })
    }

    /// From the top of a tile to the foot of its icon (from its left, at a side), which stays where it is as that grows: the side by the edge.
    fn stand(&self) -> f32 {
        let (high, icon) = (self.px(DOCK), self.px(ICON));
        (if matches!(self.screen.edge, Edge::Bottom | Edge::Right) { high + icon } else { high - icon }) / 2.0
    }

    /// That app's new tile grows as the others do; and its icon is painted as big as that gets too.
    pub(in crate::bar) fn grow_tile(&mut self, painter: &Painter, icons: &mut Icons, tile: &Surface, app: &str) -> Result<()> {
        let Some(swell) = self.mac.as_ref().and_then(|mac| mac.swell.as_ref()) else { return Ok(()) };
        swell.grow(tile, self.px(SLOT), self.stand())?;
        let (side, at) = (BIG * self.px(ICON), self.icon_at(app));
        // (With no picture of its own it has its initial, which is as it is; and there is another tile once it has one.)
        let Some(icon) = icons.dressed(app, side as u32) else { return Ok(()) };
        let (w, h) = tile.size();
        let big = Surface::new(painter, BIG as u32 * w, BIG as u32 * h)?;
        big.paint(|dc| self.app_icon(dc, Some(icon), app, (BIG * at.0, BIG * at.1), side))?;
        // (A folder's plate lets what is behind it through.)
        let alone = lumbak_core::folders::is(app);
        if alone {
            tile.paint(|_| Ok(()))?;
        }
        swell.sharpen(tile, &big, alone)
    }

    /// That icon hops from its place so many times, or, with none, goes back to it; if this is a Dock and there is motion for that.
    pub(in crate::bar) fn hops(&self, tile: &Surface, times: u32) -> Result<bool> {
        let Some(swell) = self.mac.as_ref().and_then(|mac| mac.swell.as_ref()).filter(|_| times == 0 || !lumbak_compose::light()) else { return Ok(false) };
        swell.hop(tile, self.px(HOP), times)?;
        Ok(true)
    }

    /// The lines go where those apps want them, or away.
    pub(in crate::bar) fn line_dock(&self, apps: &[(String, Marks)]) -> Result<()> {
        let Some(mac) = self.mac.as_ref().filter(|mac| mac.swell.is_some()) else { return Ok(()) };
        let own = apps.len() - usize::from(apps.last().is_some_and(|app| lumbak_core::offers::is_bin(&app.0)));
        let places = [ruled(apps[..own].iter().map(|app| app.0.as_str())), Some(own).filter(|own| (1..apps.len()).contains(own))];
        for (rule, n) in mac.rules.iter().zip(places) {
            let Some(n) = n else { rule.fade(0.0)?; continue };
            let high = self.px(LINE);
            let at = self.stood(Shape { x: self.tile_at(n), y: ((self.px(DOCK) - high) / 2.0).round(), w: 1.0, h: high, r: 0.0 });
            // (Out of sight, it appears there.)
            if rule.to().h == 0.0 { rule.put(at)? } else { rule.go(at)? }
            rule.fade(1.0)?;
        }
        Ok(())
    }

    /// The dot goes with the icon over it.
    pub(in crate::bar) fn grow_dot(&self, dot: &Plate) -> Result<()> {
        let Some(swell) = self.mac.as_ref().and_then(|mac| mac.swell.as_ref()) else { return Ok(()) };
        swell.carry(dot.visual(), self.px(DOT) / 2.0)
    }

    /// How far out of the Dock what is under the pointer stands now, with the air there is between it and what is over it.
    fn stands_out(&self) -> f32 {
        let much = self.mac.as_ref().and_then(|mac| mac.swell.as_ref()).map_or(0.0, Swell::much);
        if much == 0.0 { 0.0 } else { (self.px(ICON) * (1.0 + much) - (self.px(DOCK) + self.px(ICON)) / 2.0).max(0.0).ceil() }
    }

    /// The Dock with what stands out of it, up to `more` px over that.
    pub(in crate::bar) fn dock_box(&self, more: f32) -> Shape {
        let (dock, out) = (self.screen.lay(self.shapes()[2]), self.stands_out());
        let out = if out == 0.0 { 0.0 } else { out + more };
        self.screen.turn(Shape { y: dock.y - out, h: dock.h + out, ..dock })
    }

    /// That point, or the one in the Dock under it if it is on an icon that stands out of it.
    pub(in crate::bar) fn in_dock(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let (all, dock) = (self.dock_box(self.above()), self.shapes()[2]);
        if !self.is_dock() || !(x >= all.x && x < all.x + all.w && y >= all.y && y < all.y + all.h) {
            return (x, y);
        }
        (x.clamp(dock.x, dock.x + dock.w - 1.0), y.clamp(dock.y, dock.y + dock.h - 1.0))
    }

    /// The pointer is there, or gone: what is under it grows, unless something is in the hand or a panel is open.
    pub(in crate::bar) fn point_dock(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        if self.mac.as_ref().is_none_or(|mac| mac.swell.is_none()) {
            return Ok(());
        }
        let grows = self.chosen.dock_grows && (self.open.is_none() || self.pad.is_some()) && !self.carrying() && !lumbak_compose::light();
        let (dock, before) = (self.shapes()[2], self.stands_out());
        let on = at.map(|at| self.in_dock(at)).filter(|(x, y)| grows && *x >= dock.x && *x < dock.x + dock.w && *y >= dock.y && *y < dock.y + dock.h);
        // (On what came out of an icon that is that way since: it stays, or that would be over nothing.)
        if on.is_none() && grows && at.is_some() && self.peek.is_some() {
            return Ok(());
        }
        let along = on.map(|(x, y)| self.along_at(x, y) - self.run(dock).0);
        if let Some(swell) = self.mac.as_ref().and_then(|mac| mac.swell.as_ref()) {
            swell.point(along, core::much(self.chosen.dock_growth))?;
        }
        if self.stands_out() != before {
            self.take_pointer(&self.shapes());
        }
        Ok(())
    }

    /// Start, as an icon among the others: a light plate with its mark on it. Painted at the size it grows to too.
    pub(in crate::bar) fn dock_flag(&self, flag: &Surface, of: StartIcon, ink: Color) -> Result<()> {
        flag.paint(|dc| self.flag_at(dc, 1.0, of, ink))?;
        self.mac.as_ref().map_or(Ok(()), |mac| mac.flags[0].paint(|dc| self.flag_at(dc, BIG, of, ink)))
    }

    fn flag_at(&self, dc: &Context, times: f32, of: StartIcon, ink: Color) -> Result<()> {
        let (w, h) = self.pair((times * self.px(SLOT), times * self.px(DOCK)));
        let (side, sign) = (times * self.px(ICON), times * self.px(TILES));
        let (x, y) = (((w - side) / 2.0).round(), ((h - side) / 2.0).round());
        fill(dc, Shape { x, y, w: side, h: side, r: times * self.px(TILE) }, PLATE)?;
        let ink = if ink == WHITE { SIGN } else { ink };
        let (x, y) = (((w - sign) / 2.0).round(), ((h - sign) / 2.0).round());
        start::mark(of, x, y, sign, times * self.screen.scale).into_iter().try_for_each(|(at, tint)| fill(dc, at, if tint == WHITE { ink } else { tint }))
    }

    // ---- The menu bar

    /// The control centre's sign in that box: two toggles, one on and one off.
    pub(in crate::bar) fn control_sign(&self, dc: &Context, (x, y): (f32, f32), (w, h): (f32, f32)) -> Result<()> {
        let px = |v: f32| v * self.screen.scale;
        let (long, high, line, knob) = (px(14.0).round(), px(6.0).round(), px(1.2), px(3.4));
        let (x, top) = (x + ((w - long) / 2.0).round(), y + (h / 2.0).round() - high - px(1.0).round());
        for (n, right) in [true, false].into_iter().enumerate() {
            let at = Shape { x, y: top + n as f32 * (high + 2.0 * px(1.0).round()), w: long, h: high, r: high / 2.0 };
            lumbak_compose::ring(dc, at, WHITE, line)?;
            let side = (high - knob) / 2.0;
            fill(dc, Shape { x: if right { at.x + long - side - knob } else { at.x + side }, y: at.y + side, w: knob, h: knob, r: knob / 2.0 }, WHITE)?;
        }
        Ok(())
    }

    /// Where the magnifier is, beside the control centre's sign.
    pub(in crate::bar) fn seek_box(&self) -> Option<Shape> {
        let n = self.system.chars().rev().position(|c| c == SEEK).filter(|_| self.is_menu())?;
        let (status, one) = (self.shapes()[Part::Status as usize], self.px(self.sign_wide()));
        Some(Shape { x: status.x + self.before_tray() + self.signs_width() - one * (n + 1) as f32, w: one, ..status })
    }

    pub(in crate::bar) fn on_seek(&self, x: f32, y: f32) -> bool {
        self.seek_box().is_some_and(|at| x >= at.x && x < at.x + at.w && y >= at.y && y < at.y + at.h)
    }

    /// The pointer is on it, or not; and whether that is new. It has a light of its own among the signs.
    pub(in crate::bar) fn seek_lit(&mut self, on: bool) -> bool {
        self.mac.as_mut().is_some_and(|mac| std::mem::replace(&mut mac.glass_lit, on) != on)
    }

    pub(in crate::bar) fn seek_over(&self) -> Option<Shape> {
        self.seek_box().filter(|_| self.mac.as_ref().is_some_and(|mac| mac.glass_lit))
    }

    /// Whether that panel is in the corner of the screen, and not under what it is of: the control centre and the notifications.
    pub(in crate::bar) fn cornered(&self, panel: Panel) -> bool {
        self.is_menu() && matches!(panel, Panel::Quick | Panel::Month)
    }

    /// What the menu bar has where the apps are on another one.
    pub(in crate::bar) fn mark_menu(&self) -> Result<()> {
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
    pub(in crate::bar) fn name_front(&mut self, apps: &[Button], front: isize) -> Result<()> {
        let window = apps.iter().flat_map(|app| &app.windows).find(|window| window.hwnd == front);
        let front = window.map_or(0, |window| window.hwnd);
        let name = window.map_or_else(|| crate::say("Desktop", "Escritorio").to_string(), |window| wins::name(&window.app, Some(front)));
        let Some(mac) = self.mac.as_mut() else { return Ok(()) };
        let window = (std::mem::replace(&mut mac.front, front) != 0) == (front != 0);
        if mac.name == name && window && !mac.words.is_empty() {
            return Ok(());
        }
        mac.name = name;
        mac.names.swap(0, 1);
        let (high, beside, first) = (self.px(MENU), self.px(BESIDE), self.px(MARK + SIDE + AFTER));
        let Some(mac) = &self.mac else { return Ok(()) };
        let (names, most) = (&mac.names, self.px(LONGEST));
        // (The name, and the words of ours after it, are one picture.)
        let (mut words, mut x) = (vec![(Word::Mark, 0.0, first - beside)], 0.0);
        for word in &Word::all(front != 0)[1..] {
            let w = if *word == Word::App { self.face.measure(&mac.name)?.0.min(most) } else { mac.plain.measure(word.text())?.0 }.ceil();
            words.push((*word, first + x - beside, w + 2.0 * beside));
            x += w + 2.0 * beside;
        }
        names[0].resize((x - 2.0 * beside) as u32 + 1, high as u32)?;
        names[0].paint(|dc| words[1..].iter().try_for_each(|(word, at, _)| {
            let (ink, text) = if *word == Word::App { (&self.face, &mac.name[..]) } else { (&mac.plain, word.text()) };
            ink.draw(dc, text, at + beside - first, ((high - ink.measure(text)?.1) / 2.0).round(), if *word == Word::App { most } else { f32::MAX })
        }))?;
        names[1].leave()?;
        names[0].arrive()?;
        if let Some(mac) = &mut self.mac {
            mac.words = words;
        }
        self.lay()
    }

    /// Where the word of a menu is, from side to side of its part.
    pub(in crate::bar) fn word_box(&self, on: Hit) -> Option<Shape> {
        let (Hit::Word(word), Some(mac)) = (on, &self.mac) else { return None };
        let part = self.shapes()[Part::Apps as usize];
        mac.words.iter().find(|one| one.0 == word).map(|(_, x, w)| Shape { x: part.x + x, w: *w, ..part })
    }

    /// The word there.
    pub fn word_at(&self, x: f32, y: f32) -> Option<Word> {
        let part = self.shapes()[Part::Apps as usize];
        let mac = self.mac.as_ref().filter(|mac| mac.strip == Strip::Menu && y >= part.y && y < part.y + part.h)?;
        mac.words.iter().find(|(_, at, w)| x - part.x >= *at && x - part.x < at + w).map(|one| one.0)
    }

    /// The one whose menu is open; and the next to it, or the one before.
    pub fn word_open(&self) -> Option<Word> {
        self.mac.as_ref().and_then(|mac| mac.menu)
    }

    pub fn word_beside(&self, next: bool) -> Option<Word> {
        let (open, words) = (self.word_open()?, &self.mac.as_ref()?.words);
        let at = words.iter().position(|one| one.0 == open)?;
        words.get((at + if next { 1 } else { words.len() - 1 }) % words.len()).map(|one| one.0)
    }

    /// The word the light is under is that one: whether it was another.
    pub(in crate::bar) fn word_lit(&mut self, over: Option<Word>) -> bool {
        self.mac.as_mut().is_some_and(|mac| std::mem::replace(&mut mac.over, over) != over)
    }

    pub(in crate::bar) fn word_over(&self) -> Option<Shape> {
        self.mac.as_ref().and_then(|mac| mac.over).and_then(|word| self.word_box(Hit::Word(word)))
    }

    /// That one's menu is about to open: what the app in front is called, and its window.
    pub(in crate::bar) fn front_said(&mut self, word: Word) -> Option<(String, isize)> {
        self.word_lit(Some(word));
        let mac = self.mac.as_mut()?;
        mac.menu = Some(word);
        Some((mac.name.clone(), mac.front))
    }

    pub(in crate::bar) fn word_shut(&mut self) {
        self.mac.iter_mut().for_each(|mac| mac.menu = None);
    }
}

/// Of those bars, the first `on` says yes to that has the apps and Start: in this look a monitor has another, and first. (With none, the
/// first that has them.)
pub fn with_apps(bars: &[Bar], on: impl Fn(&Bar) -> bool) -> usize {
    let first = |on: &dyn Fn(&Bar) -> bool| bars.iter().position(|bar| !bar.is_menu() && on(bar));
    first(&on).or_else(|| first(&|_| true)).unwrap_or(0)
}

/// The pointer goes along that Dock slowly, fast, and out of it, twice: by messages to its own window, nothing of the real pointer's. What was
/// painted in each is said on stderr: once the icons are there, nothing.
pub fn pretend(dock: &Bar) {
    use std::time::Duration;
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_MOUSEMOVE};
    // (The middle of the monitor's side: how long the Dock is isn't known until its apps have come.)
    let (long, foot) = (dock.screen.long(), { let at = dock.screen.lay(dock.shapes()[2]); at.y + at.h / 2.0 });
    let at = |part: f32| dock.screen.turn(Shape { x: long * part, y: foot, w: 1.0, h: 1.0, r: 0.0 });
    let way: Vec<(f32, f32)> = (0..=300).map(|n| at(0.25 + n as f32 / 600.0)).map(|at| (at.x, at.y)).collect();
    let window = dock.screen.input().0 as isize;
    std::thread::spawn(move || {
        let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
        let send = |message, (x, y): (f32, f32)| unsafe { _ = PostMessageW(Some(HWND(window as _)), message, WPARAM(0), LPARAM((y as i32 as isize) << 16 | (x as i32 as isize & 0xFFFF))) };
        wait(3000); // the apps have come
        for (pace, what) in [(16, "slowly"), (4, "fast"), (16, "slowly"), (4, "fast")] {
            let before = lumbak_compose::PAINTS.load(std::sync::atomic::Ordering::Relaxed);
            for at in &way {
                send(WM_MOUSEMOVE, *at);
                wait(pace);
            }
            send(crate::WM_MOUSELEAVE, (0.0, 0.0));
            wait(1000);
            eprintln!("along the Dock, {what}: painted {}", lumbak_compose::PAINTS.load(std::sync::atomic::Ordering::Relaxed) - before);
        }
    });
}

#[cfg(test)]
pub(in crate::bar) mod tests {
    use super::seen::{Seen, looked_at};
    use super::*;
    use lumbak_compose::shaded;
    use lumbak_core::settings::Load;
    use lumbak_platform::icons::Icon;
    use lumbak_platform::wins::Win;

    const SIZE: (i32, i32) = (1440, 900);
    pub(in crate::bar) const NAMES: [&str; 9] = ["Browser", "Letters", "Notes", "Music", "Photos", "Terminal", "Drawing", "Maps", "Paper"];

    /// A made-up app's icon: a round plate from one colour to another, with something light on it.
    pub(in crate::bar) fn icon(side: u32, n: usize) -> Icon {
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
    pub(in crate::bar) fn made(chosen: &Settings, strip: Strip, scale: f32, light: bool) -> Result<Seen> {
        let size = ((SIZE.0 as f32 * scale) as i32, (SIZE.1 as f32 * scale) as i32);
        let mut t = Seen::on(core::dress(&Settings { look: Look::Macos, ..chosen.clone() }, strip), scale, size)?;
        t.painter.recolour(accent::follow(lumbak_core::accent::Accent::Own, true))?;
        t.wall.paint(|dc| {
            let (w, h) = (size.0 as f32, size.1 as f32);
            let of = |v: u32| Color { A: 255, R: (v >> 16) as u8, G: (v >> 8) as u8, B: v as u8 };
            let hues = if light { [0xBFE3F5, 0xF3E6D8, 0xF7C9A8, 0xE9F1F7] } else { [0x141B3C, 0x46306E, 0x9C3F63, 0x1D2C55] };
            shaded(dc, Shape { x: 0.0, y: 0.0, w, h, r: 0.0 }, &[(0.0, of(hues[0])), (0.55, of(hues[1])), (1.0, of(hues[2]))])?;
            fill(dc, Shape { x: -0.1 * w, y: 0.62 * h, w: 0.7 * w, h: 0.7 * w, r: 0.35 * w }, of(hues[3]))?;
            fill(dc, Shape { x: 0.55 * w, y: -0.35 * w, w: 0.5 * w, h: 0.5 * w, r: 0.25 * w }, Color { A: 90, ..of(hues[2]) })
        })?;
        iconed(&mut t.icons, scale);
        pinned(&(10..17).map(Seen::app).collect::<Vec<_>>());
        t.bar.show(&t.painter, &mut t.icons, &apps(), 2)?;
        Ok(t)
    }

    pub(in crate::bar) fn iconed(icons: &mut Icons, scale: f32) {
        for n in 0..NAMES.len() {
            for side in [ICON, BIG * ICON, 64.0, 72.0, 44.0, 32.0, 24.0, 22.0, 16.0] {
                let side = (side * scale).round() as u32;
                for dressed in [true, false] {
                    icons.have.insert((Seen::app(n + 10), side, dressed), Some(icon(side, n)));
                }
            }
        }
    }

    fn apps() -> Vec<Button> {
        let windows: [&[isize]; 9] = [&[1], &[], &[2, 3], &[4], &[], &[5], &[], &[6], &[]];
        windows.iter().enumerate().map(|(n, all)| Button { app: Seen::app(n + 10), windows: all.iter().map(|hwnd| Win { hwnd: *hwnd, title: NAMES[n].into(), app: Seen::app(n + 10), minimized: false }).collect(), recent: 0 }).collect()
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

    #[test]
    fn the_line_is_after_the_last_pinned_app_if_there_is_another() {
        pinned(&["a".into(), "b".into()]);
        let all = |apps: &[&str]| ruled(apps.iter().copied());
        assert_eq!((all(&["a", "B", "c"]), all(&["b", "c", "a", "d"]), all(&["a", "b"]), all(&["c"]), all(&[])), (Some(2), Some(3), None, None, None));
    }

    /// A folder among them, shut, under the pointer and open; and what the apps say of themselves, on icons at rest and on big ones.
    #[test]
    fn folders_and_badges_are_on_it() -> Result<()> {
        let mut t = made(&Settings::default(), Strip::Dock, 1.0, false)?;
        let folder = lumbak_core::folders::Folder { id: 7, name: "Made up".into(), sign: None, apps: [4, 5, 6].map(|n| Seen::app(n + 10)).into() };
        let all = apps();
        own_icons::seat(&all, std::slice::from_ref(&folder));
        let mut on: Vec<Button> = all[..4].to_vec();
        on.insert(2, Button { app: folder.key(), windows: all[5].windows.clone(), recent: 0 });
        t.bar.show(&t.painter, &mut t.icons, &on, 1)?;
        let says = |number: &str| lumbak_core::calls::Calls { badge: (!number.is_empty()).then(|| lumbak_core::calls::Badge { number: number.into(), picture: None }), progress: None };
        t.bar.wear(&t.painter, vec![says("3"), says(""), says(""), says("12"), says("99+")])?;
        looked_at(&t, "mac-folder")?;
        let dock = t.bar.screen.lay(t.bar.shapes()[2]);
        let y = dock.y + dock.h / 2.0;
        t.bar.point(Some((t.bar.middle(Hit::App(3)), y)))?;
        looked_at(&t, "mac-folder-grown")?;
        t.bar.folder_open(&t.engine, &t.painter, &mut t.icons, 2, &all)?;
        let at = t.bar.folder_at().expect("it opened");
        assert!(t.bar.stands_out() == 0.0 && at.y + at.h <= dock.y, "{at:?} over {dock:?}");
        assert!(t.bar.hit(t.bar.middle(Hit::App(2)), y) == Some(Hit::App(2)), "the same place closes it");
        looked_at(&t, "mac-folder-open")
    }

    /// What stands out of the Dock takes the pointer as what is in it does, only while it is out; and the pointer is over the same as at rest.
    #[test]
    fn an_icon_that_has_grown_is_there_for_the_pointer() -> Result<()> {
        for edge in [Edge::Bottom, Edge::Left, Edge::Right] {
            let mut t = made(&Settings { position: edge, ..Settings::default() }, Strip::Dock, 1.0, false)?;
            let dock = t.bar.screen.lay(t.bar.shapes()[2]);
            let along = t.bar.middle(Hit::App(3));
            let at = |up: f32| { let at = t.bar.screen.turn(Shape { x: along, y: dock.y - up, w: 1.0, h: 1.0, r: 0.0 }); (at.x, at.y) };
            let (on, over, far) = (at(-20.0), at(8.0), at(40.0));
            assert!(t.bar.hit(on.0, on.1) == Some(Hit::App(3)) && t.bar.hit(over.0, over.1).is_none(), "{edge:?}");
            t.bar.point(Some(on))?;
            assert!([on, over].iter().all(|at| t.bar.hit(at.0, at.1) == Some(Hit::App(3))) && t.bar.hit(far.0, far.1).is_none(), "{edge:?}");
            t.bar.point(Some(over))?;
            assert!(t.bar.stands_out() > 0.0);
            t.bar.point(None)?;
            assert!(t.bar.hit(over.0, over.1).is_none(), "{edge:?}");
            // Nor does it grow if the user doesn't want it to.
            let chosen = Settings { dock_grows: false, ..t.bar.chosen().clone() };
            t.bar.set(&chosen)?;
            t.bar.point(Some(on))?;
            assert_eq!(t.bar.stands_out(), 0.0);
        }
        Ok(())
    }

    /// The icons kept away come at the arrow's left, which stays where it is; and there each is found, and goes from one side to the other.
    #[test]
    fn those_kept_away_unfold_in_the_menu_bar() -> Result<()> {
        let mut t = made(&Settings::default(), Strip::Menu, 1.0, false)?;
        let on = |t: &Seen, what: Hit| { let at = t.bar.middle(what); t.bar.hit(at, 12.0) };
        let arrow = t.bar.middle(Hit::Arrow);
        assert_eq!(on(&t, Hit::Arrow), Some(Hit::Arrow));
        t.bar.spread_tray(&t.painter)?;
        assert_eq!(t.bar.middle(Hit::Arrow), arrow);
        for what in [Hit::Arrow, Hit::Tray(0), Hit::Tray(1), Hit::Tray(2), Hit::System] {
            assert_eq!(on(&t, what), Some(what));
        }
        assert!(t.bar.middle(Hit::Tray(1)) < t.bar.middle(Hit::Tray(2)) && t.bar.middle(Hit::Tray(2)) < arrow && arrow < t.bar.middle(Hit::Tray(0)));
        // The one on the bar, taken over the first of the others.
        let (from, to) = (t.bar.middle(Hit::Tray(0)), t.bar.middle(Hit::Tray(1)));
        assert!(t.bar.tray_down(from, 12.0));
        for x in [from - 10.0, to, to] {
            t.bar.tray_move(&t.painter, x, 12.0)?;
        }
        let stowed = t.bar.tray_up().and_then(|up| up.1).expect("it goes there");
        assert!(stowed.group == lumbak_core::drawer::Group::Drawer && stowed.key == "a");
        t.bar.spread_tray(&t.painter)?;
        assert_eq!((t.bar.middle(Hit::Arrow), t.bar.hit(to, 12.0) == Some(Hit::Tray(1))), (arrow, false));
        Ok(())
    }

    /// Each word has its menu under it, and from one the arrows go to the next; with the desktop in front there are others.
    #[test]
    fn the_words_have_menus() -> Result<()> {
        let mut t = made(&Settings::default(), Strip::Menu, 1.0, false)?;
        let all = apps();
        t.bar.show(&t.painter, &mut t.icons, &all, 4)?;
        let app = all.iter().find(|app| app.windows.iter().any(|w| w.hwnd == 4));
        let middle = |t: &Seen, word| { let at = t.bar.word_box(Hit::Word(word)).expect("it is there"); (at.x + at.w / 2.0, at.y + at.h / 2.0) };
        for word in Word::all(true) {
            let (x, y) = middle(&t, *word);
            assert_eq!(t.bar.word_at(x, y), Some(*word));
            t.bar.point(Some((x, y)))?;
            t.bar.word_menu(&t.engine, &t.painter, *word, app)?;
            let (at, on) = (t.bar.menu.as_ref().expect("it opened").at, t.bar.word_box(Hit::Word(*word)).expect("it is there"));
            assert!(at.y > on.y + on.h && (at.x - on.x).abs() < 9.0, "{word:?}: {at:?} under {on:?}");
            assert_eq!(t.bar.word_open(), Some(*word));
            looked_at(&t, &format!("words-{word:?}").to_lowercase())?;
        }
        assert_eq!((t.bar.word_beside(true), t.bar.word_beside(false)), (Some(Word::Mark), Some(Word::View)));
        t.bar.word_asks(&t.engine, &t.painter, lumbak_platform::power::Action::ShutDown)?;
        looked_at(&t, "words-ask")?;
        t.bar.menu_away()?;
        assert!(t.bar.word_open().is_none());
        t.bar.show(&t.painter, &mut t.icons, &all, 0)?;
        assert!(t.bar.word_box(Hit::Word(Word::File)).is_none() && t.bar.word_box(Hit::Word(Word::Go)).is_some());
        t.bar.word_menu(&t.engine, &t.painter, Word::Go, None)?;
        looked_at(&t, "words-go")
    }

    /// For somebody to look at.
    #[test]
    fn how_it_looks() -> Result<()> {
        looks(1.0, false)
    }

    #[test]
    fn how_it_looks_bigger() -> Result<()> {
        looks(1.5, false)
    }

    #[test]
    fn how_it_looks_over_something_light() -> Result<()> {
        looks(1.0, true)
    }

    fn looks(scale: f32, light: bool) -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        let all = Settings { widgets: vec![Widget::Load, Widget::Devices], load_values: vec![Load::Cpu, Load::Ram], ..Settings::default() };
        {
            let name = |what: &str| format!("mac-{what}-{}{}", (scale * 100.0) as u32, if light { "-light" } else { "" });
            let mut t = made(&all, Strip::Dock, scale, light)?;
            looked_at(&t, &name("dock"))?;
            let dock = t.bar.shapes()[2];
            t.bar.point(Some((dock.x + dock.w * 0.47, dock.y + dock.h / 2.0)))?;
            looked_at(&t, &name("dock-grown"))?;
            t.bar.point(None)?;
            // What is over it: a name, some windows, a menu, and a folder.
            t.bar.point(Some((t.bar.middle(Hit::App(3)), dock.y + dock.h / 2.0)))?;
            t.bar.peek(&t.engine, &t.painter, Some((Hit::App(3), "Music")), &[])?;
            looked_at(&t, &name("dock-name"))?;
            t.bar.peek(&t.engine, &t.painter, Some((Hit::App(3), "Music")), &[(4, "A made-up song - Music"), (5, "Another window")])?;
            looked_at(&t, &name("dock-peek"))?;
            t.bar.peek(&t.engine, &t.painter, None, &[])?;
            let music = apps()[3].clone();
            t.bar.menu(&t.engine, &t.painter, (t.bar.middle(Hit::App(3)), dock.y + dock.h / 2.0), Some(&menu::About { on: Hit::App(3), name: "Music", of: menu::Of::App(&music, true) }))?;
            let row = t.bar.acts()[1].1;
            t.bar.point(Some((row.x + 30.0, row.y + 10.0)))?;
            looked_at(&t, &name("dock-menu"))?;
            t.bar.menu_away()?;
            t.bar.point(None)?;
            t.bar.begin(&t.painter, &Seen::app(11))?;
            looked_at(&t, &name("dock-hop"))?;
            t.bar.look(lumbak_compose::Look::Liquid)?;
            looked_at(&t, &name("dock-liquid"))?;
            drop(t); // (one engine at a time in a thread)
            let mut t = made(&all, Strip::Menu, scale, light)?;
            looked_at(&t, &name("menu"))?;
            t.bar.busy(&t.painter, &crate::feeds::load::Loads::made_up(|_| {}).history, &[])?;
            t.bar.devices(&t.painter, &crate::feeds::devices::made_up())?;
            let track = lumbak_core::pill::Track { title: "A made-up song".into(), artist: "Nobody".into(), app: Seen::app(13), playing: true };
            t.bar.say(&Face::Media(track), &mut t.icons, None)?;
            looked_at(&t, &name("menu-full"))?;
            t.bar.spread_tray(&t.painter)?;
            looked_at(&t, &name("menu-tray"))?;
            t.bar.spread_tray(&t.painter)?;
            t.bar.menu(&t.engine, &t.painter, (700.0 * scale, 12.0 * scale), None)?;
            looked_at(&t, &name("menu-menu"))?;
            t.bar.menu_away()?;
            t.bar.say(&Face::Volume(lumbak_core::pill::Volume { level: 40, muted: false }), &mut t.icons, None)?;
            let note = lumbak_core::pill::Notification { id: 1, title: "Somebody".into(), text: "Shall we meet at five, by the door?".into(), sender: Seen::app(11), call: false, code: None };
            t.bar.notice(&t.painter, Some(&notice::Notice { note: &note, name: "Letters", extra: None, more: 0, until: None }), &mut t.icons)?;
            t.bar.say(&Face::Idle(lumbak_core::pill::Greeting::Morning), &mut t.icons, None)?;
            looked_at(&t, &name("notice"))?;
            // (The next one has the pointer on it, and its cross.)
            let next = lumbak_core::pill::Notification { id: 2, title: "Another with a title so long that it has no room beside when it came".into(), text: "Yes".into(), ..note };
            let on = t.bar.pill_middle();
            t.bar.point(Some(on))?;
            t.bar.notice(&t.painter, Some(&notice::Notice { note: &next, name: "Letters", extra: None, more: 2, until: None }), &mut t.icons)?;
            looked_at(&t, &name("notice-over"))?;
            t.bar.point(None)?;
            t.bar.notice(&t.painter, None, &mut t.icons)?;
            t.bar.history(&t.painter, &crate::feeds::load::Loads::made_up(|_| {}).history)?;
            let song = lumbak_core::pill::Track { title: "A made-up song".into(), artist: "Nobody".into(), app: Seen::app(13), playing: true };
            for (panel, what) in [(Panel::Widget(Widget::Load), "load"), (Panel::Quick, "quick"), (Panel::Month, "month"), (Panel::Home, "home")] {
                told(&mut t)?;
                t.bar.song(&t.painter, Some(&song), None, &mut t.icons)?;
                t.bar.open(Some(panel))?;
                looked_at(&t, &name(what))?;
            }
        }
        Ok(())
    }
}
