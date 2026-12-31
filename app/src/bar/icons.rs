//! The apps' icons, read on a worker and kept by app and size.
use super::*;

/// An icon as it is asked for: of that app, so many px, and with the look the bar's have (`own_icons`) or as it is.
pub(super) type Key = (String, u32, bool);

/// Every icon asked for so far. One that isn't here yet is read on a worker
/// thread (files, COM: a few ms each), which says so with `WM_ICONS`; until then, and if the app has
/// none, a letter stands in.
pub struct Icons {
    pub(super) have: HashMap<Key, Option<Icon>>,
    pub(super) wanted: Vec<Key>,
    /// Asked for and not here yet.
    pub(super) asked: Vec<Key>,
    /// Those that came in place of another, the last time (`own_icons`).
    pub(super) fresh: Vec<Key>,
    /// How many times they were asked for again: what was read before the last of them no longer counts.
    pub(super) round: u32,
    pub(super) from: Receiver<own_icons::Read>,
    pub(super) to: Sender<own_icons::Read>,
}

impl Icons {
    pub fn new() -> Self {
        let (to, from) = channel();
        Icons { have: HashMap::new(), wanted: Vec::new(), asked: Vec::new(), fresh: Vec::new(), round: 0, from, to }
    }

    /// The app's icon as it is.
    pub fn get(&mut self, app: &str, px: u32) -> Option<&Icon> {
        self.ask(app, px, false)
    }

    /// The same, to be kept.
    pub(super) fn copy(&mut self, app: &str, px: u32) -> Option<Icon> {
        self.get(app, px).map(|p| Icon { w: p.w, h: p.h, bgra: p.bgra.clone() })
    }

    /// And with the look the user gave the bar's: only for the bar's own apps and folders.
    pub fn dressed(&mut self, app: &str, px: u32) -> Option<&Icon> {
        if folding::is(app) { self.folder(app, px) } else { self.ask(app, px, true) }
    }

    pub(super) fn ask(&mut self, app: &str, px: u32, dressed: bool) -> Option<&Icon> {
        // (What has no sender; and the place of what is being dragged in is empty.)
        if app.is_empty() || app == COMING {
            return None;
        }
        let key = (app.to_string(), px, dressed);
        if !self.have.contains_key(&key) {
            self.have.insert(key.clone(), None);
            self.wanted.push(key.clone());
            self.asked.push(key.clone());
        }
        self.have[&key].as_ref()
    }

    /// Whether that one, asked for, is still being read; or any that a folder's may be made of. (If not, and there is none,
    /// the app has none.)
    pub(super) fn waits(&self, app: &str, px: u32, dressed: bool) -> bool {
        self.asked.iter().any(|a| (a.1, a.2) == (px, dressed) && (a.0 == folding::own(app) || folding::is(app) && folding::inside(app).any(|one| a.0 == one)))
    }

    /// Read what was asked for and isn't here, off this thread. `tell` runs there after each one.
    pub fn fetch(&mut self, tell: fn()) {
        if self.wanted.is_empty() {
            return;
        }
        let (wanted, round, to) = (std::mem::take(&mut self.wanted), self.round, self.to.clone());
        lumbak_core::aside::spawn(move || {
            unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
            for key in wanted {
                let app = key.0.clone();
                let icon = own_icons::read(&key.0, key.1, key.2);
                if to.send(own_icons::Read { round, again: false, key, icon }).is_err() {
                    break;
                }
                tell();
                if !folding::is(&app) && !lumbak_core::mail::marks::is(&app) {
                    wins::name(&app, None); // known by the time a menu says it
                }
            }
        });
    }

    /// Take in what the worker read. True if any icon came or is another, or one is now known not to be.
    pub fn arrived(&mut self) -> bool {
        let mut any = false;
        self.fresh.clear();
        for own_icons::Read { again, key, icon, .. } in self.from.try_iter().filter(|r| r.round == self.round) {
            any |= !self.have.contains_key(&key);
            self.asked.retain(|a| *a != key);
            if !own_icons::same(self.have.get(&key).and_then(Option::as_ref), icon.as_ref()) {
                any = true;
                self.fresh.extend(again.then(|| key.clone()));
            }
            self.have.insert(key, icon);
        }
        any
    }
}
