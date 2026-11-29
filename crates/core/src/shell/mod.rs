//! Windows' shell: the app windows, the taskbar (hide / restore, the appbar strip), the tray
//! (our own `Shell_TrayWnd`) and "run at startup".
pub mod apps;
pub mod autostart;
pub mod startdata;
pub mod taskbar;
pub mod tray;
