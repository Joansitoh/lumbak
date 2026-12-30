//! What the Start menu finds: the apps and the pages of Windows' settings from its index, at once; and, as it comes, what
//! is looked for as one types (`lumbak_platform::seek`): files, folders and the settings inside a page.
//!
//! Whoever looks is there while something is typed, and goes with the menu, as does all that it found.
use lumbak_core::line_up::LineUp;
use super::*;
use crate::bar::sheet::seek;
use lumbak_core::files::{self, Search};
use lumbak_core::search::{self, Hit};
use lumbak_platform::keeper::Keeper;
use lumbak_platform::seek::{Found, Options, Seeker};

/// Where the numbers of what was found so begin: what is in the index has those before, however many it has.
const MORE: usize = 1 << 24;

/// What is known besides the index, while the menu is open.
#[derive(Default)]
pub(super) struct Hunt {
    /// Where to look. None: nowhere, as in every test that doesn't say.
    places: Option<Options>,
    /// Who keeps the list of the user's folders, if there are any: it is there with the menu closed too.
    keeper: Option<Keeper>,
    seeker: Option<Seeker>,
    /// What it was last asked for.
    asked: String,
    /// It has more to say of that.
    looking: bool,
    /// All that it found since the menu opened. A thing keeps its number, by which what is painted is known.
    all: Vec<Entry>,
    settings: Vec<Hit>,
    files: Vec<Hit>,
    /// lumbak's own options, once something is typed ([`Start::has_ours`]).
    ours: Option<Vec<seek::Found>>,
    /// The last time all had been looked at, there was nothing.
    none: bool,
    /// What came last was only its answer: the apps are the ones there were.
    pub(super) only: bool,
}

/// How the key of one of lumbak's own options begins: it goes as a page of the settings, which it is. Its place among them follows.
const OURS: &str = "page:lumbak:";
/// How many of them show at most.
const FEW: usize = 4;

impl Hunt {
    /// Those things have a number from now on, the one they had if they were there.
    fn number(&mut self, some: Vec<(Hit, Entry)>) -> Vec<Hit> {
        some.into_iter().map(|(hit, entry)| {
            let at = self.all.iter().position(|known| known.key.eq_ignore_ascii_case(&entry.key)).unwrap_or_else(|| {
                self.all.push(entry);
                self.all.len() - 1
            });
            Hit { at: MORE + at, ..hit }
        }).collect()
    }
}

impl Start {
    /// With the first letter: lumbak's own options, to be found too.
    pub fn has_ours(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        if self.hunt.ours.is_none() { self.hunt.ours = Some(seek::known(painter, chosen)?); }
        Ok(())
    }

    /// The best of them for what is typed.
    fn ours(&mut self, typed: &str) -> Vec<Hit> {
        let Some(ours) = &self.hunt.ours else { return Vec::new() };
        let items = seek::named(ours, typed).into_iter().take(FEW).map(|n| {
            let (name, sign, folder) = ours[n].told();
            search::Item { name: name.into(), key: format!("{OURS}{n}"), sign, folder, ..Default::default() }
        });
        let found = search::best(typed, items.collect(), &self.started, FEW, true).into_iter().map(|(hit, item)| (hit, item.into())).collect();
        self.hunt.number(found)
    }

    /// That is one of them: the settings open there, on that monitor, once this is over ([`Start::led`]).
    pub fn leads(&mut self, key: &str, monitor: RECT) -> bool {
        let to = key.strip_prefix(OURS).and_then(|n| self.hunt.ours.as_ref()?.get(n.parse::<usize>().ok()?).cloned());
        self.led = to.map(|to| (to, monitor));
        self.led.is_some()
    }

    pub fn led(&mut self) -> Option<(seek::Found, RECT)> {
        self.led.take()
    }

