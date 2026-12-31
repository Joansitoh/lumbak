//! What Windows knows and does: the taskbar, open windows, the tray, notifications, media, sound,
//! keys. Draws nothing.
mod shell;
pub use shell::{banners, bin, buttons, calls, colours, desks, flyouts, fullscreen, icons, notes, programs, recent, rest, start_pins, taskbar, toast, tray, wins};
use shell::open;
mod hardware;
pub use hardware::{awake, brightness, devices, heat, load, memory, outputs, pc, power, quick, radios, status};
mod audio;
use audio::discord;
pub use audio::{levels, media, sessions, talk};
mod input;
pub use input::{clipboard, dialog, drops, eyedrop, keys, methods, pick, typing};
mod net;
pub use net::{ai, back, claude, cng, hello, http, mail, vault, vault_file, vaults};
use net::{antigravity, child, sqlite, vscdb};
mod program;
pub use program::{admin, autostart, install, keeper, migrate, old, own, resume, seek, update};

