//! The Slint components (ui/*.slint, compiled in by the macro; paths relative to this file).
//! New top-level components (menu, preview, tray panel...) are exported here too.
slint::slint! {
    #[edition = "1.19"]
    export { DockUi, Tile, Bubble } from "../ui/bar/dock.slint";
    export { AItem, ArrState } from "../ui/bar/arrange.slint";
    export { TrayPanel, TrayGhost, TrayTip, TraySlot, PanelIcon } from "../ui/tray.slint";
    export { WData, WPos } from "../ui/widgets/card.slint";
    export { WidgetPop, Measure } from "../ui/widgets/mod.slint";
    export { MenuUi, MenuRow, MenuChoice, MenuColors } from "../ui/popups/menu.slint";
    export { PreviewUi, PreviewCard, PeekUi } from "../ui/popups/preview.slint";
    export { StartUi, StartRow, StartPlace, StartTile } from "../ui/popups/start.slint";
    export { NotifyUi, NoteRow, DayCell, QuickAction } from "../ui/popups/notify.slint";
    export { BannersUi, Banner } from "../ui/popups/banners.slint";
    export { Panel, Bar } from "../ui/panel.slint";
}

use std::sync::Mutex;

/// The shared look of menus and panels (ui/panel.slint): (opacity, corner radius), from the settings.
static LOOK: Mutex<(f32, f32)> = Mutex::new((1.0, 14.0));

/// The settings changed: menus and panels made from now on take the new look.
pub fn set_panel_look(s: &lumbak_core::settings::Settings) {
    *LOOK.lock().unwrap() = (s.panel_opacity.clamp(0.8, 1.0), (s.radius * 0.64).clamp(0.0, 16.0));
}

/// The panel opacity (menus put it on their own background).
pub fn panel_alpha() -> f32 {
    LOOK.lock().unwrap().0
}

/// Give window `ui` the shared look.
pub fn panel<'a, T: slint::ComponentHandle>(ui: &'a T)
where
    Panel<'a>: slint::Global<'a, T>,
{
    let (a, r) = *LOOK.lock().unwrap();
    let p = ui.global::<Panel>();
    p.set_bg(slint::Color::from_argb_u8((a * 255.0).round() as u8, 0x18, 0x1a, 0x22));
    p.set_alpha(a);
    p.set_radius(r);
}
