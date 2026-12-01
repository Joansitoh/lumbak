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
}
