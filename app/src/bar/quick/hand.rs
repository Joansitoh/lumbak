//! What the pointer holds and drags in the quick settings: a slider, a tile in the edit mode, and the wheel over the pages.
use super::*;

/// A slider with the button down on it.
#[derive(Clone, Copy)]
pub(super) struct Held {
    pub(super) spot: Spot,
    /// Where its bar is in the screen's window.
    pub(super) bar: Shape,
    /// Whether what fills it ends round.
    pub(super) ends: bool,
    pub(super) since: Instant,
}

/// A tile with the button down on it, in the edit mode.
pub(super) struct Taken {
    pub(super) tile: Tile,
    /// Where in the screen's window the button went down, and where the pointer is now. (Not in the panel, which grows meanwhile.)
    pub(super) from: (f32, f32),
    pub(super) at: (f32, f32),
    /// How far from the tile's corner that was, in px and of its size, 0 to 1.
    pub(super) off: (f32, f32),
    pub(super) grip: (f32, f32),
    pub(super) moves: bool,
    /// The user's tiles that show, wide and small, as they were.
    pub(super) was: [Vec<Tile>; 2],
    /// In which of the two it was, and its place there; and the same if it were let go now. None: among those there are to add.
    pub(super) home: Option<(usize, usize)>,
    pub(super) to: Option<(usize, usize)>,
    /// The most tiles each of the two has had since: they are as long as that until it is let go.
    pub(super) most: [usize; 2],
}

impl Taken {
    /// The user's tiles as they would be if it were let go now.
    pub(super) fn lists(&self) -> [Vec<Tile>; 2] {
        let mut now = self.was.clone();
        if let Some((of, n)) = self.to {
            now.iter_mut().for_each(|all| all.retain(|tile| *tile != self.tile));
            let n = n.min(now[of].len());
            now[of].insert(n, self.tile);
        }
        now
    }
}

impl Bar {
    /// The button came up with a tile in the hand: what that does to the user's. One there is to add that was only pressed is added.
    pub fn tile_dropped(&mut self) -> Option<Change> {
        let taken = self.quick.taken.take()?;
        let tile = taken.tile;
        Some(match taken.to {
            Some((of, _)) => Change::Put(tile, of == 0, std::mem::take(&mut taken.lists()[of])),
            None if taken.moves => Change::Away(tile),
            None => Change::Add(tile, tile.goes_wide(&self.chosen.quick_sections)),
        })
    }

    /// The button is down on that tile, with the pointer there in the screen's window.
    fn take_tile(&mut self, tile: Tile, (x, y): (f32, f32)) {
        let (panel, was) = (self.panel_at(Panel::Quick), self.quick.mine.clone());
        let home = was.iter().enumerate().find_map(|(of, all)| Some((of, all.iter().position(|one| *one == tile)?)));
        self.quick.taken = subview::tile(&self.quick.parts, Some(tile)).map(|p| {
            let off = (x - panel.x - p.at.x, y - panel.y - p.at.y);
            Taken { tile, from: (x, y), at: (x, y), off, grip: (off.0 / p.at.w, off.1 / p.at.h), moves: false, most: [was[0].len(), was[1].len()], was, home, to: home }
        });
    }

    /// The pointer is there: the tile in the hand goes along, once it has gone far enough not to be a click, and the rest make
    /// room for it where it would go. Far from both sections it would go back to where it was.
    // ponytail: only among those of the page that shows. Turning it with one in the hand if that is missed.
    fn drag_tile(&mut self, (x, y): (f32, f32)) -> Result<()> {
        let (far, reach, panel) = (self.px(order::TRAVEL), self.px(REACH), self.panel_at(Panel::Quick));
        let Some(taken) = &mut self.quick.taken else { return Ok(()) };
        if !taken.moves {
            if (x - taken.from.0).hypot(y - taken.from.1) < far {
                return Ok(());
            }
            taken.moves = true;
            let tile = taken.tile;
            self.quick.raise(tile)?;
        } else if taken.at == (x, y) {
            // (What has grown under a still pointer isn't somewhere else it has been taken to.)
            return Ok(());
        }
        let Some(taken) = &mut self.quick.taken else { return Ok(()) };
        taken.at = (x, y);
        let places = self.quick.cells.iter().filter_map(|(what, at)| match what {
            What::Wide(n) => Some(((0, *n), *at)),
            What::Small(n) => Some(((1, *n), *at)),
            What::Empty(of) => Some(((usize::from(*of == Section::Small), 0), *at)),
            _ => None,
        });
        let within = (panel.x - reach..panel.x + panel.w + reach).contains(&x);
        taken.to = rules::nearest(places, (x - panel.x, y - panel.y), reach).filter(|_| within).or(taken.home);
        Ok(())
    }

