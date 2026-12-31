//! What a flat bar has of its own in size, corners and colours.
use super::*;

/// Ours: from one app to the next, and its icon, by the size of the buttons (`ButtonSize`).
pub(in crate::bar) const OURS: [(f32, f32); 3] = [(SLOT, ICON), (32.0, 20.0), (24.0, 16.0)];

impl Bar {
    /// How high this bar is, in logical px. (Or, at a side, how wide.)
    pub(in crate::bar) fn high(&self) -> f32 {
        self.mac_strip().map_or_else(|| standing::high(self.skin(), self.base.is_some(), self.stands()), crate::bar::looks::mac::high)
    }

    /// What this bar's look is made of, if it is a flat one.
    pub(in crate::bar) fn skin(&self) -> Option<&'static Skin> {
        self.flat.as_ref().map(|f| f.skin)
    }

    /// How round what comes out of a flat bar is.
    pub(in crate::bar) fn curve(&self, kind: Kind) -> f32 {
        self.skin().map_or(0.0, |s| self.px(s.round(kind)))
    }

    /// How far what comes out of a flat bar moves as it comes: `v`, or not at all.
    pub(in crate::bar) fn way(&self, v: f32) -> f32 {
        if self.skin().is_some_and(|s| s.slides) { self.px(v) } else { 0.0 }
    }

    /// Between the bar and the edge of the screen, when it is the taskbar.
    pub(in crate::bar) fn margin(&self) -> f32 {
        if self.apart() { 0.0 } else { MARGIN }
    }

    /// From one app to the next; what the button of one takes of that; and what a tray icon takes.
    pub(in crate::bar) fn slot(&self) -> f32 {
        self.skin().map_or(if self.is_dock() { crate::bar::looks::mac::SLOT } else { OURS[self.size as usize].0 }, |s| s.sizes.every)
    }

    pub(in crate::bar) fn button(&self) -> f32 {
        self.skin().map_or_else(|| self.slot(), |s| s.sizes.button)
    }

    /// How wide what holds an app's icon is: its button, or with titles only as much as a small icon takes, at the button's left.
    pub(in crate::bar) fn tile_wide(&self) -> f32 {
        self.skin().and_then(|s| s.sizes.titles).map_or_else(|| self.button(), |t| t.quick)
    }

    /// And what one of the system's signs does.
    pub(in crate::bar) fn sign_wide(&self) -> f32 {
        self.skin().map_or(if self.is_menu() { crate::bar::looks::mac::CELL } else { SIGN }, |s| s.sizes.cell)
    }

    pub(in crate::bar) fn cell(&self) -> f32 {
        self.skin().map_or(if self.is_menu() { crate::bar::looks::mac::CELL } else { CELL }, |s| s.sizes.cell)
    }

    /// How big an app's icon is on the bar.
    pub(in crate::bar) fn icon(&self) -> f32 {
        self.skin().map_or(if self.is_dock() { crate::bar::looks::mac::ICON } else { OURS[self.size as usize].1 }, |s| s.icon)
    }

    /// The notifications' button, where it is between the tray and the signs.
    pub(in crate::bar) fn between(&self) -> f32 {
        self.flat.as_ref().filter(|f| f.main && f.skin.sizes.flag).map_or(0.0, |f| self.px(f.skin.sizes.notes))
    }

    /// From the left of the status pill to the first thing of the tray.
    pub(in crate::bar) fn before_tray(&self) -> f32 {
        if self.flat() { 0.0 } else { self.px(self.end_air() - 5.0) - self.fit.end }
    }

    /// Between the bar and what is over it.
    pub(in crate::bar) fn above(&self) -> f32 {
        self.px(self.skin().map_or(ABOVE, |s| s.gap))
    }

    /// It is Windows 8.1's: what has files of its own there.
    pub(in crate::bar) fn windows81(&self) -> bool {
        self.flat.as_ref().is_some_and(|f| f.skin.look == lumbak_core::settings::Look::Windows81)
    }

    /// The accent as words on white, or under white ones.
    pub(in crate::bar) fn link(&self) -> Color {
        self.flat.as_ref().map_or(accent::now(), |f| accent::colour(lumbak_core::tint::readable(f.colours.accent)))
    }

    /// So many px of a corner, as round as the options have those of all that is ours: none, on a flat bar.
    pub fn round(&self, v: f32) -> f32 {
        self.corner(self.apart_by(v))
    }

    /// How round what is drawn in px of its own is, of what it would be: 0 to 1.
    pub(in crate::bar) fn soft(&self) -> f32 {
        if self.flat() { 0.0 } else { self.chosen.corners as f32 / 20.0 }
    }

    /// So many px between two things, which on a flat bar touch.
    pub fn apart_by(&self, v: f32) -> f32 {
        if self.flat() { 0.0 } else { self.px(v) }
    }

    /// The colour of what is chosen or how full something is; and `light`, of a line on what is dark. To paint with.
    pub fn accent(&self, light: bool) -> Color {
        // (A subview of the quick settings has its theme's.)
        self.quick.inked.map_or_else(|| accent::shade(self.shade(light)), |(_, colour)| colour)
    }

    /// The same for a plate, which follows it by itself.
    pub fn lit(&self, light: bool) -> Tint {
        self.quick.inked.map_or_else(|| Tint::Live(self.shade(light), 255), |(tint, _)| tint)
    }

    pub fn shade(&self, light: bool) -> Accent {
        match (self.flat(), light) {
            (false, _) => Accent::Own,
            (_, false) => Accent::Filled,
            _ => Accent::Light,
        }
    }

    /// A glass for something that comes out of the bar: of the pills' kind with `tint`, or what a flat one has for `kind`.
    pub(in crate::bar) fn pane(&self, engine: &Engine, at: Shape, tint: Color, kind: Kind) -> Result<Glass> {
        if let Some(f) = &self.flat {
            return f.dye().glass(&f.ground, &self.screen, Shape { r: self.curve(kind), ..at }, kind);
        }
        let glass = Glass::new(engine, &self.screen, at, tint)?;
        glass.look(&self.screen, self.look)?;
        Ok(glass)
    }

    /// What such a sheet of a flat bar is of, and what is written on it. (With the pills, white on nothing.)
    pub(in crate::bar) fn plain(&self, kind: Kind) -> Color {
        self.flat.as_ref().map_or(Color::default(), |f| f.dye().tint(kind))
    }

    pub(in crate::bar) fn ink(&self, kind: Kind) -> Color {
        self.skin().map_or(WHITE, |s| s.ink(kind))
    }

    /// Where everything goes on the flat bar.
    pub(in crate::bar) fn row(&self, f: &Flat) -> Row {
        f.skin.sizes.row(self.parts(f))
    }

    pub(in crate::bar) fn parts(&self, f: &Flat) -> Parts {
        let wide = |widget: Widget| Some(self.widget_wide(widget)).filter(|w| *w > 0.0 && !self.is_gone(widget.part())).map_or(0.0, |w| w + self.px(2.0 * ASIDE));
        Parts {
            width: self.screen.long(),
            scale: self.screen.scale,
            apps: f.rows.apps().0,
            quick: f.rows.apps().1,
            widgets: Widget::ALL.map(|(widget, _)| wide(widget)),
            // (At a side they go two abreast.)
            tray: if self.is_gone(Part::Status) { 0 } else { self.tray.wide().div_ceil(self.abreast()) },
            signs: if self.is_gone(Part::Status) { 0 } else { self.system.chars().count().div_ceil(self.abreast()) },
            clock: if self.is_gone(Part::Clock) { 0.0 } else { f.clock },
            main: f.main,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bar::seen::{Seen, looked_at};
    use lumbak_core::settings::{ButtonSize, Look, Settings, StartIcon};

    #[test]
    fn with_smaller_buttons_more_apps_fit_and_each_is_under_the_pointer_where_it_is_seen() -> Result<()> {
        for look in [Look::Islands, Look::Windows11, Look::Base, Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista] {
            for (edge, scale) in [(Edge::Bottom, 1.0), (Edge::Left, 1.5)] {
                let mut every = Vec::new();
                for (button_size, name) in ButtonSize::ALL {
                    let t = Seen::with(Settings { look, position: edge, button_size, ..Settings::default() }, scale)?;
                    let at = [1, 2, 3].map(|n| t.bar.middle(Hit::App(n)));
                    every.push(at[2] - at[1]);
                    for n in 1..4 {
                        let (x, y) = t.at(Hit::App(n));
                        assert!(t.bar.hit(x, y) == Some(Hit::App(n)), "{look:?} {name} {edge:?}: app {n} at {x},{y}");
                    }
                    looked_at(&t, &format!("size-{look:?}-{name}-{edge:?}"))?;
                }
                // (Vista's have titles.)
                assert!(if look == Look::WindowsVista { every[0] == every[2] } else { every[0] > every[1] && every[1] > every[2] }, "{look:?}: {every:?}");
            }
        }
        Ok(())
    }

    #[test]
    fn start_has_the_mark_that_is_chosen_in_the_looks_of_windows_and_theirs_back() -> Result<()> {
        for look in [Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista] {
            let own = Settings { look, ..Settings::default() };
            let mut t = Seen::with(own.clone(), 1.0)?;
            // What is seen where Start is: over it, for the one that comes out of the bar, too.
            let start = |t: &Seen, name: &str| -> Result<Vec<[u8; 4]>> {
                let shot = t.seen(&format!("start-{look:?}-{name}"))?;
                Ok((0..60).flat_map(|x| (580..640).map(move |y| (x, y))).map(|(x, y)| shot.at(x, y)).collect())
            };
            let first = start(&t, "own")?;
            for (icon, name) in [(StartIcon::Dots, "dots"), (StartIcon::Lumbak, "lumbak")] {
                t.bar.set(&Settings { start_icon_windows: icon, ..own.clone() })?;
                assert!(start(&t, name)? != first, "{look:?} {name}");
                assert!(t.bar.hit(t.bar.middle(Hit::Start), 620.0) == Some(Hit::Start));
            }
            // An icon for our own looks changes nothing here.
            t.bar.set(&Settings { start_icon: StartIcon::Dots, ..own.clone() })?;
            let last = start(&t, "back")?;
            let other = first.iter().zip(&last).filter(|(a, b)| a.iter().zip(b.iter()).any(|(a, b)| a.abs_diff(*b) > 12)).count();
            assert!(other < 20, "{look:?}: {other} places aren't as they were");
        }
        Ok(())
    }
}
