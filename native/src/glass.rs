//! P3 — the glass behind each bubble. Today: the prototype's flat tint.
//! P3 owns this file: crop of the wallpaper behind each dock (`lumbak_core::wallpaper::current_path`,
//! start `wallpaper::watch()` and redo it on `Event::Wallpaper`), decoded and downscaled with WIC,
//! blurred / saturated / tinted from `settings::Glass` once per wallpaper or style change, set as
//! `DockUi.glass-image`; rim highlight and 1 px edge from `glow` / `edge`.
use lumbak_core::settings::Glass;
use slint::Color;

/// (bubble fill, 1 px rim) for these glass settings.
pub fn colors(_g: &Glass) -> (Color, Color) {
    (Color::from_argb_u8(0x99, 0x20, 0x26, 0x3a), Color::from_argb_u8(0x38, 0xff, 0xff, 0xff))
}