    /// The wheel turned there: the small tiles of the status pill's panel go to another page, or those there are to add if it
    /// is over them, or beside them. False if there is none that way.
    pub fn quick_turns(&mut self, (x, y): (f32, f32), notches: f32) -> bool {
        let add = self.quick.cells.iter().find(|(what, _)| *what == What::Add).filter(|_| self.editing()).map(|(_, at)| self.panel_at(Panel::Quick).y + at.y);
        let more = match self.hit(x, y) {
            Some(Hit::Quick(Spot::Add(_) | Spot::Shelf(_), _)) => true,
            Some(Hit::System) if add.is_some_and(|add| y >= add) => true,
            Some(Hit::System | Hit::Quick(Spot::Tile(_) | Spot::Page(_) | Spot::Hold(_) | Spot::Away(_), _)) => false,
            _ => return false,
        };
        let now = if more { self.quick.shelf } else { self.quick.page };
        let Some(to) = (if notches < 0.0 { Some(now + 1) } else { now.checked_sub(1) }) else { return false };
        let spot = if more { Spot::Shelf(to) } else { Spot::Page(to) };
        if self.open != Some(Panel::Quick) || self.on_row((x, y)) || !self.quick.spots.iter().any(|(_, s)| *s == spot) {
            return false;
        }
        self.quick.rolled += notches;
        if self.quick.rolled.abs() >= 1.0 {
            self.quick.rolled = 0.0;
            if more { self.quick.shelf = to } else { self.quick.page = to }
        }
        true
    }

    /// The button went down there. If that is a slider, it is held until the button comes up, and
    /// goes to the pointer. Which one, and how far along it, 0 to 1.
    pub fn grab(&mut self, x: f32, y: f32) -> Result<Option<(Spot, f32)>> {
        let (spot, bar) = match self.hit(x, y) {
            // (In the edit mode, a tile.)
            Some(Hit::Quick(spot @ (Spot::Hold(tile) | Spot::Add(tile)), _)) => {
                self.take_tile(tile, (x, y));
                self.quick.point(None)?;
                return Ok(Some((spot, 0.0)));
            }
            // (And in the Start menu's edition, a block.)
            Some(Hit::Found(Some(Pick::Grid(touch @ (Touch::Hold(_) | Touch::Corner(_) | Touch::Side(_)))))) => return Ok(self.take_block(touch, (x, y))?.then_some((Spot::Ground, 0.0))),
            Some(Hit::Quick(spot @ (Spot::Volume | Spot::Bright(_) | Spot::App(_) | Spot::Black | Spot::Vault(subview::vault::Act::Set(subview::vault::Set::Long))), _)) => {
                // (Windows 10's flyouts have the same ones, in another place.)
                let panel = self.panel_at(Panel::Quick);
                let own = || self.quick.spots.iter().find(|(_, s)| *s == spot).map(|(at, _)| Shape { x: panel.x + at.x, ..*at });
                let taken = if self.open == Some(Panel::Quick) { self.quick.bar_of(spot) } else { None };
                if let Some((bar, ends)) = taken {
                    let bar = Shape { x: panel.x + bar.x, y: panel.y + bar.y, ..bar };
                    self.quick.held = Some(Held { spot, bar, ends, since: Instant::now() });
                    self.quick.point(None)?;
                    return self.drag(x, y);
                }
                (spot, self.slider_at().or_else(|| self.block_spot(spot)).or_else(own))
            }
            // (The card of what is playing, with others to go to.)
            Some(Hit::Home(Spot::Player)) => return Ok(self.card_grab(x).then_some((Spot::Player, 0.0))),
            // (And the line of what is playing, in the pill's panel, and of how loud its app is.)
            Some(Hit::Home(spot @ (Spot::Seek | Spot::App(_)))) => (spot, self.line_of(spot)),
            _ => return Ok(None),
        };
        let Some(bar) = bar else { return Ok(None) };
        self.quick.held = Some(Held { spot, bar, ends: true, since: Instant::now() });
        self.quick.point(None)?;
        self.drag(x, y)
    }

    /// The pointer is there: the slider held, if any, goes along, wherever the pointer is. Which one,
    /// and how far along it. Nothing is painted.
    pub fn drag(&mut self, x: f32, y: f32) -> Result<Option<(Spot, f32)>> {
        if let Some(tile) = self.quick.taken.as_ref().map(|taken| taken.tile) {
            self.drag_tile((x, y))?;
            return Ok(Some((Spot::Hold(tile), 0.0)));
        }
        if self.card_drag(x)? {
            return Ok(Some((Spot::Player, 0.0)));
        }
        if self.drag_block((x, y))? {
            return Ok(Some((Spot::Ground, 0.0)));
        }
        let Some(held) = self.quick.held else { return Ok(None) };
        let (part, there) = (part(held.bar, held.ends, x, y), held.since.elapsed() > REACHES);
        if held.spot == Spot::Seek {
            self.song_drag(part, there)?;
            return Ok(Some((held.spot, part)));
        }
        self.slide_flyout(part, there)?;
        self.slide_block(held.spot, part, there)?;
        self.slide_player(part, there)?;
        if let Some(slider) = self.quick.slider(held.spot) {
            slider.show(part, there)?;
        }
        if matches!(held.spot, Spot::Vault(_)) {
            self.quick.vault.slides(part);
        }
        Ok(Some((held.spot, part)))
    }

    /// Whether the button is down on that slider.
    pub fn holds(&self, spot: Spot) -> bool {
        self.quick.held.is_some_and(|h| h.spot == spot)
    }

    /// The button came up (or was found up). True if it held a slider, or a tile, which goes back: then this was no click.
    pub fn drop_slider(&mut self) -> Result<bool> {
        self.song_let_go()?;
        let card = self.card_let_go()?.is_some();
        let tile = self.quick.taken.take().is_some();
        let block = self.drop_block()?;
        Ok(self.quick.held.take().is_some() || card || tile || block)
    }
}
