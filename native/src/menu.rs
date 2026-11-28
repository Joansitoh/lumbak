//! P6 — lumbak's context menus (today: none). P6 owns this file: one `platform::Layered` popup
//! (created once, hidden), drawn by a `ui/menu.slint` component, placed at the pointer inside its
//! monitor, opening upwards for a bottom dock; items as in src/lib/menu.ts and +page.svelte
//! (pin / unpin, close window(s), new window, settings). It takes the focus while open
//! (SwitchToThisWindow) and closes on losing it.
use crate::apps::Apps;

/// Right click on app tile `i`.
pub fn app_menu(_apps: &Apps, _i: usize) {}
