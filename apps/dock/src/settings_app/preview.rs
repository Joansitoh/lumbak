//! The bar's preview (ui/settings/preview.slint; pages/DockPreview.svelte): what it draws, worked
//! out from settings as a `PreviewLook` in the preview's own scale (0.55 of the dock's sizes). The
//! live one above the pages follows the settings as they change (a slider's drag too); `look`
//! gives any settings' (a design's, a saved setup's) for a card.
use super::cfg::Store;
use crate::apps::data_url_image;
use crate::popups::quick::kit::parse_hex;
use crate::ui::{Preview, PreviewLook, SettingsUi};
use lumbak_core::settings::Settings;
use slint::{Color, ComponentHandle, Image, Weak};
use std::cell::RefCell;
use std::rc::Rc;

/// The preview's size against the dock's.
const SCALE: f32 = 0.55;

/// The accent when the settings' isn't a colour.
fn default_accent() -> Color {
    Color::from_rgb_u8(0x4f, 0x9d, 0xff)
}

#[derive(Clone)]
pub struct Previewer {
    ui: Weak<SettingsUi>,
    store: Store,
    /// The Start button's own image, decoded once: (its data URL, the image).
    image: Rc<RefCell<(String, Image)>>,
}

impl Previewer {
    pub fn new(ui: &SettingsUi, store: &Store) -> Self {
        let p = Previewer { ui: ui.as_weak(), store: store.clone(), image: Default::default() };
        let me = p.clone();
        store.watch(move || me.refresh());
        p.refresh();
        p
    }

    /// The live preview: the settings now.
    pub fn refresh(&self) {
        let Some(ui) = self.ui.upgrade() else { return };
        ui.global::<Preview>().set_live(self.look(&self.store.current()));
    }

    /// What the preview draws for settings `s`.
    pub fn look(&self, s: &Settings) -> PreviewLook {
        let image = self.image(&s.start_image);
        look(s, image)
    }

    /// The Start button's image (none: empty), from the cache while it's the same.
    fn image(&self, url: &str) -> Image {
        let mut c = self.image.borrow_mut();
        if c.0 != url {
            *c = (url.to_owned(), data_url_image(url).unwrap_or_default());
        }
        c.1.clone()
    }
}

/// The dock's padding above and below an icon for a way of showing open apps (dock.rs `vpad`).
fn vpad(indicator: &str) -> Option<f32> {
    match indicator {
        "button" => Some(7.0),
        "line" => Some(8.0),
        "flat" => Some(4.0),
        _ => None,
    }
}

/// How many bar thicknesses wide a framed app's button is (dock.rs `slot_factor`).
fn slot(indicator: &str) -> f32 {
    match indicator {
        "button" => 1.5,
        "line" => 1.2,
        "flat" => 1.55,
        _ => 1.0,
    }
}

/// `c` at opacity `a`.
fn alpha(c: Color, a: f32) -> Color {
    c.with_alpha(a.clamp(0.0, 1.0))
}

/// Glass this light needs dark text (glass.ts `isLight`).
fn is_light(tint: Color, tint_alpha: f32) -> bool {
    let (r, g, b) = (tint.red() as f32 / 255.0, tint.green() as f32 / 255.0, tint.blue() as f32 / 255.0);
    (0.299 * r + 0.587 * g + 0.114 * b) * tint_alpha > 0.4
}

