//! The settings of the bar itself: a window of their own, as an app's, over the blur of what is behind.
//! Down its left side the pages' names in groups, and at their right the page chosen: pictures and rows
//! of things to choose. (What the PC does is the quick settings' business, not this one's.)
//!
//! What is offered but not built yet says so ("Soon") and can't be clicked: nothing here pretends.
//!
//! A page is laid out from the settings as they are: a [`Plan`], which costs some measuring and no paint. Each
//! thing that can be clicked carries the settings there would be after the click, so there is nothing else
//! to decide when it comes: the loop takes them, saves them and gives them to the bars.
//!
//! Nothing changes in a cut. What shows a choice (the plate under the word chosen, a switch's colour and
//! its knob, how full a slider is) is a [`Plate`] the compositor moves, so choosing paints nothing; where the
//! words themselves change (a row that no longer has a say goes dim) the page comes through itself. The page
//! turned to comes in as the other leaves; opening, minimising and closing are Windows' own. (The widgets' cards, which
//! fold, are each a plate with pictures of its own: see `widgets`.)
//!
//! What a page holds is in `pages`, but for those that are long: what the icons look like (`icons`, with `colour` to pick one), what is added to
//! the bar (`widgets`), what lumbak uses (`usage`), the list of the languages (`languages`) and the updater's card (`updates`). It is laid out
//! with `plan`, `rows` and `pictures`; `leaf` and `body` paint it and move it; `hear` is the pointer and the keys, `asked` what the cards
//! ask for. The welcome tour, a window of its own made of the same pieces, is in `welcome`; the film for who comes from the old lumbak, in
//! `moved`; and what is new in a version, in `latest`.
//!
//! Over the pages' names there is a box to look for any of what they have (`seek`).
use super::*;
use crate::program::admin::Stand;
use crate::{Event, TRIAL, WM_MOUSELEAVE, carry};
use lumbak_compose::{Context, Roll, View, Window, flag};
use lumbak_core::files;
use lumbak_core::icon_look::{self, IconLook};
use lumbak_core::own_icons as own;
use lumbak_core::settings::{self, AltTab, AltTabBehind, AltTabSize, Hours, Language, Settings, StartIcon, StartMenu, StartPlace, StartSide, Widget, WinTab};
use lumbak_platform::{clipboard, keys};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetCapture, GetKeyState, ReleaseCapture, SetCapture, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::*;

mod asked;
mod board;
mod body;
mod colour;
mod desks;
mod dial;
mod hear;
mod hint;
mod icons;
pub(super) mod languages;
pub mod latest;
mod leaf;
mod macos;
mod monitors;
pub mod moved;
mod pages;
mod pictures;
mod plan;
mod rows;
pub(super) mod seek;
mod side;
mod tour;
mod updates;
mod usage;
pub(super) mod welcome;
pub(super) mod widgets;
use asked::Line;
use board::{Grip, Put};
use body::{Body, Page, paper, pens};
use colour::{Picker, Track};
use dial::Dial;
use hear::{CLOSE, ESC, Held, Place, heard, hold, lost, posted, release, shifted};
use icons::{Faces, Hue, Part, Swatch, Whose};
pub(super) use leaf::edge_knob;
use leaf::{Leaf, Light};
use lumbak_core::ai::Ai;
use pages::{switch, with, words};
pub use pictures::{edges, looks};
use pictures::blocks;
use plan::{Act, Dot, Emblem, Moving, Pen, Plan, inside};
pub(super) use rows::knob;
use rows::{Control, Row};
use side::{Entry, Tab, entries, entry, item, line, names, sign_of_new};
use std::sync::{Mutex, PoisonError};
use usage::Usage;
use widgets::{Doing, Of};

