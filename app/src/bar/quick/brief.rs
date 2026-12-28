//! What a wide tile says under its name: something that is of use at a glance, as much as there is room for. A tile says it in several
//! ways, the longest first, and the first one that fits is written: alone in its row it has the whole width, beside another half.
//! Nothing is read for this: it is what is known already, or what the panel's readers bring while it is open.
use super::*;

mod desk;
mod links;
mod switches;
pub(in crate::bar) mod widgets;

/// What the widgets' tiles say, as their readers last told.
#[derive(Default)]
pub struct Briefs {
    told: [Vec<String>; 3],
    /// One of them says something else than what is painted.
    due: bool,
}

impl Briefs {
    fn place(tile: Tile) -> Option<usize> {
        [Tile::Load, Tile::Ai, Tile::Devices].iter().position(|one| *one == tile)
    }

    /// That tile says this from now on.
    fn tell(&mut self, tile: Tile, says: Vec<String>) {
        if let Some(n) = Self::place(tile).filter(|n| self.told[*n] != says) {
            self.told[n] = says;
            self.due = true;
        }
    }

    fn of(&self, tile: Tile) -> Vec<String> {
        Self::place(tile).map(|n| self.told[n].clone()).unwrap_or_default()
    }
}

impl Bar {
    /// The tile of a widget says this from now on, by who tells that widget; nothing, if it isn't known yet: it is left as it was.
    pub(in crate::bar) fn brief_told(&mut self, tile: Tile, says: Vec<String>) {
        if !says.is_empty() {
            self.quick.briefs.tell(tile, says);
        }
    }

    /// A wide tile has something else to say, once: the panel is to be told again.
    pub fn brief_due(&mut self) -> bool {
        std::mem::take(&mut self.quick.briefs.due) && self.open == Some(Panel::Quick) && self.quick.view.is_none() && self.chosen.quick_wide.iter().any(|tile| tile.widget().is_some())
    }

    /// What that tile says under its name, the longest first; `plain` is how it is and no more ("On", the network's name).
    pub(super) fn brief(&self, tile: Tile, q: &Quick, plain: String) -> Vec<String> {
        let mut says = match tile {
            Tile::Load | Tile::Ai | Tile::Devices => self.quick.briefs.of(tile),
            Tile::Mail | Tile::Notes | Tile::Agenda | Tile::Vault | Tile::Calc | Tile::Settings | Tile::Theme | Tile::Keys => desk::says(self, tile),
            Tile::Network | Tile::Bluetooth | Tile::Sound | Tile::Power => links::says(tile, q),
            _ => switches::says(tile, q),
        };
        says.push(plain);
        says.retain(|one| !one.is_empty());
        says
    }
}