    /// Look in those places from now on. (Never told, only in the index: so are the tests.)
    pub fn look_in(&mut self, search: &Search) {
        let mut places = Options { search: search.clone(), data: self.data.clone() };
        // (A trial with no folder of its own writes nothing in the user's.)
        if crate::TRIAL.load(Relaxed) && self.data == lumbak_core::store::default_dir() {
            places.search.folders.clear();
        }
        let places = Some(places);
        if self.hunt.places == places {
            return;
        }
        self.hunt.seeker = None; // (it may have the list, that another is to take the place of)
        let of = |places: &Option<Options>| places.as_ref().map(|p| (p.search.folders.clone(), p.search.leave_out.clone(), p.search.hidden));
        let mut keeper = self.hunt.keeper.take();
        if of(&self.hunt.places) != of(&places) {
            drop(keeper.take()); // (before there is another, which writes the same file)
            keeper = places.as_ref().and_then(|p| Keeper::new(&p.data, &p.search));
        }
        self.hunt = Hunt { places, keeper, ..Hunt::default() };
    }

    /// The menu is closed: whoever looks goes, with all that it found.
    pub(super) fn call_off(&mut self) {
        self.hunt = Hunt { places: self.hunt.places.take(), keeper: self.hunt.keeper.take(), ..Hunt::default() };
    }

    /// What has that number: a place in the index, or one of those found besides.
    pub(super) fn entry(&self, i: usize) -> &Entry {
        if i >= MORE { &self.hunt.all[i - MORE] } else { &self.index.entries()[i] }
    }

    /// What a click on it asks for. (A file is opened, and that is written down nowhere.)
    pub(super) fn opens(&self, i: usize) -> Ask {
        let entry = self.entry(i);
        if entry.file() { Ask::File(entry.key.to_string()) } else { Ask::Start(entry.key.to_string()) }
    }

    /// What to say after its name in a list of what was found: where a file is; that a setting is one, as its name alone may be an app's.
    pub(super) fn tag<'a>(&'a self, i: usize, setting: &'a str) -> &'a str {
        match self.entry(i) {
            entry if entry.file() => &entry.folder,
            entry if entry.key.starts_with(OURS) => "lumbak",
            entry if entry.page() => setting,
            _ => "",
        }
    }

    /// Whether there is still an answer to come.
    pub(super) fn looking(&self) -> bool {
        self.stamp.is_none() || self.hunt.looking
    }

    /// With nothing found, whether that can be said. (While what is typed goes on finding nothing, it stays said.)
    pub(super) fn knows(&self) -> bool {
        self.stamp.is_some() && (!self.hunt.looking || self.hunt.none)
    }