const SIZE: (f32, f32) = (880.0, 620.0);
/// How high it is in the trial of the icons: all of their page is seen.
const TALL: f32 = 1010.0;
const SIDE: f32 = 220.0;
const EDGE: f32 = 28.0;
const ROW: f32 = 62.0;
/// The page's name and what it is about: they stay while what is under them rolls.
const HEAD: f32 = 90.0;
/// How softly a page ends where there is more of it.
const SOFT: f32 = 28.0;
/// A look's card: how high its picture is, and the card.
const CARD: (f32, f32) = (84.0, 128.0);
/// One of the two buttons at the top right corner, and from them to the window's edges.
const TOP: (f32, f32) = (38.0, 32.0);
const CORNER: f32 = 14.0;
/// The colour a pick starts from when there is none yet: none of those offered.
const FIRST: icon_look::Rgb = [255, 92, 138];
const KNOB: f32 = 18.0;
/// How much is seen of what has no say.
const ASLEEP: f32 = 0.35;
/// Darker than a pill's glass: there is a lot to read on it.
const PANE: Color = Color { A: 190, R: 18, G: 20, B: 28 };
const RAISED: Color = Color { A: 17, ..WHITE };
const DARK: Color = Color { A: 215, R: 14, G: 16, B: 24 };

/// What the loop is told after something happened in the window.
pub enum Said {
    Nothing,
    /// The settings are these now, for every bar; and whether to write them down (a slider that is still
    /// held will say so when it is let go).
    Chosen(Settings, bool),
    /// A page of the web, for the user's browser.
    Page(&'static str),
    /// What was asked for in the film for who comes from the old lumbak.
    Scene(moved::Ask),
    /// The settings, in place of the tour that asks.
    Settings,
    /// That page of them, in place of the window with what is new.
    Look(usize),
    /// And that window.
    Latest,
    /// The themes of the status panel, in it.
    Themes,
    /// That icon of the tray goes there; and whether to write it down (while it is in the hand it isn't yet).
    Tray(String, crate::acts::signs::Goes, bool),
    /// The configuration is to go out to a file, or to come from one.
    Carry(carry::Ask),
    Close,
}

/// The settings window, while it is open. Dropped, nothing of it is left.
pub struct Sheet {
    /// The page shown.
    tab: usize,
    /// What is looked for among all of them.
    seek: seek::Seek,
    /// Where a result led, lit for a moment.
    lit: Option<Plate>,
    held: Option<Held>,
    /// What of a board the button went down on.
    grip: Option<Grip>,
    /// Where the pointer is, and what the light is on (the pointer's or the keys' choice).
    pointer: Option<(f32, f32)>,
    hot: Option<Place>,
    /// The app chosen among the icons; and those icons, while their page shows.
    picked: Option<String>,
    faces: Option<Faces>,
    /// The card a colour is picked on, while it is out.
    picker: Option<Picker>,
    /// What the thing under the pointer is for.
    hint: hint::Hints,
    /// The list of the languages, while it is out.
    list: Option<languages::List>,
    /// What is being done among the widgets' cards.
    doing: Doing,
    body: Body,
    /// What is leaving, until it has gone ([`Sheet::tidy`]).
    gone: Vec<Box<dyn Any>>,
    window: Window,
}

/// The window's name, for its button and Alt+Tab.
fn title() -> &'static str {
    crate::say("lumbak settings", "Ajustes de lumbak")
}

/// That window of ours comes to the front (`Sheet::show`).
fn front(h: HWND) {
    unsafe {
        if TRIAL.load(Relaxed) {
            _ = ShowWindow(h, SW_SHOWNOACTIVATE);
            return;
        }
        _ = ShowWindow(h, if IsIconic(h).as_bool() { SW_RESTORE } else { SW_SHOW });
        _ = SetForegroundWindow(h);
        if GetForegroundWindow() != h {
            keys::insist(h);
        }
    }
}

impl Sheet {
    /// How many pages there are.
    pub const PAGES: usize = 13;
    /// Where among them the icons' is, the tray's, the widgets', and the AI accounts'.
    pub const ICONS: usize = 2;
    pub const NOTICES: usize = 4;
    pub const TRAY: usize = 6;
    pub const WIDGETS: usize = 7;
    pub const ACCOUNTS: usize = 10;
    /// And the one with the language.
    pub const SYSTEM: usize = 11;
    /// After all of them, what the search found.
    const FOUND: usize = Self::PAGES;

