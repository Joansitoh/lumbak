//! General's own (ui/settings/general.slint) and the updates (ui/settings/updates.slint): Windows'
//! Run value, the update check and the install of an update or a reinstall (lumbak-core's
//! `update`), restarting and quitting the bar, the
//! reset. Slow work runs on threads; their answers come back through inboxes.
use super::cfg::Store;
use crate::ui::{General, SettingsUi, Updates};
use crate::widgets::Inbox;
use lumbak_core::settings::{self, Settings};
use lumbak_core::shell::{autostart, dock};
use lumbak_core::update::{self, Update};
use slint::{ComponentHandle, Timer, TimerMode, Weak};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

/// This build's version (build.rs: the one CI stamps, as the installer's).
pub const VERSION: &str = env!("LUMBAK_VERSION");

/// How an install goes, from its thread.
enum Install {
    /// Bytes so far, of this many (None: unknown).
    Download(u64, Option<u64>),
    Installing,
    /// The installer is done: lumbak and Settings start again on the new version.
    Done,
    Failed,
}

#[derive(Default)]
struct State {
    /// The channel the last check was for (a reply for another one is dropped).
    nightly: Option<bool>,
    found: Option<Update>,
    /// The reset armed, and its timer.
    reset_t: Option<Timer>,
}

pub struct GeneralPage {
    ui: Weak<SettingsUi>,
    store: Store,
    st: Rc<RefCell<State>>,
    autostart: Inbox<bool>,
    checked: Inbox<(bool, Result<Option<Update>, String>)>,
    install: Inbox<Install>,
    restarted: Inbox<bool>,
}

/// The bar's exe: this one (Settings is `lumbak.exe --settings`).
fn exe() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}

impl GeneralPage {
    pub fn new(ui: &SettingsUi, store: &Store) -> Self {
        let p = GeneralPage {
            ui: ui.as_weak(),
            store: store.clone(),
            st: Default::default(),
            autostart: Inbox::new(),
            checked: Inbox::new(),
            install: Inbox::new(),
            restarted: Inbox::new(),
        };
        let g = ui.global::<General>();
        g.set_dev(cfg!(debug_assertions));
        g.set_autostart(autostart::autostart_get(&exe()));
        let u = ui.global::<Updates>();
        u.set_version(VERSION.into());

        // Off the UI thread: it registers the "at log on" task (Task Scheduler, COM). The switch
        // shows the registry's state after, whatever happened.
        let inbox = p.autostart.clone();
        g.on_set_autostart(move |on| {
            let inbox = inbox.clone();
            std::thread::spawn(move || {
                if let Err(e) = autostart::autostart_set(&exe(), on) {
                    eprintln!("settings: start with Windows: {e}");
                }
                inbox.put(autostart::autostart_get(&exe()));
            });
        });

        let (store, inbox, weak) = (p.store.clone(), p.restarted.clone(), p.ui.clone());
        g.on_restart(move || {
            store.flush(true);
            if let Some(ui) = weak.upgrade() {
                ui.global::<General>().set_restarting(true);
                ui.global::<General>().set_restart_failed(false);
            }
            let inbox = inbox.clone();
            // Close the bar (it gives the shell back, 5 s at most) and start it again.
            std::thread::spawn(move || {
                let bar = dock::stop().flatten().filter(|e| e.exists()).unwrap_or_else(exe);
                inbox.put(std::process::Command::new(bar).spawn().is_ok());
            });
        });

        let (store, st, weak) = (p.store.clone(), p.st.clone(), p.ui.clone());
        g.on_reset(move || {
            let Some(ui) = weak.upgrade() else { return };
            let g = ui.global::<General>();
            let armed = st.borrow_mut().reset_t.take().is_some();
            if armed {
                // A fresh install's (the defaults plus the tray clock), in the same language.
                let lang = store.current().lang;
                store.replace(Settings { lang, ..settings::parse(None) });
                g.set_armed(false);
                return;
            }
            g.set_armed(true);
            let (weak, st2) = (weak.clone(), st.clone());
            let t = Timer::default();
            t.start(TimerMode::SingleShot, Duration::from_secs(3), move || {
                st2.borrow_mut().reset_t = None;
                if let Some(ui) = weak.upgrade() {
                    ui.global::<General>().set_armed(false);
                }
            });
            st.borrow_mut().reset_t = Some(t);
        });

        // "Quit lumbak": the bar goes (it gives the taskbar back), then this window.
        let store = p.store.clone();
        g.on_quit(move || {
            store.flush(true);
            dock::close();
            lumbak_core::shell::taskband::give_back(); // for good: Explorer's taskbar gets its badges back
            std::process::exit(0);
        });

        let me = p.clone_parts();
        u.on_check(move || me.check());
        let me = p.clone_parts();
        u.on_update(move || {
            let url = me.st.borrow().found.as_ref().map(|f| f.url.clone());
            if let Some(url) = url {
                me.install("update", move || Ok(url));
            }
        });
        let me = p.clone_parts();
        u.on_reinstall(move || {
            let nightly = me.store.current().nightly();
            me.install("reinstall", move || update::reinstall_url(VERSION, nightly));
        });

        // Checked when Settings opens (not a dev build's: it's always behind).
        if !cfg!(debug_assertions) {
            p.check();
        }
        p
    }

