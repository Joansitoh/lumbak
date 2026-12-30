//! What Windows knows and does: the taskbar, open windows, the tray, notifications, media, sound,
//! keys. Draws nothing.
mod shell;
pub use shell::{banners, bin, buttons, calls, colours, desks, flyouts, fullscreen, icons, notes, programs, recent, rest, start_pins, taskbar, toast, tray, wins};
use shell::open;
mod hardware;
pub use hardware::{awake, brightness, devices, heat, load, memory, outputs, pc, power, quick, radios, status};
mod audio;
use audio::{dictate, discord, sound};
pub use audio::{ear, here, levels, live, media, sessions, talk};
mod input;
pub use input::{clipboard, dialog, drops, eyedrop, hands, keys, pick, typing};
mod net;
pub use net::{ai, back, brain, claude, cng, hello, http, lumbi, mail, stream, vault, vault_file, vaults};
use net::{antigravity, socket, sqlite, vscdb};
mod program;
pub use program::{admin, autostart, install, keeper, migrate, old, own, resume, seek, update};

