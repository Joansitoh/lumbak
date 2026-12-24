//! The Slint components (ui/*.slint, compiled in by the macro; paths relative to this file).
//! New top-level components (menu, preview, tray panel...) are exported here too.
slint::slint! {
    #[edition = "1.19"]
    export { DockUi, Tile, Bubble, Cap } from "../ui/bar/dock.slint";
    export { AItem, ArrState } from "../ui/bar/arrange.slint";
    export { TrayPanel, TrayGhost, TrayTip, TraySlot, PanelIcon } from "../ui/tray.slint";
    export { WData, WPos } from "../ui/widgets/card.slint";
    export { WidgetPop, Measure } from "../ui/widgets/mod.slint";
    export { MenuUi, MenuRow, MenuColors } from "../ui/popups/menu.slint";
    export { PreviewUi, PreviewCard, PeekUi } from "../ui/popups/preview.slint";
    export { PourShape } from "../ui/popups/pour.slint";
    export { StartUi, StartPlace, StartCard, StartLetter } from "../ui/popups/start.slint";
    export { StartRow, StartTile } from "../ui/popups/startcells.slint";
    export { BentoBlock, BentoCell, BentoSpot } from "../ui/popups/bento.slint";
    export { DayCell } from "../ui/calendar.slint";
    export { NotifyUi, NoteRow, QuickAction } from "../ui/popups/notify.slint";
    export { BannersUi, Banner } from "../ui/popups/banners.slint";
    export { CharmsUi, CharmItem } from "../ui/popups/charms.slint";
    export { FolderUi, FolderApp } from "../ui/popups/folder.slint";
    export { OsdUi } from "../ui/popups/osd.slint";
    export { SwitcherUi, SwitchItem, SwitchKey } from "../ui/popups/switcher.slint";
    export { Panel, Bar } from "../ui/panel.slint";
    export { SettingsUi, Nav, NavPage, Search, SearchHit, KitFind, KitItem, Cfg, Updates, General, Backup, Notify, Tray, TrayIconDef, Hosted, KbdLayout, StartOpts, DockOpts, DockDesign, LookOpts, Preview, PreviewLook, PreviewFolder, KitSheets, Debloat, DebloatUse, News, NewsItem, Themes, ThemeCard, Setup, Welcome, PickRow, IconOpts, LookTile, LookView, FolderOpts, FolderRow, FolderMember, FolderView, WidgetsOpts, WLine, WChip, WBubble, WType, WCat, WSection, Tabs, Show } from "../ui/settings/app.slint";
    export { QuickUi, Quick, QuickSheet, Kit, KitPop, ClockData, ClockZone, WeatherData, WeatherPlace, DisplayData, PeripheralsData, SystemData, KitOrderRow, SysStyle, SysLook, MediaData, MediaViz, AiData, AiRow, AiProv, AiLook, AgendaData, ClipboardData, PrivacyData, CommandData } from "../ui/quick/editor.slint";
}

use std::sync::Mutex;

/// The shared look of menus and panels (ui/panel.slint), from the settings.
#[derive(Clone, Copy)]
struct Look {
    alpha: f32,
    radius: f32,
    /// Text on the accent: dark (Windows' dark theme on its light accent) or white on a dark accent.
    dark_on_accent: bool,
    /// Windows 8.1's flat panels ([`flat`]) and the accent their frame takes.
    flat: bool,
    accent: [u8; 3],
}

static LOOK: Mutex<Look> = Mutex::new(Look { alpha: 1.0, radius: 14.0, dark_on_accent: true, flat: false, accent: [0x4f, 0x9d, 0xff] });

/// Windows 8.1's flat look for every panel and menu: square, a 2 px accent frame, flat controls,
/// light menus (ui/panel.slint `Panel.flat`). It follows the notifications panel's look, the one
/// setting that already names a Windows version's look for lumbak's panels (`notifyStyle`): no
/// setting of its own.
pub fn flat(s: &lumbak_core::settings::Settings) -> bool {
    s.notify_style == "win8"
}

/// The settings changed: menus and panels made from now on take the new look.
pub fn set_panel_look(s: &lumbak_core::settings::Settings) {
    let accent = crate::widgets::util::accent(s);
    let flat = flat(s);
    *LOOK.lock().unwrap() = Look {
        alpha: s.panel_opacity.clamp(0.8, 1.0),
        // Square corners in the flat look, whatever the bar's.
        radius: if flat { 0.0 } else { (s.radius * 0.64).clamp(0.0, 16.0) },
        dark_on_accent: dark_on(accent.red(), accent.green(), accent.blue()),
        flat,
        accent: [accent.red(), accent.green(), accent.blue()],
    };
}

/// Whether text on a fill of colour (r, g, b) should be dark: its OKLab lightness over 0.65, as
/// Settings' previews decide it (shared/fluent.css `--on-accent`). Windows' own dark-theme accent
/// (#4cc2ff) and lumbak's default (#4f9dff) take dark text; a deep blue or red, white.
pub fn dark_on(r: u8, g: u8, b: u8) -> bool {
    let lin = |c: u8| {
        let c = c as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let (r, g, b) = (lin(r), lin(g), lin(b));
    let l = (0.412_221_47 * r + 0.536_332_54 * g + 0.051_445_99 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_84 * g + 0.629_978_7 * b).cbrt();
    0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s > 0.65
}

/// The panel opacity (menus put it on their own background).
pub fn panel_alpha() -> f32 {
    LOOK.lock().unwrap().alpha
}

/// The hover panels' corner (fluent.slint `Fl.corner`): Windows' 8 px, at most the bar's.
pub fn panel_corner() -> f32 {
    LOOK.lock().unwrap().radius.min(8.0)
}

/// Give window `ui` the shared look.
pub fn panel<'a, T: slint::ComponentHandle>(ui: &'a T)
where
    Panel<'a>: slint::Global<'a, T>,
{
    let k = *LOOK.lock().unwrap();
    let p = ui.global::<Panel>();
    // Windows 11's dark flyout (#2b2b2b), at the panel opacity; the flat look's is Windows 8.1's
    // dark page (#1d1d1d, ApplicationPageBackgroundThemeBrush).
    let g = if k.flat { 0x1d } else { 0x2b };
    p.set_bg(slint::Color::from_argb_u8((k.alpha * 255.0).round() as u8, g, g, g));
    p.set_flat(k.flat);
    p.set_accent(slint::Color::from_rgb_u8(k.accent[0], k.accent[1], k.accent[2]));
    p.set_alpha(k.alpha);
    p.set_radius(k.radius);
    p.set_on_accent(if k.dark_on_accent { slint::Color::from_argb_u8(0xe4, 0, 0, 0) } else { slint::Color::from_rgb_u8(255, 255, 255) });
}

#[cfg(test)]
mod tests {
    use super::{dark_on, flat};

    #[test]
    fn text_on_accent() {
        assert!(dark_on(0x4c, 0xc2, 0xff)); // Windows' light accent
        assert!(dark_on(0x4f, 0x9d, 0xff)); // lumbak's default
        assert!(!dark_on(0x00, 0x78, 0xd4)); // Windows' blue
        assert!(!dark_on(0xc4, 0x2b, 0x1c)); // a deep red
    }

    #[test]
    fn flat_follows_the_notifications_look() {
        let mut s = lumbak_core::settings::Settings::default();
        assert!(!flat(&s));
        for (look, on) in [("win7", false), ("win10", false), ("modern", false), ("win8", true)] {
            s.notify_style = look.into();
            assert_eq!(flat(&s), on, "{look}");
        }
    }
}