/// What the preview draws for settings `s` (`image`: the Start button's own, decoded).
pub fn look(s: &Settings, image: Image) -> PreviewLook {
    let tile = (s.icon_size * SCALE).round();
    let framed = !s.magnify && vpad(&s.indicator).is_some();
    let ind = if framed { s.indicator.as_str() } else { "dots" };
    // A bar made thicker than its icons need (`barSize`): this much more on either side of them.
    let fit = s.icon_size + 2.0 * vpad(&s.indicator).unwrap_or(12.0);
    let xp = (s.bar_size - fit).max(0.0) / 2.0 * SCALE;
    let g = &s.glass;
    let tint = parse_hex(&g.tint).unwrap_or(Color::from_rgb_u8(255, 255, 255));
    let accent = parse_hex(&s.accent).unwrap_or_else(default_accent);
    let neon = g.neon.clamp(0.0, 1.0);
    let white = Color::from_rgb_u8(255, 255, 255);
    let centred = s.floating && !s.full_width;
    let spread = centred && s.spread;
    // "custom" without a usable image shows the logo (start-icons.ts `startImage`, the dock's apps).
    let has_image = image.size().width > 0;
    let icon = if s.start_icon == "custom" && !has_image { "lumbak" } else { s.start_icon.as_str() };
    let start_color = match s.start_color.as_str() {
        "auto" => Color::from_argb_u8(0xeb, 255, 255, 255),
        "accent" => accent,
        c => parse_hex(c).unwrap_or(accent),
    };
    let position = match s.position {
        lumbak_core::settings::Position::Bottom => "bottom",
        lumbak_core::settings::Position::Top => "top",
        lumbak_core::settings::Position::Left => "left",
        lumbak_core::settings::Position::Right => "right",
    };
    PreviewLook {
        position: position.into(),
        floating: s.floating,
        centred,
        spread,
        at: if spread { s.align.as_str().into() } else { "center".into() },
        split_start: centred && s.split_start,
        split_tray: centred && s.split_tray,
        tile,
        radius: (s.radius * SCALE).min(tile / 2.0 + 5.0),
        mag: if s.magnify { s.magnify_scale } else { 1.0 },
        framed,
        ind: ind.into(),
        vp: if framed { vpad(ind).unwrap_or(0.0) * SCALE } else { 5.0 },
        xp,
        wide: slot(ind),
        tint: alpha(tint, g.tint_alpha),
        glow: alpha(white, g.glow.min(1.0) * 0.55),
        edge: alpha(white, g.edge),
        neon,
        neon_line: alpha(accent, 0.55 + 0.45 * neon),
        neon_glow: alpha(accent, 0.12 + 0.33 * neon),
        neon_in: alpha(accent, 0.14 * neon),
        neon_blur: (4.0 + 10.0 * neon) * SCALE,
        fg: if is_light(tint, g.tint_alpha) { Color::from_rgb_u8(0x1b, 0x1c, 0x20) } else { white },
        accent,
        start_icon: icon.into(),
        start_image: image,
        start_color,
        tray_style: s.tray_style.as_str().into(),
        start_menu: s.start_menu.as_str().into(),
        // The menus that open where the user picks (popups/start.rs `layout`); the rest has its place.
        start_at: if s.start_position.is_empty() { if s.start_menu == "grid" { "center".into() } else { "button".into() } } else { s.start_position.as_str().into() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_follow_the_dock() {
        let mut s = lumbak_core::settings::parse(None);
        let l = look(&s, Image::default());
        // 28 px icons: 15 px tiles; 22 px corners: 12.1, under half a tile and a little.
        assert_eq!((l.tile, l.mag, l.framed, l.ind.as_str()), (15.0, s.magnify_scale, false, "dots"));
        assert!((l.radius - 22.0 * SCALE).abs() < 1e-4);
        s.radius = 40.0;
        assert_eq!(look(&s, Image::default()).radius, 12.5);
        assert_eq!((l.position.as_str(), l.centred, l.start_at.as_str()), ("bottom", true, "button"));
        // Windows 10's buttons: framed, its padding, a bar made thicker.
        s.magnify = false;
        s.indicator = "line".into();
        s.bar_size = 28.0 + 16.0 + 20.0;
        let l = look(&s, Image::default());
        assert!(l.framed && l.ind == "line" && l.wide == 1.2);
        assert!((l.vp - 8.0 * SCALE).abs() < 1e-4 && (l.xp - 10.0 * SCALE).abs() < 1e-4);
        // Magnifier on: no frames, whatever the indicator says.
        s.magnify = true;
        assert!(!look(&s, Image::default()).framed);
    }

    #[test]
    fn glass_and_colours() {
        let mut s = lumbak_core::settings::parse(None);
        s.glass = lumbak_core::settings::Glass::preset("white");
        s.accent = "nope".into();
        s.start_icon = "custom".into();
        let l = look(&s, Image::default());
        // Light glass: dark text; a bad accent: the default; no image: the logo.
        assert_eq!((l.fg, l.accent, l.start_icon.as_str()), (Color::from_rgb_u8(0x1b, 0x1c, 0x20), default_accent(), "lumbak"));
        s.glass = lumbak_core::settings::Glass::preset("midnight");
        assert_eq!(look(&s, Image::default()).fg, Color::from_rgb_u8(255, 255, 255));
    }
}
