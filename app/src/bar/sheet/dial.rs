//! What a slider drives.
use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Dial {
    Corners,
    /// How much of the bar's colour covers what is behind.
    Ground,
    /// How blurred what is behind is.
    Blur,
    /// How much the Dock's icons grow under the pointer.
    Grow,
    /// How many columns the Start menu of blocks has.
    Wide,
    /// Of the icons' look, or of the one an app has of its own.
    Icons(Whose, Part),
}

impl Dial {
    /// The least, the most, and how far a key takes it.
    pub(super) fn range(self) -> (u8, u8, u8) {
        match self {
            Dial::Corners => (0, 20, 1),
            Dial::Ground | Dial::Blur => (0, 100, 5),
            Dial::Grow => (lumbak_core::mac::LEAST, 100, 5),
            Dial::Wide => (lumbak_core::blocks::LEAST as u8, super::start::WIDEST.load(Relaxed), 1),
            Dial::Icons(_, part) => part.range(),
        }
    }

    /// Whose look it is about.
    pub(super) fn whose(self) -> Whose {
        if let Dial::Icons(whose, _) = self { whose } else { Whose::All }
    }

    /// (For an app's own look, of settings with that one in place of the look of all: [`Sheet::seen`].)
    pub(super) fn of(self, chosen: &Settings) -> u8 {
        match self {
            Dial::Corners => chosen.corners,
            Dial::Ground => chosen.bar_tint_strength,
            Dial::Blur => chosen.bar_blur,
            Dial::Grow => chosen.dock_growth,
            // (It may have been made on a wider monitor.)
            Dial::Wide => (chosen.start_blocks.columns as u8).min(self.range().1),
            Dial::Icons(_, part) => part.of(chosen.icon_look),
        }
    }

    /// The settings with that value, and whether to write them down; nothing, if it is the one they have.
    pub(super) fn to(self, value: u8, chosen: &Settings, last: bool) -> Said {
        if value == self.of(chosen) {
            return Said::Nothing;
        }
        let mut to = chosen.clone();
        match self {
            Dial::Corners => to.corners = value,
            Dial::Ground => to.bar_tint_strength = value,
            Dial::Blur => to.bar_blur = value,
            Dial::Grow => to.dock_growth = value,
            Dial::Wide => to.start_blocks.columns = value.into(),
            Dial::Icons(_, part) => *part.at(&mut to.icon_look) = value,
        }
        Said::Chosen(to, last)
    }

    pub(super) fn said(self, value: u8) -> String {
        if matches!(self, Dial::Corners | Dial::Wide | Dial::Icons(_, Part::Width)) { value.to_string() } else { format!("{value} %") }
    }
}
