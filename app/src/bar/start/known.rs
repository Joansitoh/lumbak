//! What there is to find, the pins and what is most used: read off the loop, kept while the menu is closed, and gathered as it opens.
use super::*;

/// What the workers have read and nobody has taken in yet.
pub(super) static READ: Mutex<Read> = Mutex::new(Read { index: None, user: None, windows: None });
/// Windows is being asked what its own Start has pinned: if it takes its time, no other worker waits behind.
static ASKING: AtomicBool = AtomicBool::new(false);

pub(super) struct Read {
    /// And what `programs::stamp` said then. None: the one there is still is right.
    index: Option<(u64, Index)>,
    user: Option<String>,
    /// What Windows' own Start has pinned, and what `start_pins::stamp` said then.
    windows: Option<(u64, Vec<(String, String)>)>,
}

/// Those that every Windows has: Windows 10's tiles when nothing is pinned, which would be an empty place.
// ponytail: one of these that was taken off the PC shows until the apps are read; then it is left out.
const USUAL: [&str; 7] = [
    r"shell:AppsFolder\Microsoft.Windows.Explorer",
    r"shell:AppsFolder\MSEdge",
    r"shell:AppsFolder\windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel",
    r"shell:AppsFolder\Microsoft.WindowsStore_8wekyb3d8bbwe!App",
    r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
    r"shell:AppsFolder\Microsoft.WindowsNotepad_8wekyb3d8bbwe!App",
    r"shell:AppsFolder\Microsoft.Paint_8wekyb3d8bbwe!App",
];

impl Start {
    pub fn new(data: PathBuf, tell: [fn(); 2], timing: bool) -> Self {
        let started = Started::load(&data);
        Start { index: Index::default(), stamp: None, windows: None, reading: false, started, data, user: String::new(), pins: Vec::new(), pinned: 0, on_bar: Vec::new(), folding: Default::default(), sizes: Vec::new(), lent: false, near: Default::default(), shows: true, icons: Icons::new(), big: 0, hunt: Default::default(), led: None, tell, timing }
    }

    /// For tests: one that knows no app, and never looks for those of the PC.
    #[cfg(test)]
    pub(in crate::bar) fn of_nobody() -> Self {
        Start { reading: true, ..Start::new(PathBuf::new(), [|| {}, || {}], false) }
    }

    /// The same with these, by key and name.
    #[cfg(test)]
    pub(in crate::bar) fn of_these(apps: impl Iterator<Item = (String, String)>, icons: super::Icons) -> Self {
        let items = apps.map(|(key, name)| lumbak_core::search::Item { name, key, ..Default::default() }).collect();
        Start { index: Index::new(items), stamp: Some(0), icons, ..Start::of_nobody() }
    }

    /// Read what there is to find, if it may have changed, off this thread. `shelved`: and the folders the apps are in,
    /// which only Windows 7's menu has. `windows`: and what Windows' own Start has pinned.
    pub(super) fn read(&mut self, shelved: bool, windows: bool) {
        if std::mem::replace(&mut self.reading, true) {
            return;
        }
        let (known, had, tell, timing) = (self.stamp, self.windows, self.tell[0], self.timing);
        lumbak_core::aside::spawn(move || {
            let begun = Instant::now();
            // (With the folders it is another reading: a change of look asks for it.)
            let stamp = programs::stamp() ^ u64::from(shelved);
            if known != Some(stamp) {
                let mut items = programs::read(shelved);
                if !items.iter().any(|i| i.key.starts_with(PAGE)) {
                    items.extend(usual::pages(crate::lang::spanish()));
                }
                let read = begun.elapsed();
                let index = Index::new(items);
                if timing {
                    let (all, apps) = (index.entries().len(), index.apps().len());
                    eprintln!("start: {apps} apps and {} settings read in {:.1} ms, index of {:.1} KB in {:.1} ms", all - apps, ms(read), index.bytes() as f64 / 1024.0, ms(begun.elapsed() - read));
                }
                // None at all: the shell didn't answer. What was known stays, and it is asked again.
                if !index.apps().is_empty() {
                    READ.lock().unwrap().index = Some((stamp, index));
                }
            }
            tell();
            // (After the apps, and not again until Windows' file is another.)
            if windows && !ASKING.swap(true, Relaxed) {
                let (begun, stamp) = (Instant::now(), start_pins::stamp());
                if let Some(stamp) = stamp.filter(|s| had != Some(*s))
                    && let Some(pins) = start_pins::read()
                {
                    if timing {
                        eprintln!("start: {} apps pinned in Windows' own, read in {:.1} ms", pins.len(), ms(begun.elapsed()));
                    }
                    READ.lock().unwrap().windows = Some((stamp, pins));
                    tell();
                }
                ASKING.store(false, Relaxed);
            }
            if known.is_none() {
                let user = programs::user();
                READ.lock().unwrap().user = Some(user);
                tell();
            }
        });
    }

