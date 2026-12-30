//! The passwords off their bar: a card of their own, free on the screen for as long as the user wants it there. It is the same view and not
//! another like it: what it knows ([`Desk`]) goes from one bar to the other, and is in only one of them. What holds it is a bar that has nothing
//! else, as the big player's (`bar/main_pill/afloat.rs`); when it goes and what drags it is the loop's (`crate::pinned`).
//!
//! All that keeps it safe goes with it: its window is in no capture from before it is seen; it locks as the vaults do, and then it asks for the
//! password there; and that it is there is no use of it, so it keeps no vault open.
use super::*;

thread_local! {
    /// They are free on the screen; and somebody has asked for them since.
    static OUT: Cell<(bool, bool)> = const { Cell::new((false, false)) };
}

/// They are free on the screen from now on, or in no place of their own any more.
pub fn pinned(on: bool) {
    OUT.set((on, false));
}

/// That tile's view is the passwords', which are free on the screen: they are to show where, and no other opens.
pub fn elsewhere(tile: Tile) -> bool {
    let out = tile == Tile::Vault && OUT.get().0;
    if out {
        OUT.set((true, true));
    }
    out
}

/// They were asked for. Said once.
pub fn called() -> bool {
    let (out, called) = OUT.get();
    OUT.set((out, false));
    called
}

/// Less than any page is high. (The card is as high as its page, and its place is said of its top right corner.)
const LOW: f32 = 120.0;

impl Bar {
    /// What is told of how big they are on this monitor, off the bar, for their place there: whatever page they are at.
    pub fn card_size(&self) -> (f32, f32) {
        (self.px(WIDE), self.px(LOW))
    }

    /// Where a card is that takes the place of the open panel, for nobody to see one go and the other come: the same box. (As `Afloat::at` says it: seen
    /// bigger, it ends at the same side.)
    pub fn loose(&self) -> Shape {
        let (at, w) = (self.panel_at(Panel::Quick), self.px(WIDE));
        Shape { x: at.x + at.w - w, w, ..at }
    }

    /// The passwords come here from `from`, as they are: the page, what is written, what is open. (Not what is painted: that is told anew.) `from`
    /// has nothing of them any more.
    pub fn take_vault(&mut self, from: &mut Bar) {
        let rolled = from.quick.body.as_ref().map_or(0.0, |body| body.roll.to());
        let left = &mut from.quick.vault;
        let list = if left.page == Page::List || left.cols == Cols::Three { rolled } else { left.at };
        // (What is of that bar stays: how its tile is, what its pill offers, and whether its window is in no capture.)
        let stays = Desk { epoch: left.epoch, n: left.n, offer: left.offer, pill: left.pill.take(), homing: std::mem::take(&mut left.homing), lock: left.lock, veiled: left.veiled, fades: left.fades, #[cfg(test)] time: left.time, ..Desk::default() };
        let desk = std::mem::replace(left, stays);
        for bar in [&mut *from, &mut *self] {
            bar.quick.view = None;
            bar.quick.spots.clear();
            bar.body_away();
            for part in std::mem::take(&mut bar.quick.parts) {
                bar.bin(part);
            }
        }
        let own = &mut self.quick.vault;
        *own = Desk {
            // (Nothing of it is laid here yet; the list is to be where it was.)
            laid: None, at: list, trail: None, homing: Vec::new(), other: Strip::default(), cols: Cols::One, side: false,
            tops: false, seeks: false, rolls: false, shakes: None,
            offer: None, pill: own.pill.take(), veiled: own.veiled, fades: own.fades,
            ..desk
        };
        self.quick.view = Some(Tile::Vault);
    }

    /// To the page before, if there is one: as a card there is nothing else to go back to.
    pub fn vault_back(&mut self) -> bool {
        self.quick.vault.back()
    }

    /// They are gone with this bar, and all that was open in them.
    pub fn vault_shuts(&mut self) {
        self.quick.vault.shut();
    }
}
