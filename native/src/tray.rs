//! P4 — the notification area in the dock. Today: nothing (no tray window is created, so the
//! installed lumbak / Explorer keep the icons).
//! P4 owns this file: `lumbak_core::tray::start()` when `shell` (NEVER with --dev-overlay: it
//! would take Shell_TrayWnd from the running app), icons from `tray::tray_icons()` on
//! `Event::Tray` (decode to `slint::Image`, cache by key), clicks via `tray::tray_click`, the
//! chevron + hidden-icons panel (its own `platform::Layered` popup window, not a taller dock),
//! pins/order in `settings::DockState`. Replace core tray.rs's 1 s re-topmost poll with
//! re-topmosting on the events that need it. `lumbak_core::tray::stop()` already runs on exit.
pub struct Tray;

impl Tray {
    pub fn new(_shell: bool) -> Self {
        Tray
    }

    /// `Event::Tray`: icons were added, changed or removed.
    pub fn on_changed(&mut self) {}
}