    /// What stands before all the apps: the pins, and the most used that are not among those that show, a line
    /// of them. Whether a place has another app than it had. (The pins are as the bar's buttons: each folder is one.)
    pub(super) fn gather(&mut self, pins: &[String], chosen: &Settings, line: usize) -> bool {
        self.shows = chosen.start_pins;
        // (Windows 7's list and Vista's are plain ones: each app of a folder has its row.)
        let plain = if matches!(chosen.look, lumbak_core::settings::Look::Windows7 | lumbak_core::settings::Look::WindowsVista) { folders::unfold(pins) } else { Vec::new() };
        let pins = if plain.is_empty() { pins } else { &plain };
        let known = |key: &str| self.index.find(key);
        // Windows 10's has the pins alone, and with none the usual apps; its most used are in its list (`often`).
        self.lent = chosen.look.flat() && pins.is_empty();
        let named = |key: &str| self.named(key);
        let mut now: Vec<(String, String)> = pins.iter().map(|key| named(key)).collect();
        if self.lent {
            now = USUAL.into_iter().filter(|key| self.stamp.is_none() || known(key).is_some()).map(named).collect();
        } else if chosen.start_used && !chosen.look.flat() {
            // One that is no longer there is left out, once that can be told.
            let wanted = |key: &str| !(self.shows && pins.iter().flat_map(|p| folders::inside(p)).any(|p| p.eq_ignore_ascii_case(key))) && (self.stamp.is_none() || known(key).is_some());
            now.extend(self.started.often(line, wanted).into_iter().map(named));
        }
        self.pinned = pins.len();
        let was = std::mem::replace(&mut self.pins, now);
        self.unfold(was);
        let [pins, inside] = &self.folding.was;
        pins.iter().zip(&self.pins).chain(inside.iter().zip(&self.folding.inside)).any(|(a, b)| a.0 != b.0 || folders::is(&a.0) && a.1 != b.1)
    }

    /// That app, or that folder, and what it is called.
    pub(super) fn named(&self, key: &str) -> (String, String) {
        let name = if folders::is(key) { self.folder_name(key) } else { self.index.find(key).map_or_else(|| wins::name(key, None), |i| self.index.entries()[i].name.to_string()) };
        (key.to_string(), name)
    }

    /// The apps started most from the menu, by their place in the index: Windows 10's list has them before all.
    pub(in crate::bar) fn often(&self, most: usize) -> Vec<usize> {
        self.started.often(most, |key| self.index.find(key).is_some()).into_iter().filter_map(|key| self.index.find(key)).collect()
    }

    /// Of those, the ones that show: the pins, and the most used.
    pub(super) fn ahead(&self) -> [Range<usize>; 2] {
        [0..if self.shows { self.pinned } else { 0 }, self.pinned..self.pins.len()]
    }

    /// For a trial with nothing started yet: some of the apps there are, as if they had been. Nothing is written.
    pub fn pretend_used(&mut self) {
        for (n, app) in self.index.apps().iter().step_by(9).take(8).enumerate() {
            (0..8 - n).for_each(|_| self.started.add("", &app.key));
        }
    }

    /// Take in what was read, and what was found of what is typed. If what there is to find is other: whether what is
    /// painted may be called as something else is now.
    pub fn came(&mut self) -> Option<bool> {
        let found = self.found();
        let (index, user) = {
            let mut read = READ.lock().unwrap();
            (read.index.take(), read.user.take())
        };
        self.reading &= found; // (it may have been only that)
        if let Some(user) = user {
            self.user = user;
        }
        self.hunt.only = found && index.is_none();
        let other = index.map(|(stamp, index)| {
            self.index = index;
            self.stamp.replace(stamp).is_some()
        });
        other.or(found.then_some(false))
    }

    /// What Windows' own Start has pinned, if it was read since the last time.
    pub fn windows_came(&mut self) -> Option<Vec<(String, String)>> {
        let (stamp, pins) = READ.lock().unwrap().windows.take()?;
        self.windows = Some(stamp);
        Some(pins)
    }

    /// Those are not wanted: when they are again, they are read again.
    pub fn windows_forgotten(&mut self) {
        self.windows = None;
    }

    /// The menu is closed: of the icons, those of the pins stay for the next time.
    pub fn rest(&mut self) {
        self.call_off();
        self.fold();
        self.icons.arrived();
        let (pins, big) = (&self.pins, self.big);
        self.icons.have.retain(|(app, px, _), _| *px != big && pins.iter().any(|p| folders::inside(&p.0).any(|p| p == app)));
    }

    /// The user's own icons changed (`own_icons`): of that app, or of any.
    pub fn icons_again(&mut self, app: Option<&str>) {
        self.icons.again(|key| app.is_none_or(|app| lumbak_core::own_icons::same(app, &key.0)), self.tell[1]);
    }

    /// Start what [`Ask::Start`] names, and remember what had been typed for it.
    pub fn start(&mut self, key: &str, typed: &str) {
        programs::start(key);
        self.started.add(typed, key);
        self.save();
    }

    /// For who asked for the times (`timing`): the menu is open, or what is typed was searched.
    pub(super) fn opened(&self, begun: Instant) {
        if self.timing {
            eprintln!("start: open in {:.1} ms", ms(begun.elapsed()));
        }
    }

    pub(super) fn searched(&self, text: &str, took: std::time::Duration, painted: usize, begun: Instant) {
        if self.timing {
            eprintln!("start: \"{text}\" searched in {:.0} µs, {painted} painted, {:.1} ms in all", took.as_secs_f64() * 1e6, ms(begun.elapsed()));
        }
    }

    /// Write down what is started, off this thread.
    pub(super) fn save(&self) {
        let (started, data) = (self.started.clone(), self.data.clone());
        lumbak_core::aside::spawn(move || {
            _ = std::fs::create_dir_all(&data);
            if let Err(e) = started.save(&data) {
                eprintln!("lumbak: what was started wasn't written down: {e}");
            }
        });
    }
}

fn ms(t: std::time::Duration) -> f64 {
    t.as_secs_f64() * 1e3
}
