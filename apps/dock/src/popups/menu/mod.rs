//! P6 — lumbak's context menus (src/lib/menu.ts + the `*Menu` functions of +page.svelte +
//! src/routes/menu). The items are built by pure functions ([`app_items`], [`start_items`],
//! [`dock_items`], [`widget_items`]); each carries a [`Cmd`] that app.rs runs on pick.
//!
//! One `Layered` window ([`MenuUi`]), made on open and dropped on close. Unlike every other
//! popup it takes the focus: that gives it the keyboard, and losing the activation
//! (`Msg::Deactivate`: a click anywhere else, Alt+Tab...) closes it, with no hook and no polling.
//! Clicks on the dock itself don't move the focus (it is NOACTIVATE): app.rs closes it then.
// ponytail: a click on another program's never-activating window (an on-screen keyboard, another
// overlay) leaves the menu up; tray.rs' mouse hook, while open, would cover that if it matters.
//!
//! The dock's quick toggles (position, style, shape, magnification, the Start separator, a
//! widget's place) are `Cmd::Set`: written to settings.json right away (`settings::update`), and
//! the menu stays open with the switch / choice moving. A widget's group edits (order, join /
//! leave, removal) are `Cmd::Set` too, but close the menu (its rows no longer fit).
mod items;
mod window;

pub use items::*;
pub use window::*;
