//! What the program is started with, read once. (What only a build for trying it knows, `--fake-…`, is in `trial/plays.rs`.)
//!
//!   lumbak                 from its place: beside the real taskbar, above it: takes nothing over. From anywhere else, with
//!                           no flag at all: offers to install itself there (see `install`)
//!   lumbak --install, --uninstall [--quiet] [--trial]   the same without being opened, and removing it; `--quiet` asks nothing,
//!                           `--trial` only says on stderr what it would do
//!   lumbak --take          is the taskbar: hides Windows' and gives it back on the way out
//!   lumbak --restore       gives Windows' taskbar and its banners back if a run left them hidden, and ends
//!   lumbak --migrate [--trial] [--over] [--from <folder>] [--data <folder>]   brings the settings and the pins of the old lumbak (v1),
//!                           says what went over and what didn't, by kinds and numbers, and ends. Never over settings there are here,
//!                           but with `--over`; with `--trial` it only says what it would do. `--from`: another folder than v1's own, which is
//!                           only read (see `migrate`, and `docs/MIGRATE.md`)
//!   [--quit-after <seconds>] [--timing] [--data <folder>] [--settings [<page>]] [--lift <px>]   (from the bar's edge, whichever of
//!                           the four `position` says; the page by its place down the side, from 0: 3 is Icons, 4 Widgets, 8 Performance)
//!   --not-main              with `--trial`: no bar on the main monitor, only on the others, for a PC whose main monitor is in use
//!   --trial                 nothing done in the quick settings reaches the PC; the menu takes no keyboard, and only Settings, the pins, the icon and a widget's do anything in it: the
//!                           rest is said on stderr. For trying it on a PC somebody is using
//!   --still                 the waves of what is playing don't move, and nothing is listened to: for measuring rest
use crate::*;
use trial::plays::Plays;

pub struct Args {
    pub all: Vec<String>,
    /// Where all is written: ours, not v1's `%APPDATA%\lumbak`.
    pub data: PathBuf,
    /// This is the taskbar; nothing real is reached (a made-up run is a trial); and the first without the second.
    pub take: bool,
    pub trial: bool,
    pub real: bool,
    /// The copy installed as the taskbar: one somewhere else, with data of its own, or built for trying, is not it. Only that one
    /// starts with Windows, updates itself, and asks what to do with what the old lumbak left.
    pub placed: bool,
    pub timing: bool,
    pub still: bool,
    pub quit_after: Option<f32>,
    pub plays: Plays,
}

impl Args {
    /// None: there is nothing to run, all is said and done.
    pub fn read() -> Option<Args> {
        let mut args = Args { all: std::env::args().collect(), data: PathBuf::new(), take: false, trial: false, real: false, placed: false, timing: false, still: false, quit_after: None, plays: Plays::NONE };
        let made_up = args.all.iter().any(|a| a.starts_with("--fake-"));
        if !cfg!(trials) && made_up {
            eprintln!("lumbak: what is made up is only in the builds for trying it (cargo build --profile quick)");
            return None;
        }
        args.plays = Plays::of(&args);
        let demo = args.plays().demo;
        if demo && args.no_data() {
            eprintln!("--fake-lumbi needs a --data folder");
            return None;
        }
        args.quit_after = args.after("--quit-after").and_then(|s| s.parse::<f32>().ok()).or(demo.then_some(lumbi::TRIAL));
        args.data = args.after("--data").map(PathBuf::from).unwrap_or_else(lumbak_core::store::default_dir);
        lumbak_platform::here::keep_in(&args.data);
        if args.has("--restore") {
            banners::restore(&args.data);
            taskbar::restore(&args.data);
            return None;
        }
        if let Some(folder) = args.faked("--fake-update") {
            // (The channel of the settings only when they are a trial's: the user's are not looked at.)
            let channel = if args.has("--data") { Settings::load(&args.data).update_channel } else { settings::Channel::default() };
            std::process::exit(!update::rehearse(std::path::Path::new(folder), channel) as i32);
        }
        (args.take, args.trial, args.timing, args.still) = (args.has("--take"), args.has("--trial") || made_up, args.has("--timing"), args.has("--still"));
        if args.fake("--fake-moved") && args.no_data() {
            eprintln!("--fake-moved needs a --data folder: that it was seen is written down");
            return None;
        }
        if args.fake("--fake-welcome") && args.no_data() {
            eprintln!("--fake-welcome needs a --data folder: what is chosen in the tour is written down");
            return None;
        }
        own::begin(args.fake("--fake-own"));
        // Alt+Tab is taken only by the copy that is the taskbar, and never by a trial, whatever the settings say.
        args.real = args.take && !args.trial;
        args.placed = args.real && !args.has("--data") && !cfg!(debug_assertions) && lumbak_platform::install::roots().is_ok_and(|roots| lumbak_platform::install::in_place(&roots));
        let migrating = args.has("--migrate");
        // One at a time (the handle lives as long as the process), but for those that are not the taskbar and have a folder of their
        // own: several of those may run beside each other and beside the real one. (And for only telling what a migration
        // would do: that writes nothing. One that does write waits for the bar to be closed, which has it all in its memory.)
        if (args.real || !args.has("--data")) && !(migrating && args.trial) && (unsafe { CreateMutexW(None, false, &lumbak_platform::install::only_one()) }.is_err() || unsafe { GetLastError() } == ERROR_ALREADY_EXISTS) {
            eprintln!("lumbak: already running");
            if migrating {
                std::process::exit(1);
            }
            return None;
        }
        if migrating {
            std::process::exit(!migrate::main(args.after("--from").map(PathBuf::from), &args.data, args.has("--over"), args.trial) as i32);
        }
        Some(args)
    }

    pub fn all(&self) -> &[String] {
        &self.all
    }

    pub fn has(&self, flag: &str) -> bool {
        self.all.iter().any(|a| a == flag)
    }

    pub fn after(&self, flag: &str) -> Option<&String> {
        self.all.iter().position(|a| a == flag).and_then(|i| self.all.get(i + 1))
    }

    /// No folder of its own was given, or only its flag.
    pub fn no_data(&self) -> bool {
        self.after("--data").is_none_or(|path| path.is_empty() || path.starts_with("--"))
    }

    /// Where what is chosen, pinned and seen is written down. None in a trial with no folder of its own.
    pub fn keep(&self) -> Option<PathBuf> {
        (!self.trial || self.has("--data")).then(|| self.data.clone())
    }

    // What is made up for trying the program isn't in the one that ships (`build.rs`), and a constant is what leaves it out: there these
    // three are one.

    #[inline(always)]
    pub fn fake(&self, flag: &str) -> bool {
        cfg!(trials) && self.has(flag)
    }

    #[inline(always)]
    pub fn faked(&self, flag: &str) -> Option<&String> {
        if cfg!(trials) { self.after(flag) } else { None }
    }

    #[inline(always)]
    pub fn plays(&self) -> Plays {
        if cfg!(trials) { self.plays } else { Plays::NONE }
    }
}