    fn clone_parts(&self) -> Self {
        GeneralPage {
            ui: self.ui.clone(),
            store: self.store.clone(),
            st: self.st.clone(),
            autostart: self.autostart.clone(),
            checked: self.checked.clone(),
            install: self.install.clone(),
            restarted: self.restarted.clone(),
        }
    }

    /// Ask GitHub Releases for a newer lumbak on the chosen channel.
    fn check(&self) {
        let nightly = self.store.current().nightly();
        self.st.borrow_mut().nightly = Some(nightly);
        if let Some(ui) = self.ui.upgrade() {
            ui.global::<Updates>().set_checking(true);
        }
        let inbox = self.checked.clone();
        std::thread::spawn(move || inbox.put((nightly, update::check(VERSION, nightly))));
    }

    /// Download the installer `url` gives (the button fills), then run it with no window: it
    /// closes lumbak and Settings, installs, and starts them again.
    fn install(&self, who: &str, url: impl FnOnce() -> Result<String, String> + Send + 'static) {
        let Some(ui) = self.ui.upgrade() else { return };
        let u = ui.global::<Updates>();
        if u.invoke_running() {
            return;
        }
        self.store.flush(true);
        u.set_who(who.into());
        u.set_phase("download".into());
        u.set_share(0.0);
        let inbox = self.install.clone();
        std::thread::spawn(move || {
            let run = || -> Result<bool, String> {
                let url = url()?;
                // One message per percent (per 256 KB with no total): the button redraws, no more.
                let mut last = u64::MAX;
                let path = update::download(&url, |done, total| {
                    let step = total.map_or(done >> 18, |t| done * 100 / t.max(1));
                    if step != last {
                        last = step;
                        inbox.put(Install::Download(done, total));
                    }
                })?;
                inbox.put(Install::Installing);
                let status = update::run_installer(&path)?.wait().map_err(|e| e.to_string())?;
                Ok(status.success())
            };
            inbox.put(match run() {
                // Still alive: the installer didn't close us (a dev build): done anyway.
                Ok(true) => Install::Done,
                Ok(false) | Err(_) => Install::Failed,
            });
        });
    }

    /// The settings changed: a new channel is checked again.
    pub fn changed(&self, s: &Settings) {
        let nightly = s.nightly();
        let asked = self.st.borrow().nightly;
        if asked.is_some_and(|n| n != nightly) && !cfg!(debug_assertions) {
            self.check();
        }
    }

    /// The threads' answers.
    pub fn frame(&self) {
        let Some(ui) = self.ui.upgrade() else { return };
        if let Some(on) = self.autostart.take() {
            ui.global::<General>().set_autostart(on);
        }
        if let Some(ok) = self.restarted.take() {
            let g = ui.global::<General>();
            g.set_restarting(false);
            g.set_restart_failed(!ok);
        }
        if let Some((nightly, r)) = self.checked.take() {
            let u = ui.global::<Updates>();
            u.set_checking(false);
            if self.st.borrow().nightly == Some(nightly) {
                u.set_done(true);
                u.set_failed(r.is_err());
                let found = r.ok().flatten();
                u.set_found(found.as_ref().map(|f| f.version.clone()).unwrap_or_default().into());
                u.set_found_nightly(found.as_ref().is_some_and(|f| f.nightly));
                self.st.borrow_mut().found = found;
            }
        }
        if let Some(i) = self.install.take() {
            let u = ui.global::<Updates>();
            match i {
                Install::Download(done, total) => u.set_share(total.map_or(-1.0, |t| (done as f32 / t.max(1) as f32).min(1.0))),
                Install::Installing => u.set_phase("install".into()),
                Install::Done => std::process::exit(0),
                Install::Failed => {
                    u.set_phase("failed".into());
                    u.set_share(-1.0);
                }
            }
        }
    }
}
