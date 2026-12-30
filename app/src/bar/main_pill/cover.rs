//! What stands for a track wherever one shows (the pill, the card of the panel): its own picture; without one, the icon of
//! the app that plays it on a plate of that icon's colour; without that either, a note on a quiet plate.
use crate::bar::*;
use lumbak_compose::cover;
use lumbak_core::cover::{bright, main_colour, plate};

#[derive(Clone)]
pub(in crate::bar) enum Art {
    /// The track's own picture.
    Picture(Arc<Icon>),
    /// The icon of the app that plays it.
    App(String),
    /// Neither, or not yet.
    Note,
}

impl PartialEq for Art {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            // (The same picture is read once, and the one held here can't be freed for another.)
            (Art::Picture(a), Art::Picture(b)) => Arc::ptr_eq(a, b),
            (Art::App(a), Art::App(b)) => a == b,
            (Art::Note, Art::Note) => true,
            _ => false,
        }
    }
}

impl Art {
    /// For a track of `app`'s: `icon` says whether that one's is here.
    pub fn of(app: &str, picture: Option<&Arc<Icon>>, icon: bool) -> Self {
        match picture {
            Some(p) => Art::Picture(p.clone()),
            None if icon => Art::App(app.to_string()),
            None => Art::Note,
        }
    }

    /// Its main colour, for what goes with it on the glass. None of a note.
    pub fn colour(&self, icon: Option<&Icon>) -> Option<Color> {
        let seen = match self {
            Art::Picture(p) => p,
            Art::App(_) => icon?,
            Art::Note => return None,
        };
        main_colour(&seen.bgra).map(bright).map(|(r, g, b)| Color { A: 255, R: r, G: g, B: b })
    }

    /// Painted filling `at`: the app's icon `side` px across in the middle, or the note as `note` writes.
    pub fn paint(&self, dc: &Context, at: Shape, icon: Option<&Icon>, side: f32, note: &Text) -> Result<()> {
        match (self, icon) {
            (Art::Picture(p), _) => cover(dc, &p.bgra, (p.w, p.h), at),
            (Art::App(_), Some(icon)) => {
                let (r, g, b) = plate(main_colour(&icon.bgra).unwrap_or((128, 128, 128)));
                fill(dc, at, Color { A: 255, R: r, G: g, B: b })?;
                let scale = (side / icon.w.max(icon.h) as f32).min(1.0);
                let (w, h) = ((icon.w as f32 * scale).round(), (icon.h as f32 * scale).round());
                picture(dc, &icon.bgra, (icon.w, icon.h), middle(at, (w, h)), (w, h))
            }
            _ => {
                fill(dc, at, Color { A: 26, ..WHITE })?;
                let (x, y) = middle(at, note.measure(NOTE)?);
                note.draw(dc, NOTE, x, y, f32::MAX)
            }
        }
    }
}

const NOTE: &str = "\u{E8D6}";

fn middle(at: Shape, (w, h): (f32, f32)) -> (f32, f32) {
    (at.x + ((at.w - w) / 2.0).round(), at.y + ((at.h - h) / 2.0).round())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_picture_first_then_the_apps_icon_then_a_note() {
        let picture = Arc::new(Icon { w: 1, h: 1, bgra: vec![0; 4] });
        assert!(Art::of("app", Some(&picture), true) == Art::Picture(picture.clone()));
        assert!(Art::of("app", None, true) == Art::App("app".into()) && Art::of("app", None, false) == Art::Note);
        // The same pixels read again are another picture, and cross over it.
        assert!(Art::Picture(picture.clone()) != Art::Picture(Arc::new(Icon { w: 1, h: 1, bgra: vec![0; 4] })));
    }
}
