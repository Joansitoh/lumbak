//! What a bar shows of a window's live picture that has been pulled out of the previews: the picture in the air, on a
//! glass of its own, and its card left empty meanwhile. Who pulls it and what comes of it is `crate::pull`'s.
use crate::bar::*;

/// The glass around a picture in the air.
const RIM: f32 = 6.0;

pub(in crate::bar) struct Flying {
    picture: Option<Thumb>,
    glass: Glass,
}

/// `at` with `rim` px more on each side.
fn around(at: Shape, rim: f32) -> Shape {
    Shape { x: at.x - rim, y: at.y - rim, w: at.w + 2.0 * rim, h: at.h + 2.0 * rim, r: at.r + rim }
}

impl Bar {
    /// The window whose picture can be pulled from that point of the screen's window: with the option on, the
    /// one whose card is there, if it has a picture.
    pub fn pullable(&self, x: f32, y: f32) -> Option<isize> {
        let Some(Hit::Peek(n)) = self.hit(x, y).filter(|_| self.chosen.drag_previews) else { return None };
        self.peek.as_ref()?.windows.get(n).copied().filter(|w| self.picture_of(*w).is_some())
    }

    /// Where the picture of `window` is among the previews, in px of the desktop, if it is there.
    pub fn picture_of(&self, window: isize) -> Option<Shape> {
        let peek = self.peek.as_ref()?;
        let at = peek.held.pictures.iter().find(|p| p.of() == window)?.to();
        let corner = self.screen.rect;
        Some(Shape { x: corner.left as f32 + peek.at.x + at.x, y: corner.top as f32 + peek.at.y + at.y, ..at })
    }

    /// The card of `window` is left without its picture, or has it again.
    pub fn picture_out(&self, window: isize, out: bool) -> Result<()> {
        match self.peek.iter().flat_map(|p| &p.held.pictures).find(|p| p.of() == window) {
            Some(p) => p.fade(None, if out { 0.0 } else { 1.0 }),
            None => Ok(()),
        }
    }

    /// The glass around a picture that is at `at` in px of the desktop: in px of this screen's window.
    fn frame(&self, at: Shape) -> Shape {
        let corner = self.screen.rect;
        let frame = around(Shape { x: at.x - corner.left as f32, y: at.y - corner.top as f32, ..at }, self.px(RIM));
        if self.flat() { Shape { r: 0.0, ..frame } } else { frame }
    }

    /// The picture of `window` is in the air, at `at` (px of the desktop), and this screen shows what falls on it.
    /// At once: it follows the hand. Nothing is painted.
    // ponytail: on a monitor with no bar of ours it isn't seen, though the window can be dropped there. A bare
    // screen for it if that is missed (as in `gaze`).
    pub fn fly(&mut self, engine: &Engine, window: isize, at: Shape) -> Result<()> {
        if self.is_tab() {
            return Ok(());
        }
        let (screen, to) = (self.screen.rect, self.frame(at));
        if let Some(f) = &self.flying {
            return f.glass.put(to);
        }
        let (width, height) = ((screen.right - screen.left) as f32, (screen.bottom - screen.top) as f32);
        if to.x >= width || to.y >= height || to.x + to.w <= 0.0 || to.y + to.h <= 0.0 {
            return Ok(());
        }
        // Never of the liquid look: its shadow doesn't fade.
        let glass = Glass::new(engine, &self.screen, to, TINT)?;
        let rim = self.px(RIM);
        let picture = Thumb::new(engine, &self.screen, window, Shape { x: rim, y: rim, ..at }).ok();
        if let Some(p) = &picture {
            glass.hold(p.visual())?;
        }
        glass.appear()?;
        self.flying = Some(Flying { picture, glass });
        Ok(())
    }

    /// The picture in the air goes to `to` (px of the desktop), or stays where it is, and fades.
    pub fn land(&mut self, to: Option<Shape>) -> Result<()> {
        let Some(f) = self.flying.take() else { return Ok(()) };
        if let Some(to) = to {
            f.glass.go(self.frame(to))?;
            let rim = self.px(RIM);
            // (Its window may be gone: then it only fades.)
            _ = f.picture.as_ref().map(|p| p.go(Shape { x: rim, y: rim, ..to }));
        }
        f.glass.fade(0.0)?;
        self.bin(f);
        Ok(())
    }

    /// Whether that point of the desktop is the bar's: a pill, what is open over one, or the row they are in
    /// down to the edge of the screen. A bar out of the way has none.
    pub fn covers(&self, (x, y): (f32, f32)) -> bool {
        let r = self.screen.rect;
        let (x, y) = (x - r.left as f32, y - r.top as f32);
        let here = x >= 0.0 && y >= 0.0 && x < (r.right - r.left) as f32 && y < (r.bottom - r.top) as f32;
        here && !self.out() && (self.on_row((x, y)) || self.beneath(x, y).is_some())
    }

    /// The middle of an app's tile, for a trial that plays the pointer.
    pub fn tile(&self, app: usize) -> (f32, f32) {
        let apps = self.shapes()[2];
        self.pair((self.middle(Hit::App(app)), self.pair((apps.x + apps.w / 2.0, apps.y + apps.h / 2.0)).1))
    }
}
