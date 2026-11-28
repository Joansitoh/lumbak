//! lumbak's backend, shared by the native dock (native/) and the Tauri app (src-tauri/).
//! Nothing here knows about a UI: producers push [`bus::Event`]s to whatever [`bus::Sink`] the
//! frontend installed, and the former Tauri commands are plain (blocking) functions.
pub mod ai;
pub mod apps;
pub mod audio;
pub mod autostart;
pub mod bus;
pub mod media;
pub mod secrets;
pub mod settings;
pub mod sound;
pub mod system;
pub mod taskbar;
pub mod tray;
pub mod wallpaper;
pub mod watch;
pub mod weather;