    /// Until it can.
    pub(super) fn waiting(&self) -> &'static str {
        if self.stamp.is_some() { crate::say("Searching", "Buscando") } else { crate::say("Reading your apps", "Leyendo tus aplicaciones") }
    }

    /// Whether only what is found is news, and not the apps.
    pub(super) fn only_found(&self) -> bool {
        self.hunt.only
    }

    /// The best `most` for what is typed, best first, by their numbers. What isn't in the index is asked for, and comes
    /// later ([`Start::came`]); until then what was there stays, as far as it still is what is typed.
    pub(super) fn results(&mut self, typed: &str, most: usize) -> Vec<usize> {
        if typed.trim() != self.hunt.asked {
            self.hunt.asked = typed.trim().to_string();
            self.seek();
        }
        let mut things: Vec<(Hit, bool)> = self.index.ranked(typed, &self.started, most).into_iter().map(|hit| (hit, self.entry(hit.at).page())).collect();
        let named = |i: usize, name: &str| self.entry(i).name.eq_ignore_ascii_case(name);
        let more: Vec<Hit> = self.hunt.settings.iter().filter(|hit| !things.iter().any(|t| t.1 && named(t.0.at, &self.entry(hit.at).name))).copied().collect();
        // (A shortcut to an app that is there is that app once more.)
        let twice = |hit: &&Hit| files::shortcut(&self.entry(hit.at).key) && things.iter().any(|t| named(t.0.at, &self.entry(hit.at).name));
        let files: Vec<Hit> = self.hunt.files.iter().filter(|hit| !twice(hit)).copied().collect();
        things.extend(more.into_iter().chain(self.ours(typed)).map(|hit| (hit, true)));
        things.line_up_by_key(|t| std::cmp::Reverse(t.0.counts)); // (of two as good, the index's stay first)
        let shown = search::blend(&things, &files, most);
        self.hunt.none = shown.is_empty() && self.knows();
        shown
    }

    fn seek(&mut self) {
        let hunt = &mut self.hunt;
        let words = search::fold(&hunt.asked);
        let all = &hunt.all;
        let still = |hit: &Hit| !words.is_empty() && { let name = search::fold(&all[hit.at - MORE].name); words.split_whitespace().all(|w| name.contains(w)) };
        hunt.settings.retain(still);
        hunt.files.retain(still);
        hunt.looking = false;
        if let Some(places) = hunt.places.as_ref().filter(|_| !words.is_empty()) {
            let (started, tell) = (&self.started, self.tell[0]);
            let keeper = &hunt.keeper;
            let begin = || {
                keeper.iter().for_each(Keeper::looked);
                Seeker::new(places.clone(), started.clone(), tell)
            };
            hunt.seeker.get_or_insert_with(begin).ask(&hunt.asked);
            hunt.looking = true;
        }
    }

    /// Take in what was found, if there is news of what was last asked for.
    pub(super) fn found(&mut self) -> bool {
        let found = self.hunt.seeker.as_ref().and_then(Seeker::found).filter(|found| found.typed == self.hunt.asked);
        found.map(|found| self.take_in(found)).is_some()
    }

    fn take_in(&mut self, found: Found) {
        let hunt = &mut self.hunt;
        let (settings, files) = (hunt.number(found.settings), hunt.number(found.files));
        // (An answer that isn't whole takes nothing away.)
        if !found.more || !files.is_empty() {
            hunt.files = files;
        }
        (hunt.settings, hunt.looking) = (settings, found.more);
    }

    /// Those files are there for whoever types, in a test: each by its path, and whether it is a folder.
    #[cfg(test)]
    pub(super) fn pretend_found(&mut self, typed: &str, paths: &[(&str, bool)]) {
        let items = paths.iter().map(|&(path, folder)| {
            let kind = if folder { search::Kind::Folder } else { search::Kind::File };
            search::Item { name: files::title(path).into(), folder: files::place(path), key: path.into(), kind, ..Default::default() }
        });
        let files = search::best(typed, items.collect(), &self.started, 24, false).into_iter().map(|(hit, item)| (hit, item.into())).collect();
        self.hunt.asked = typed.into();
        self.take_in(Found { typed: typed.into(), settings: Vec::new(), files, more: false });
        self.hunt.only = true;
    }
}

/// What takes the light when what is found changed under it: what the user had gone to, if it is still there. (What was lit by
/// itself, the first, gives way to whatever is first now.)
pub(super) fn gone_to(places: &[Place], lit: Option<usize>) -> Option<Key> {
    let first = places.iter().position(Place::can_be_chosen);
    lit.filter(|lit| Some(*lit) != first).and_then(|lit| Some(places.get(lit)?.key))
}

pub(super) fn again(places: &[Place], key: Option<Key>) -> Option<usize> {
    let key = key?;
    places.iter().position(|p| p.key == key)
}

/// What the icon of that is asked by: an app's key; of most files, their kind, for which nothing is read of them; and the path of
/// those that have one of their own.
pub(super) fn pictured(entry: &Entry) -> String {
    let path = &*entry.key;
    let end = path.rsplit('\\').next().and_then(|name| name.rsplit_once('.')).map_or(String::new(), |n| n.1.to_lowercase());
    match entry.kind {
        // (One on another PC may take long to say it has none of its own.)
        search::Kind::Folder if path.starts_with(r"\\") => "*Folder".into(),
        search::Kind::File if !["exe", "lnk", "url", "ico", "msc", "appref-ms"].contains(&&*end) => format!("*.{end}"),
        _ => path.into(),
    }
}

#[cfg(test)]
mod tests;
