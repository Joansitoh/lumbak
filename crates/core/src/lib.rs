//! What can be decided without Windows: settings, the looks, layout arithmetic, spring models,
//! parsers. Everything here has tests.

mod apps;
pub use apps::{buttons, calls, cover, folder_face, folders, icon_look, icon_packs, own_icons, resume, squircle, titles, wins};
mod layout;
pub use layout::{drawer, edge, fit, flat, hide, hook, melt, order, stem};
mod looks;
pub use looks::{accent, action_center, aero, charm, mac, theme, tiles, tint};
mod menu;
pub use menu::{blocks, files, listing, offers, search, start_pins, todo, usual};
mod says;
pub use says::{banners, code, devices, load, lyrics, pill, played, sounds, sources, stacks, talk, timer, toast, waves};
mod panels;
pub use panels::{agenda, calc, field, month, notes, page, panel, quick, subview};
mod switcher;
pub use switcher::{choose, deck, keys, rolled, shortcut, switch, task_view};
mod program;
pub use program::{admin, carry, install, migrate, names, own, report, settings, state, store, update};
mod base;
pub use base::{aside, back, json, line_up, spring, svg};
pub mod lumbi;
pub use lumbi::{alive, gesture, route};
pub mod ai;
pub mod mail;
pub mod vault;

/// What that holds, once it is our turn. A panic elsewhere doesn't keep it for good: each change is whole, so what is there is right.
pub fn held<T>(what: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    what.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
