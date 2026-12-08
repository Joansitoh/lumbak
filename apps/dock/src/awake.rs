//! Keep awake ("No suspender"): the PC kept from sleeping and the screen from turning off, as
//! PowerToys Awake does. Session state the dock owns, not a setting: every run starts with it off,
//! like Windows' own requests. Turned on and off from the bar's menu (menu `Cmd::Switch`) and the
//! battery icon's "awake" click; while on, the tray shows its cup (tray.rs), whose click turns it off.
//! Each change shows the on-screen indicator (popups/osd.rs, `osdToggles`).
//! The request belongs to the thread that makes it (`toggles::keep_awake`): this is the UI
//! thread's, which lives as long as the dock, and it ends with it.
use lumbak_core::sources::toggles;
use std::cell::Cell;

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
}

/// Kept awake now (always false off the UI thread).
pub fn on() -> bool {
    ON.get()
}

/// UI thread only.
pub fn set(on: bool) {
    if ON.replace(on) != on {
        toggles::keep_awake(on, true);
        crate::popups::osd::post(crate::popups::osd::Note::Toggle(crate::popups::osd::Kind::Awake, on));
    }
}

pub fn toggle() {
    set(!on());
}