    /// `open` is the window from now on: made on page `tab` in the middle of `monitor`, if it wasn't there. And
    /// it comes to the front.
    pub fn open(open: &mut Option<Sheet>, engine: &Engine, painter: &Painter, chosen: &Settings, monitor: RECT, tab: usize) -> Result<()> {
        if open.is_none() {
            carry::fresh();
            crate::acts::bar_pins::fresh();
            let window = Window::new(engine, Some(heard), title(), monitor, PANE)?;
            let mut doing = Doing::new();
            doing.begin(tab, chosen);
            let body = Body::new(painter, &window, (tab, None, &doing), chosen)?;
            let mut sheet = Sheet { tab, seek: seek::Seek::default(), lit: None, held: None, grip: None, pointer: None, hot: None, picked: None, faces: None, picker: None, hint: Default::default(), list: None, doing, body, gone: Vec::new(), window };
            sheet.dress(painter)?;
            *open = Some(sheet);
        }
        open.iter().for_each(Sheet::show);
        Ok(())
    }

    /// That page, as a click on its name.
    pub fn look(&mut self, painter: &Painter, chosen: &Settings, tab: usize) -> Result<()> {
        if tab == self.tab { Ok(()) } else { self.turn(painter, chosen, tab) }
    }

    /// To what the Start menu found of ours, in sight and lit; or to its page, if it isn't in it any more.
    pub fn lead(&mut self, painter: &Painter, chosen: &Settings, to: &seek::Found) -> Result<()> {
        self.sought()?;
        let body = &self.body;
        match to.among(seek::all(&body.texts, body.scale, body.size.0 - body.px(SIDE), chosen)?) {
            Some(to) => self.reach(painter, chosen, &to),
            None => self.look(painter, chosen, to.tab()),
        }
    }

    /// To the front, with the keyboard, also when it was minimised. (A trial leaves the keyboard where it is.)
    fn show(&self) {
        front(self.window.hwnd());
    }

    /// It fades away. (Keep it until it has gone.)
    pub fn leave(&self) {
        self.window.leave();
    }

    pub fn is(&self, h: HWND) -> bool {
        self.window.hwnd() == h
    }

    pub fn hwnd(&self) -> HWND {
        self.window.hwnd()
    }

    /// The page to come back to.
    pub fn page(&self) -> usize {
        if self.tab == Self::FOUND { self.seek.before } else { self.tab }
    }

    /// All of it painted anew: its monitor has another scale, or Windows took the painting device away.
    pub fn renew(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        self.drop_grip();
        (self.held, self.hot, self.picker, self.list, self.hint) = (None, None, None, None, Default::default());
        self.gone.clear();
        self.body = Body::new(painter, &self.window, (self.tab, self.picked.as_deref(), &self.doing), chosen)?;
        self.lit = None;
        self.say_sought()?;
        self.dress(painter)
    }

    /// The look goes to macOS' or comes from it: the window is as the other's, and one fades into the other.
    fn recast(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        self.put_list_away()?;
        self.drop_grip();
        (self.held, self.picker, self.hint, self.lit) = (None, None, Default::default(), None);
        let new = Body::new(painter, &self.window, (self.tab, self.picked.as_deref(), &self.doing), chosen)?;
        let old = std::mem::replace(&mut self.body, new);
        // (As slowly as the other comes: between the two the window is never empty.)
        for part in old.parts() {
            lumbak_compose::leave_in(part.visual(), 260)?;
        }
        old.thumb.fade(0.0)?;
        for part in self.body.parts() {
            part.enter(0.0, 0.0)?;
        }
        self.body.page.roll.put(old.page.roll.to().min(self.body.page.most))?;
        self.body.show_thumb()?;
        self.bin(old);
        self.say_sought()?;
        self.dress(painter)?;
        self.hot = self.pointer.and_then(|(x, y)| self.body.at(x, y));
        self.light()
    }

    /// The Icons page has its icons as they are now, if that is the page. (With another, none is kept.)
    fn dress(&mut self, painter: &Painter) -> Result<()> {
        let quick = self.sliding();
        let Body { page: Page { leaf, .. }, texts, .. } = &mut self.body;
        let Some(places) = &leaf.icons else {
            self.faces = None;
            return Ok(());
        };
        if let Some(old) = self.faces.get_or_insert_with(Faces::new).show(painter, places, &mut leaf.faces, &texts[Pen::Face as usize], &leaf.back, quick)? {
            self.bin(old);
        }
        Ok(())
    }

