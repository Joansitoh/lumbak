//! What a click on an app that isn't open says: a ring turns over its icon until its first window comes, so that the click is
//! seen to have done something. One that brings no window (it may fail, or live in the tray) stops by itself: the compositor
//! has the time, and there is no timer.
use crate::bar::*;
use lumbak_compose::Ring;

/// How long an app may take, ms.
const WAITS: u32 = 12_000;
/// The ring over an icon, how much bigger; and what is under it, for it to be seen on any icon.
const OVER: f32 = 4.0;
const DIM: Color = Color { A: 170, R: 12, G: 14, B: 18 };

pub(in crate::bar) struct Begun {
    app: String,
    /// The windows its tile had: more than that and it is open. (A folder has those of its other apps.)
    had: usize,
    /// None on macOS' Dock, where its icon hops.
    ring: Option<Ring>,
}

impl Bar {
    /// The app of that key was started from here, alone or in a folder.
    pub fn begin(&mut self, painter: &Painter, app: &str) -> Result<()> {
        if self.is_tab() {
            return Ok(());
        }
        let Some(n) = self.shown.iter().position(|s| folding::inside(&s.0).any(|inside| inside.eq_ignore_ascii_case(app))) else { return Ok(()) };
        let (tile, side) = (&self.tiles[n], self.px(self.icon() + OVER));
        let ring = if self.hops(tile, WAITS / lumbak_compose::HOP)? {
            None
        } else {
            let ring = Ring::turning(painter, side, self.px(2.0), WHITE.into(), DIM, WAITS)?;
            let (w, h) = tile.size();
            ring.place((w as f32 - side) / 2.0, (h as f32 - side) / 2.0)?;
            tile.visual().Children()?.InsertAtTop(ring.visual())?;
            Some(ring)
        };
        let key = self.shown[n].0.clone();
        // (Clicked again, it starts again.)
        self.begun.retain(|b| b.app != key);
        self.begun.push(Begun { app: key, had: self.shown[n].1.count, ring });
        Ok(())
    }

    /// The bar shows its apps as they are now: those that have come wait no more, nor those that went.
    pub(in crate::bar) fn began(&mut self) -> Result<()> {
        if self.begun.is_empty() {
            return Ok(());
        }
        let waits = |b: &Begun| self.shown.iter().any(|s| s.0 == b.app && s.1.count <= b.had);
        let (stay, gone): (Vec<_>, Vec<_>) = std::mem::take(&mut self.begun).into_iter().partition(waits);
        self.begun = stay;
        for b in &gone {
            match &b.ring {
                Some(ring) => ring.leave()?,
                None => self.shown.iter().zip(&self.tiles).filter(|(shown, _)| shown.0 == b.app).try_for_each(|(_, tile)| self.hops(tile, 0).map(|_| ()))?,
            }
        }
        if !gone.is_empty() {
            self.bin(gone);
        }
        Ok(())
    }
}
