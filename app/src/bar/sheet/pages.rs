//! What each page of the settings holds: a file for each, or for two that are short. Here, what they are made of: the rows that are written
//! over and over, in a line each, and the parts one under another.
use super::*;

mod bar;
mod clock;
mod glass;
mod notices;
mod performance;
mod start;
mod style;
mod switcher;
mod system;
pub(super) mod tray;

/// Where something is laid: its left, its top and its width.
pub(super) type At = (f32, f32, f32);

/// The settings there would be with that changed.
pub(super) fn with(chosen: &Settings, change: impl FnOnce(&mut Settings)) -> Settings {
    let mut to = chosen.clone();
    change(&mut to);
    to
}

/// A row with a switch: of that option.
pub(super) fn switch<'a>(chosen: &Settings, of: fn(&mut Settings) -> &mut bool, name: &'a str, about: &'a str, awake: bool) -> Row<'a> {
    let mut to = chosen.clone();
    let is = of(&mut to);
    let on = *is;
    *is = !on;
    (name, about, Control::Switch(on, Some(to)), awake)
}

/// The words to choose one of, for that option: each with what it is then.
pub(super) fn words<'a, T: Clone + PartialEq>(chosen: &Settings, of: fn(&mut Settings) -> &mut T, all: &[(&'a str, T)]) -> Vec<(&'a str, Settings, bool)> {
    let one = |(name, what): &(&'a str, T)| {
        let mut to = chosen.clone();
        let now = *of(&mut to) == *what;
        *of(&mut to) = what.clone();
        (*name, to, now)
    };
    all.iter().map(one).collect()
}

impl Plan<'_> {
    /// What page `tab` holds, `wide` across, as the settings are. Where it ends.
    pub(super) fn page(&mut self, tab: Tab, chosen: &Settings, wide: f32) -> Result<f32> {
        let edge = self.px(EDGE);
        let (x, y, inner) = (edge, self.px(4.0), wide - 2.0 * edge);
        // (macOS' has a Dock and a menu bar, each with its parts and where they are.)
        self.mac = chosen.look == settings::Look::Macos;
        self.row = self.px(if self.mac { macos::ROW } else { ROW });
        let at = (x, y, inner);
        let end = match tab {
            Tab::Style => self.style_page(at, chosen),
            Tab::Look => self.glass_page(at, chosen),
            Tab::Icons => self.icons(x, y, inner, chosen, &own_icons::there()),
            Tab::Content => self.bar_page(at, chosen),
            Tab::Notices => self.notices_page(at, chosen),
            Tab::Clock => self.clock_page(at, chosen),
            Tab::Tray => self.tray_page(at, chosen),
            Tab::Widgets => self.widgets(x, y, inner, chosen),
            Tab::Accounts => self.accounts(x, y, inner, chosen),
            Tab::Start => self.start_page(at, chosen),
            Tab::Switcher => self.switcher_page(at, chosen),
            Tab::System => self.system_page(at, chosen),
            Tab::Performance => self.performance_page(at, chosen),
            Tab::Found => self.results(x, y, inner),
        }?;
        Ok(end + edge)
    }

    /// From where a part of a page ends to the next one.
    pub(super) fn between(&self) -> f32 {
        self.px(26.0)
    }

    /// The name of a part of a page, with its sign, from `top`. Where what it names starts.
    pub(super) fn part(&mut self, sign: &str, name: &str, x: f32, top: f32) -> Result<f32> {
        let mid = top + self.px(11.0);
        self.section.clear();
        self.name(name, "", top, top + self.px(34.0));
        self.section = name.into();
        self.word(Pen::Glyph, sign, x + self.px(4.0), mid, f32::MAX)?;
        self.word(Pen::Face, name, x + self.px(32.0), mid, f32::MAX)?;
        Ok(top + self.px(34.0))
    }

    /// A part of a page: its name, and its rows. Where it ends.
    fn group(&mut self, sign: &str, name: &str, (x, top, w): At, rows: &[Row]) -> Result<f32> {
        let top = self.part(sign, name, x, top)?;
        self.rows(x, top, w, rows)
    }

    /// A line under what ends at `end`, about all of it. Where it ends.
    pub(super) fn note(&mut self, said: &str, x: f32, end: f32, room: f32) -> Result<f32> {
        self.word(Pen::Dim, said, x, end + self.px(22.0), room)?;
        Ok(end + self.px(32.0))
    }

    /// Rows on a card of their own, which wake or go to sleep and have nothing else of the page painted. Where it ends.
    fn rows_apart(&mut self, (x, y, w): At, rows: &[Row]) -> Result<f32> {
        let mut card = Plan { row: self.row, mac: self.mac, ..Plan::new(self.texts, self.scale) };
        let high = card.lines(0.0, 0.0, w, rows, false)?;
        Ok(self.card_of(x, y, w, (card, high), None))
    }
}