    /// Icons that page asked for came.
    pub fn icons_came(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        // (All of it told anew: a picture may have turned out to be gone.)
        if self.faces.as_mut().is_some_and(Faces::came) || entries().get(self.tab).is_some_and(|entry| entry.tab == Tab::Style) { self.tell(painter, chosen) } else { Ok(()) }
    }

    /// The Icons page, with that app chosen in it and what can be done with it in sight.
    pub fn pick(&mut self, painter: &Painter, chosen: &Settings, app: &str) -> Result<()> {
        self.put_away(painter, chosen)?;
        self.picked = Some(app.to_string());
        if self.tab == Self::ICONS { self.tell(painter, chosen)? } else { self.turn(painter, chosen, Self::ICONS)? }
        let one = self.body.page.leaf.icons.as_ref().map(|places| places.one);
        one.map_or(Ok(()), |one| self.bring_in_sight(one))
    }

    /// The page rolls as little as it takes to have what goes from `top` to `end` in sight; its top, if it is too long.
    fn bring_in_sight(&mut self, (top, end): (f32, f32)) -> Result<()> {
        let (was, high) = (self.body.page.roll.to(), self.body.size.1 - self.body.px(HEAD + EDGE));
        self.body.roll(was.clamp((end - high).min(top), top))?;
        if self.body.page.roll.to() != was {
            self.point(self.pointer)?;
        }
        Ok(())
    }

    /// Whether that timer is the Performance page's.
    pub fn ticks(&self, timer: usize) -> bool {
        self.body.page.leaf.usage.as_ref().is_some_and(|usage| usage.ticks(timer))
    }

    /// It fired: the page tells what is used now.
    pub fn tick(&mut self, painter: &Painter) -> Result<()> {
        let body = &mut self.body;
        let leaf = &mut body.page.leaf;
        if let Some(usage) = &mut leaf.usage
            && let Some(old) = usage.tick(painter, &body.texts, body.scale, &leaf.back)?
        {
            self.bin(old);
        }
        Ok(())
    }

    /// That page looks at what is used only while it can be seen. Asked at every turn of the loop.
    pub fn watch(&mut self) {
        if let Some(usage) = &mut self.body.page.leaf.usage {
            usage.seen(self.window.hwnd());
        }
    }

    /// Drop what has gone. The loop calls it when `TIDY` fires.
    pub fn tidy(&mut self) {
        self.gone.clear();
    }

    fn bin(&mut self, thing: impl Any) {
        self.gone.push(Box::new(thing));
        tidy_soon();
    }

