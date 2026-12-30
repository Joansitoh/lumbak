//! What a flat bar has of its own in size, corners and colours.
use super::*;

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
        self.skin().map_or(if self.is_dock() { crate::bar::looks::mac::SLOT } else { SLOT }, |s| s.sizes.every)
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
        self.skin().map_or(if self.is_dock() { crate::bar::looks::mac::ICON } else { ICON }, |s| s.icon)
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
