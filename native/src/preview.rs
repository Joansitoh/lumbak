//! P6 — window previews and peek (today: none). P6 owns this file: after `previewDelay` ms of
//! hover (a `slint::Timer`, no polling) show a `platform::Layered` popup over the tile with live
//! DWM thumbnails of the app's windows (port src-tauri/src/preview.rs: DwmRegisterThumbnail onto
//! the popup's HWND); hovering a thumbnail peeks (dim overlay + full-size thumbnail) when
//! `settings.peek`. Close when the pointer leaves both tile and popup (WM_MOUSELEAVE, no polling).
use crate::apps::Apps;

/// The pointer is over app tile `i` of dock `dock` (`apps.view(dock)[i]`) now (None: over no tile / left the dock).
pub fn hover(_apps: &Apps, _dock: &str, _i: Option<usize>) {}