    /// The settings are these now: what shows a choice goes to its place. If the words are others (a row
    /// that has a say again, or no longer), the page comes through itself.
    pub fn tell(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        self.doing.settle(chosen);
        if self.body.mac != (chosen.look == settings::Look::Macos) {
            return self.recast(painter, chosen);
        }
        self.body.waits.show(if crate::program::update::waits().is_some() { 1.0 } else { 0.0 }, 260)?;
        let (held, high_box) = (self.sliding(), |body: &Body| body.page.leaf.widgets.iter().find_map(|card| card.place(widgets::BOX)));
        let was = high_box(&self.body).map(|(top, end)| end - top);
        let body = &mut self.body;
        let mut plan = Plan { picked: self.picked.clone(), doing: Some(&self.doing), free: self.picker.as_ref().map(|picker| picker.of), ..Plan::new(&body.texts, body.scale) };
        let high = body.size.1 - (HEAD * body.scale).round();
        let end = plan.page(entry(self.tab).tab, chosen, body.size.0 - (SIDE * body.scale).round())?.max(high);
        // (Other apps in the same places.)
        if !icons::Places::same(body.page.leaf.icons.as_ref(), plan.icons.as_ref()) {
            self.faces.iter_mut().for_each(Faces::moved);
        }
        let pointed = self.held.is_none() && self.pointer.is_some_and(|(x, y)| self.hot.is_some() && body.at(x, y) == self.hot);
        let leaf = &mut body.page.leaf;
        // (The head lit may have another number after this: a card over it folds.)
        let lit = if let Some(Place::Page(n)) = self.hot { leaf.spots.get(n).map(|s| s.1.clone()).filter(|act| matches!(act, Act::Fold(_))) } else { None };
        let (paper, out) = (paper(&plan, end), |leaf: &Leaf| leaf.cards.iter().any(icons::Card::is_out));
        let was_out = out(leaf);
        let gone = leaf.tell(painter, plan, paper, held)?;
        // (An app's own look has just come out: it is to be seen.)
        let one = leaf.icons.as_ref().map(|places| places.rows).filter(|_| out(leaf) && !was_out);
        if let Some(lit) = lit {
            self.hot = leaf.spots.iter().position(|(_, act)| *act == lit).map(Place::Page);
        }
        // (It may be longer or shorter now.)
        if std::mem::replace(&mut body.page.most, end - high) != end - high {
            body.roll(body.page.roll.to())?;
        }
        body.fades()?;
        // (Under a pointer that rests there may be another thing now, or none.)
        if let (true, Some((x, y))) = (pointed, self.pointer) {
            self.hot = body.at(x, y);
        }
        if !gone.is_empty() {
            self.bin(gone);
        }
        self.dress(painter)?;
        // (And so is a box that has grown by itself: what it waited to know has come.)
        let one = one.or(high_box(&self.body).filter(|(top, end)| was.is_some_and(|was| end - top > was)));
        if let Some(one) = one {
            self.bring_in_sight(one)?;
        }
        self.hint(painter)?;
        self.light()
    }

    /// Another page: it comes from the side its name is on, and the one there leaves the other way.
    fn turn(&mut self, painter: &Painter, chosen: &Settings, tab: usize) -> Result<()> {
        if tab == self.tab {
            return Ok(());
        }
        let way = self.body.px(if tab > self.tab { 22.0 } else { -22.0 });
        self.doing.begin(tab, chosen);
        self.bring(painter, chosen, tab, way)?;
        let body = &self.body;
        let seen = tab != Self::FOUND;
        if seen {
            body.marks[0].go(item(tab, body.scale, body.mac))?;
            body.marks[1].go(line(tab, body.scale, body.mac))?;
        }
        if seen != (self.tab != Self::FOUND) {
            body.marks.iter().try_for_each(|mark| mark.fade(seen as u8 as f32))?;
        }
        body.show_thumb()?;
        self.tab = tab;
        if seen { self.sought()? }
        Ok(())
    }

    /// Page `tab`, made now, comes in over its last `way` px as the one there leaves the other way.
    fn bring(&mut self, painter: &Painter, chosen: &Settings, tab: usize, way: f32) -> Result<()> {
        self.put_list_away()?;
        if let Some(picker) = self.picker.take() {
            picker.leave()?;
            self.bin(picker);
        }
        let body = &mut self.body;
        let new = Page::new(painter, &self.window, &body.view, &body.texts, (body.scale, body.size), (tab, self.picked.as_deref(), &self.doing), chosen)?;
        for part in [&new.head, &new.leaf.back] {
            part.enter(0.0, way)?;
        }
        let old = std::mem::replace(&mut body.page, new);
        body.fades()?;
        for part in [&old.head, &old.leaf.back] {
            part.exit(0.0, -way)?;
        }
        self.bin(old);
        self.hint(painter)?;
        self.dress(painter)
    }

    /// The language is another: all that has words comes in again as a page turned to does, but in its place, and
    /// the page rolled as it was.
    pub fn reword(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        unsafe { _ = SetWindowTextW(self.window.hwnd(), &windows::core::HSTRING::from(title())) };
        let body = &mut self.body;
        let new = names(painter, &body.texts, (body.scale, body.mac), &body.side)?;
        new.enter(0.0, 0.0)?;
        let (old, down) = (std::mem::replace(&mut body.names, new), body.page.roll.to());
        old.leave()?;
        self.bin(old);
        self.bring(painter, chosen, self.tab, 0.0)?;
        self.body.page.roll.put(down.min(self.body.page.most))?;
        self.say_sought()?;
        self.light()
    }
}

#[cfg(test)]
mod tests;
