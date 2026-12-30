//! The user's own icons for the apps: a picture chosen for one, a pack (a folder of them for all), and the look all of
//! the bar's are given. Whose each file is, `lumbak_core::own_icons` says; what the look does to the pixels,
//! `lumbak_core::icon_look`. Here they are asked for, read in place of the apps' own, and written down.
//!
//! The look is only for the bar: it asks for its apps' icons with [`Icons::dressed`]. Everything else asks with
//! [`Icons::get`] and has them as they are. The two are kept, and read again, apart. An app left out of the look of them
//! all has the one it was given, or none.
//!
//! Whatever changes goes one way: [`ask`] leaves a [`Change`] for the loop, and the loop does it ([`apply`]). The
//! icons there are stay until all the new ones have been read, and then each that is another comes through the old
//! ([`Bar::freshen`]). A file that is gone, or no picture, is passed over: the next source answers.
//!
//! A folder of the bar is one more of them, by what it is ([`folding::own`]) and not by what it holds. Its picture is a
//! file, or a sign drawn on a worker as a file is read; with neither, its apps' icons made small, which are at hand and
//! put together where they are asked for ([`Icons::folder`]). Those have the look the apps have, and the folder's own on top.
//!
//! Nothing is watched. The pack's folder is listed when the first icon after the start needs it, and again when a
//! pack is chosen, be it the same one.
use super::*;
use crate::{TRIAL, WM_OWN_ICONS, WM_PLAY_ICONS, icons_came, post};
use lumbak_core::folder_face;
use lumbak_core::folders::Folder;
use lumbak_core::icon_packs::Ready;
use lumbak_core::icon_look::{DARK, IconLook, LIGHT, Rgb, Tint};
use lumbak_core::mail::marks;
use lumbak_core::own_icons::{self as own, Pack};
use lumbak_core::settings::{Look, Settings, StartIcon};
use lumbak_core::squircle;
use lumbak_core::state::{self, State};
use lumbak_platform::{pick, wins};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Duration;
use windows::Win32::Foundation::HWND;

#[derive(Clone, PartialEq, Debug)]
pub enum Change {
    /// That app's icon is that file's; with none, its own again.
    App(String, Option<String>),
    /// That app is left out of the look they all have, or no longer.
    Plain(String, bool),
    /// That folder's picture is that sign; with none, its apps' icons again. (In place of a file it had, either way.)
    Sign(String, Option<char>),
    /// Left out of it, that is the look it has. (Not the last: a slider is still held.)
    Given(String, IconLook, bool),
    /// No app has anything of its own: neither a picture chosen nor being left out, nor a look.
    AllBack,
    /// The mark of Start's tile is that file's picture.
    Start(String),
    /// The pack is that folder, or there is none.
    Pack(Option<String>),
    /// The one that goes with the look is here.
    Here,
    /// The Start menu's search looks in that folder too, or never (true).
    Folder(bool, String),
    /// The look they all have is this. (The settings window has its own way, [`follow`]: this is a trial's.)
    Look(IconLook),
}

#[derive(Clone, PartialEq, Debug)]
pub enum Ask {
    /// Have the user choose a picture for that app; or a folder, for the pack.
    App(String),
    Start,
    Pack,
    /// That one of those ready to be had: fetched first, if it isn't here.
    Ready(&'static Ready),
    /// And a folder for the Start menu's search: to look in, or to leave out (true).
    Folder(bool),
    Do(Change),
}

/// What the workers that read icons go by, as the settings and the state had it last; and what the settings' page of
/// the icons shows of them.
struct Known {
    own: Own,
    folder: String,
    /// The one that goes with the look, whether it is here yet or not.
    wanted: Option<&'static Ready>,
    /// What is in the folder, once an icon has asked.
    pack: Option<Arc<Pack>>,
    look: IconLook,
    /// How round a folder's plate is: as the bar's look has things.
    round: f32,
    /// Each app's icon is a tile of one shape (`lumbak_core::squircle`): macOS' look.
    tiles: bool,
    /// The accent they were read with.
    accent: Rgb,
    /// The bar's icons were read with another look: a slider is still held.
    due: bool,
    /// Another with each change of any of it.
    turn: u32,
    /// The icons as read, by app and size, while the settings' page shows them ([`keep`]).
    raw: Option<HashMap<(String, u32), Option<Arc<Icon>>>>,
}

/// The apps there are, and what each has of its own.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Own {
    /// The bar's, in its order.
    pub apps: Vec<String>,
    pub chosen: Vec<(String, String)>,
    pub plain: Vec<String>,
    pub looks: Vec<(String, IconLook)>,
    /// Those whose picture could not be read the last time.
    pub gone: Vec<String>,
    /// The bar's folders, and their buttons.
    pub folders: Vec<Folder>,
    pub keys: Vec<String>,
}

impl Own {
    pub fn has(&self, app: &str) -> bool {
        own::chosen(&self.chosen, app).is_some() || own::is_plain(&self.plain, app) || self.sign(app).is_some()
    }

    /// The bar's apps, its folders, and after them those that have something of their own though they are not on it.
    pub fn all(&self) -> Vec<&str> {
        let mut all: Vec<&str> = self.apps.iter().chain(&self.keys).map(String::as_str).collect();
        for app in self.chosen.iter().map(|c| &c.0).chain(&self.plain) {
            if !folding::is(app) && !all.iter().any(|a| own::same(a, app)) {
                all.push(app);
            }
        }
        all
    }

    /// The sign that folder has for a picture.
    pub fn sign(&self, app: &str) -> Option<char> {
        folding::of(&self.folders, app)?.sign
    }

    /// Whether that folder has a picture that is not its apps'.
    fn carries(&self, folder: &str) -> bool {
        self.sign(folder).is_some() || own::chosen(&self.chosen, folder).is_some() && !own::is_plain(&self.gone, folder)
    }

    /// What `app` is called.
    pub fn called(&self, app: &str) -> String {
        named(folding::of(&self.folders, app), app)
    }
}

/// What an app is called, or that `folder`: as the user has named it or, if they haven't, by its apps.
fn named(folder: Option<&Folder>, app: &str) -> String {
    match folder {
        Some(folder) if !folder.name.is_empty() => folder.name.clone(),
        _ => folding::inside(app).map(|app| wins::name(app, None)).collect::<Vec<_>>().join(", "),
    }
}

/// The same, as they are known now. (Windows may have to be asked for a name: not with all this held.)
pub fn called(app: &str) -> String {
    let folder = folding::of(&KNOWN.lock().unwrap_or_else(PoisonError::into_inner).own.folders, app).cloned();
    named(folder.as_ref(), app)
}

/// What the user calls that folder: nothing, if they haven't named it.
pub fn name_of(folder: &str) -> String {
    folding::of(&KNOWN.lock().unwrap_or_else(PoisonError::into_inner).own.folders, folder).map(|f| f.name.clone()).unwrap_or_default()
}

static KNOWN: Mutex<Known> = Mutex::new(Known {
    own: Own { apps: Vec::new(), chosen: Vec::new(), plain: Vec::new(), looks: Vec::new(), gone: Vec::new(), folders: Vec::new(), keys: Vec::new() },
    folder: String::new(),
    wanted: None,
    pack: None,
    look: IconLook::NONE,
    round: folder_face::ROUND,
    tiles: false,
    accent: lumbak_core::accent::OWN,
    due: false,
    turn: 0,
    raw: None,
});
static CHANGES: Mutex<Vec<Change>> = Mutex::new(Vec::new());
/// What a trial's hand does next on the settings' page, should it be open (`Sheet::play`).
static HANDS: Mutex<Vec<Hand>> = Mutex::new(Vec::new());
/// Where a trial draws the pictures it would have asked for.
static MADE_UP: OnceLock<PathBuf> = OnceLock::new();
/// The trial of all this is on: the settings window is as high as its longest page.
pub(super) static PLAYS: AtomicBool = AtomicBool::new(false);
/// What a picture's own file is asked for with, in place of an app's key ([`Icons::get`]): it is nobody's.
pub(super) const PICTURE: &str = "picture:";
/// A made-up program: it has no icon but the one it is given.
const NOBODY: &str = r"C:\made-up\Paint pot.exe";

/// What the settings' page shows, and the turn that changes with it.
pub(super) fn there() -> Own {
    // (The tests run at once: the apps one puts on its bar aren't for the page another is looking at.)
    if cfg!(test) { Own::default() } else { KNOWN.lock().unwrap().own.clone() }
}

pub(super) fn turn() -> u32 {
    KNOWN.lock().unwrap().turn
}

/// They are as the state and the settings have them; and `pictures`: those on the disk may be others too.
fn know(pins: &State, chosen: &Settings, pictures: bool) {
    let known = &mut *KNOWN.lock().unwrap();
    known.accent = accent::rgb();
    (known.round, known.tiles) = (folder_face::round(chosen.look), chosen.look == Look::Macos);
    if pictures {
        (known.pack, known.own.gone) = (None, Vec::new());
        known.raw.iter_mut().for_each(HashMap::clear);
    }
    let own = Own { apps: known.own.apps.clone(), chosen: pins.icons.clone(), plain: pins.plain.clone(), looks: pins.looks.clone(), gone: known.own.gone.clone(), folders: pins.folders.clone(), keys: pins.folders.iter().map(Folder::key).collect() };
    // (Under a held slider they are known already: [`give`].)
    if pictures || known.own != own || known.look != chosen.icon_look {
        known.turn += 1;
    }
    (known.own, known.folder, known.wanted, known.look) = (own, in_use(chosen), chosen.look_pack(), chosen.icon_look);
}

/// The folder of the pack in use: the one that goes with the look, where the user has that on and it is here, or the one they chose.
pub(super) fn in_use(chosen: &Settings) -> String {
    chosen.look_pack().and_then(packs::here).unwrap_or_else(|| chosen.icon_pack.clone())
}

/// That app, left out of the look of them all, has this one, from a slider or a colour that may still be held (not the
/// `last`). It is known at once, for the next move to start from it, and the loop writes it down and tells whoever shows it.
pub(super) fn give(app: &str, look: IconLook, last: bool) {
    let mut known = KNOWN.lock().unwrap();
    own::give(&mut known.own.looks, app, look);
    known.turn += 1;
    drop(known);
    tell(Change::Given(app.into(), look, last));
}

/// The bar's apps are these, and its folders. If they were others, the settings' page of the icons, should it show, is told.
pub fn seat(apps: &[Button], folders: &[Folder]) {
    // (A window that nobody can say whose it is has nothing to remember it by.)
    let apps = || apps.iter().map(|b| &b.app).filter(|app| !app.starts_with("hwnd:"));
    let mut known = KNOWN.lock().unwrap();
    if !apps().eq(&known.own.apps) || known.own.folders != folders {
        known.own.apps = apps().cloned().collect();
        (known.own.folders, known.own.keys) = (folders.to_vec(), folders.iter().map(Folder::key).collect());
        crate::sheet_icons_came();
    }
}

/// A folder has another name: whoever says it asks for it here.
pub fn renamed(pins: &State) {
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    known.own.folders.clone_from(&pins.folders);
    drop(known);
    crate::sheet_icons_came();
}

/// The settings are these: if the look is another, or the accent it has, the bar's icons are read again with it. While a slider is held (not
/// yet the `last`) that waits, and only the settings' own sample goes with it. Said if they were, for whoever else wears the
/// look to read its own again; and whether they all are others, with a look that has a pack of its own or tiles.
pub fn follow(chosen: &Settings, last: bool, icons: &mut Icons) -> Option<bool> {
    let mut known = KNOWN.lock().unwrap();
    let wanted = chosen.look_pack();
    if std::mem::replace(&mut known.wanted, wanted) != wanted {
        // (Until it comes, what there was.)
        match wanted {
            Some(ready) if packs::here(ready).is_none() => packs::want(ready, false),
            _ => packs::stop(),
        }
    }
    let folder = in_use(chosen);
    let other = known.folder != folder;
    if other {
        (known.folder, known.pack, known.own.gone) = (folder, None, Vec::new());
        known.raw.iter_mut().for_each(HashMap::clear);
    }
    // (A folder's sign is read with its plate.)
    let round = folder_face::round(chosen.look);
    if std::mem::replace(&mut known.round, round) != round {
        known.turn += 1;
        known.due = true;
    }
    if known.look != chosen.icon_look {
        known.look = chosen.icon_look;
        known.turn += 1;
        known.due = true;
    }
    // (Under a held picker it is still the one before.)
    let accent = accent::rgb();
    if std::mem::replace(&mut known.accent, accent) != accent && (known.look.uses_accent() || known.own.looks.iter().any(|(_, look)| look.uses_accent())) {
        known.turn += 1;
        known.due = true;
    }
    // (With the tiles, or without them, every icon is another: also those that aren't the bar's.)
    let tiles = chosen.look == Look::Macos;
    if std::mem::replace(&mut known.tiles, tiles) != tiles || other {
        known.turn += 1;
        known.due = false;
        drop(known);
        icons.again(|_| true, icons_came);
        return Some(true);
    }
    let due = last && std::mem::take(&mut known.due);
    if due {
        drop(known);
        icons.again(|key| key.2, icons_came);
    }
    due.then_some(false)
}

/// The state is another as a whole (the old lumbak's came): what the apps and the folders have of their own is known anew, and the
/// bar's icons are read again. (Before the settings that came with it are followed.)
pub fn anew(pins: &State, chosen: &Settings, icons: &mut Icons, start: &mut Start) {
    know(pins, chosen, false);
    icons.again(|key| key.2, icons_came);
    if chosen.icons_in_start {
        start.icons_again(None);
    }
}

/// Before the first icon is read. `keep`: the folder of what lumbak keeps, for the packs that are fetched. `trial`: the folder of a trial that has one; and there, with `play`, a made-up
/// app is on the bar too.
pub fn begin(pins: &mut State, chosen: &Settings, trial: Option<&Path>, keep: Option<&Path>, play: bool) {
    PLAYS.store(play, Relaxed);
    if let Some(dir) = keep {
        _ = packs::KEPT.set(dir.join("icon packs"));
    }
    if let Some(dir) = trial {
        _ = MADE_UP.set(dir.join("made-up icons"));
        if play {
            state::pin(pins, NOBODY, None);
        }
    }
    know(pins, chosen, true);
}

// ---- Reading

/// An icon as a worker read it. Of an earlier round it no longer counts; `again`: it was asked for a second time.
pub(super) struct Read {
    pub round: u32,
    pub again: bool,
    pub key: Key,
    pub icon: Option<Icon>,
}

/// The pictures the user has for `app`, the first to try first. On a worker: it may ask the shell and the disk.
fn files(app: &str) -> Vec<PathBuf> {
    let (chosen, folder, pack) = {
        let known = KNOWN.lock().unwrap();
        (own::chosen(&known.own.chosen, app).map(PathBuf::from), known.folder.clone(), known.pack.clone())
    };
    let mut files = Vec::from_iter(chosen);
    if !folder.is_empty() && !folding::is(app) {
        let pack = pack.unwrap_or_else(|| {
            let there = std::fs::read_dir(&folder).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok());
            let pack = Arc::new(Pack::new(there));
            let mut known = KNOWN.lock().unwrap();
            if known.folder == folder {
                known.pack = Some(pack.clone());
            }
            pack
        });
        files.extend(pack.find(app, &wins::name(app, None)).map(|file| Path::new(&folder).join(file)));
    }
    files
}

/// From now on what is read is kept, or no longer and what was kept is dropped. The settings' page of the icons has
/// it kept while it shows: under a slider the same icons are dressed again at every step.
pub(super) fn keep(on: bool) {
    KNOWN.lock().unwrap().raw = on.then(HashMap::new);
}

/// The icon of `app` for a place of `px`: the user's, or its own; `dressed` in the look the bar's have, or in the app's.
/// It is no bigger than its place, unless it glows (`IconLook::whole`). None for a folder with no picture of its own.
pub(super) fn read(app: &str, px: u32, dressed: bool) -> Option<Icon> {
    let (look, sign, round, tiles) = {
        let known = KNOWN.lock().unwrap();
        (if dressed { own::look(known.look, &known.own.plain, &known.own.looks, app) } else { IconLook::NONE }, known.own.sign(app), known.round, known.tiles)
    };
    if tiles && look.is_plain() && sign.is_none() && !folding::is(app) && !marks::is(app) && !app.starts_with(PICTURE) && squircle::is_app(app) {
        return tile(app, px);
    }
    let icon = match sign {
        Some(sign) => {
            let side = face_side(&look, px);
            let glyph = lumbak_platform::icons::sign(sign, folder_face::sign(side))?;
            Arc::new(Icon { w: side, h: side, bgra: folder_face::with_sign(side, (look.plate == Tint::Own).then_some(round), (glyph.w, glyph.h, &glyph.bgra)) })
        }
        None => raw(app, look.side(px))?,
    };
    Some(dress(&look, px, icon))
}

/// That app's icon as a tile.
fn tile(app: &str, px: u32) -> Option<Icon> {
    let icon = raw(app, px)?;
    let Some(told) = squircle::told((icon.w, icon.h, &icon.bgra)) else { return Some(Icon { w: icon.w, h: icon.h, bgra: icon.bgra.clone() }) };
    let icon = raw(app, told.side(icon.w.max(icon.h), px)).unwrap_or(icon);
    Some(Icon { w: px, h: px, bgra: told.tile(px, (icon.w, icon.h, &icon.bgra)) })
}

fn dress(look: &IconLook, px: u32, icon: Arc<Icon>) -> Icon {
    if look.is_plain() {
        return Arc::try_unwrap(icon).unwrap_or_else(|kept| Icon { w: kept.w, h: kept.h, bgra: kept.bgra.clone() });
    }
    let whole = look.whole(px);
    Icon { w: whole, h: whole, bgra: look.dress(accent::rgb(), px, (icon.w, icon.h), &icon.bgra) }
}

/// How big the plate of a folder's face is, in a place of `px`: a little more than an app's icon, which has air of its
/// own; or as its look has it.
fn face_side(look: &IconLook, px: u32) -> u32 {
    if look.is_plain() { (px as f32 * 12.0 / 11.0).round() as u32 } else { look.side(px) }
}

/// The icon as it is: the one kept, or read now (and kept, while they are).
fn raw(app: &str, px: u32) -> Option<Arc<Icon>> {
    let key = (app.to_string(), px);
    if let Some(kept) = KNOWN.lock().unwrap().raw.as_ref().and_then(|raw| raw.get(&key)) {
        return kept.clone();
    }
    let icon = find(app, px).map(Arc::new);
    if let Some(raw) = &mut KNOWN.lock().unwrap().raw {
        raw.insert(key, icon.clone());
    }
    icon
}

/// The picture in that file, a drawing of SVG too.
fn picture(file: &Path, px: u32) -> Option<Icon> {
    /// An icon drawn in more than this is none.
    const MOST: u64 = 2 << 20;
    if !file.extension().is_some_and(|kind| kind.eq_ignore_ascii_case("svg")) {
        return lumbak_platform::icons::picture(file.to_str()?, px);
    }
    let svg = std::fs::metadata(file).ok().filter(|about| about.is_file() && about.len() <= MOST).and_then(|_| std::fs::read(file).ok())?;
    let bgra = lumbak_compose::drawing(&svg, px).ok()?;
    bgra.iter().any(|b| *b > 0).then_some(Icon { w: px, h: px, bgra })
}

fn find(app: &str, px: u32) -> Option<Icon> {
    use lumbak_platform::icons;
    // (New mail has its provider's mark, which is ours and no app's: nobody is asked for it.)
    if marks::is(app) {
        return Some(Icon { w: px, h: px, bgra: lumbak_compose::marked(marks::of(app)?, px).ok()? });
    }
    if let Some(file) = app.strip_prefix(PICTURE) {
        return picture(Path::new(file), px);
    }
    let files = files(app);
    let found = files.iter().enumerate().find_map(|(n, file)| Some((n, picture(file, px)?)));
    if found.as_ref().is_none_or(|f| f.0 > 0) {
        // (The first is the one chosen for it, if one was: the settings say that it is gone.)
        let own = &mut KNOWN.lock().unwrap().own;
        let tried = files.first().and_then(|file| file.to_str());
        if tried.is_some() && own::chosen(&own.chosen, app) == tried && !own::is_plain(&own.gone, app) {
            own.gone.push(app.to_string());
        }
    }
    found.map(|f| f.1).or_else(|| if folding::is(app) { None } else { icons::icon(app, px) })
}

/// The two are the same picture, or none.
pub(super) fn same(a: Option<&Icon>, b: Option<&Icon>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => (a.w, a.h) == (b.w, b.h) && a.bgra == b.bgra,
        (None, None) => true,
        _ => false,
    }
}

impl Icons {
    /// What a folder shows for a place of `px` (its button says its apps): the picture it was given, asked for as any
    /// app's; or its first apps' icons, as the bar has them, put together here. Those that aren't here yet are faint boxes.
    pub(super) fn folder(&mut self, folder: &str, px: u32) -> Option<&Icon> {
        let id = folding::own(folder);
        let (carries, look, round) = {
            let known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
            let own = &known.own;
            (own.carries(id), if own::is_plain(&own.plain, id) { own::own_look(&own.looks, id) } else { IconLook::NONE }, known.round)
        };
        if carries {
            return self.ask(id, px, true);
        }
        let apps: Vec<Key> = folding::inside(folder).take(folding::FACE).map(|app| (app.to_string(), px, true)).collect();
        for (app, ..) in &apps {
            _ = self.ask(app, px, true);
        }
        let side = face_side(&look, px);
        let icons: Vec<Option<folder_face::Picture>> = apps.iter().map(|key| self.have.get(key)?.as_ref().map(|p| (p.w, p.h, &p.bgra[..]))).collect();
        let face = Icon { w: side, h: side, bgra: folder_face::with_apps(side, (look.plate == Tint::Own).then_some(round), px, &icons) };
        // (Kept under what it is, as the picture it may be given: then that one comes through it.)
        self.have.entry((id.to_string(), px, true)).insert_entry(Some(dress(&look, px, Arc::new(face)))).into_mut().as_ref()
    }

    /// Read those icons again, off this thread. The ones there are stay until `tell` runs, which is once, with all of
    /// them read: they change together, in one fade.
    pub fn again(&mut self, which: impl Fn(&Key) -> bool, tell: fn()) {
        // (What is still being read was asked for before this round: that too.)
        let keys: Vec<_> = self.have.keys().filter(|key| which(key) || self.asked.contains(key)).cloned().collect();
        if keys.is_empty() {
            return;
        }
        self.round += 1;
        self.wanted.clear();
        self.asked = keys.clone();
        let (round, to) = (self.round, self.to.clone());
        std::thread::spawn(move || {
            unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
            let all: Vec<Read> = keys.into_iter().map(|key| Read { round, again: true, icon: read(&key.0, key.1, key.2), key }).collect();
            all.into_iter().for_each(|read| _ = to.send(read));
            tell();
        });
    }
}

impl Bar {
    /// Icons came ([`Icons::arrived`]): the tiles are painted again, and where one is in place of another it comes
    /// through it.
    pub fn freshen(&mut self, painter: &Painter, icons: &mut Icons, apps: &[Button], front: isize) -> Result<()> {
        let px = self.px(self.icon()) as u32;
        let names: Vec<String> = self.shown.iter().map(|s| s.0.clone()).collect();
        // (A folder's face has the icons of what is in it.)
        let another = |app: &str| icons.fresh.iter().any(|key| (key.1, key.2) == (px, true) && key.0 == app);
        let changed: Vec<usize> = (0..names.len()).filter(|n| another(folding::own(&names[*n])) || folding::inside(&names[*n]).any(another)).collect();
        if changed.is_empty() {
            return self.refresh(painter, icons, apps, front);
        }
        let old = std::mem::take(&mut self.tiles);
        self.waits = true; // (none was without its icon: they are painted again all the same)
        self.refresh(painter, icons, apps, front)?;
        // (Other apps than there were: these are not in the same places.)
        if !self.shown.iter().map(|s| &s.0).eq(&names) {
            return Ok(());
        }
        for (n, old) in old.into_iter().enumerate().filter(|(n, _)| changed.contains(n)) {
            self.tiles[n].cross(&old, 220)?;
            self.bin(old);
        }
        Ok(())
    }
}

// ---- Changing

/// Do that, or have the user choose what for: over `owner`, or over nothing (a null one). One dialog at a time.
pub fn ask(ask: Ask, owner: HWND) {
    static ASKING: AtomicBool = AtomicBool::new(false);
    match ask {
        Ask::Do(change) => {
            // (Another pack, or none: the one that was coming isn't wanted.)
            if matches!(change, Change::Pack(_)) {
                packs::stop();
            }
            return tell(change);
        }
        Ask::Ready(ready) => return packs::want(ready, true),
        _ => {}
    }
    if TRIAL.load(Relaxed) {
        return made_up_answer(ask);
    }
    if ASKING.swap(true, Relaxed) {
        return;
    }
    let owner = owner.0 as isize;
    std::thread::spawn(move || {
        let picture = |of: &str| {
            let title = format!("{}: {of}", crate::say("Icon", "Icono"));
            pick::pick(owner, &title, Some((crate::say("Pictures and programs", "Imágenes y programas"), "*.png;*.ico;*.svg;*.jpg;*.jpeg;*.bmp;*.gif;*.webp;*.exe;*.dll")))
        };
        let chosen = match &ask {
            Ask::App(app) => picture(&called(app)),
            Ask::Start => picture(crate::say("Start", "Inicio")),
            Ask::Folder(false) => pick::pick(owner, crate::say("Folder or drive to search", "Carpeta o unidad donde buscar"), None),
            Ask::Folder(true) => pick::pick(owner, crate::say("Folder to leave out of the search", "Carpeta que no se busca"), None),
            _ => pick::pick(owner, crate::say("Folder with the icons", "Carpeta con los iconos"), None),
        };
        ASKING.store(false, Relaxed);
        if let Some(chosen) = chosen {
            tell(answered(ask, chosen));
        }
    });
}

/// The change that file is, or that folder, for who asked for it.
fn answered(ask: Ask, chosen: String) -> Change {
    match ask {
        Ask::App(app) => Change::App(app, Some(chosen)),
        Ask::Start => Change::Start(chosen),
        Ask::Folder(out) => Change::Folder(out, chosen),
        _ => {
            packs::stop();
            Change::Pack(Some(chosen))
        }
    }
}

/// A note for the loop, from any thread.
pub(super) fn tell(change: Change) {
    CHANGES.lock().unwrap().push(change);
    post(WM_OWN_ICONS);
}

/// Do what was asked: it is written down in `keep` (none: nowhere), and the icons it touches are read again.
pub fn apply(pins: &mut State, chosen: &mut Settings, keep: Option<&Path>, icons: &mut Icons, start: &mut Start) {
    let changes = std::mem::take(&mut *CHANGES.lock().unwrap());
    for change in changes {
        // (These two are only the settings'.)
        let only = match &change {
            Change::Start(file) => {
                (chosen.start_icon, chosen.start_image) = (StartIcon::Own, file.clone());
                true
            }
            Change::Folder(out, folder) => {
                let list = if *out { &mut chosen.search.leave_out } else { &mut chosen.search.folders };
                if !list.iter().any(|there| there.eq_ignore_ascii_case(folder)) {
                    list.push(folder.clone());
                }
                true
            }
            _ => false,
        };
        if only {
            if let Some(Err(e)) = keep.map(|dir| chosen.save(dir)) {
                eprintln!("lumbak: the settings weren't saved: {e}");
            }
            continue;
        }
        // Whose icons are others now (nobody's in particular: all), and whether that is only on the bar.
        let (mut app, mut bar, mut last) = (None, false, true);
        match &change {
            Change::App(of, file) => {
                own::choose(&mut pins.icons, of, file.as_deref());
                folding::sign(pins, of, None);
                app = Some(&of[..]);
            }
            Change::Sign(of, sign) => {
                own::choose(&mut pins.icons, of, None);
                folding::sign(pins, of, *sign);
                app = Some(&of[..]);
            }
            Change::Plain(of, out) => {
                own::leave_out(&mut pins.plain, of, *out);
                (app, bar) = (Some(&of[..]), true);
            }
            Change::Given(of, look, done) => {
                own::give(&mut pins.looks, of, *look);
                (app, bar, last) = (Some(&of[..]), true, *done);
            }
            Change::AllBack => {
                pins.icons.clear();
                pins.plain.clear();
                pins.looks.clear();
                pins.folders.iter_mut().for_each(|f| f.sign = None);
            }
            Change::Start(_) | Change::Folder(..) => {}
            Change::Look(look) => (chosen.icon_look, bar) = (*look, true),
            Change::Here => {}
            Change::Pack(folder) => {
                chosen.icon_pack = folder.clone().unwrap_or_default();
                // (Chosen by hand, it is over the look's.)
                chosen.look_icons.retain(|look| *look != chosen.look);
            }
        }
        know(pins, chosen, !bar);
        // (While a slider is held only the settings' own icons go with it, as in [`follow`].)
        if !last {
            continue;
        }
        let saved = keep.map_or(Ok(()), |dir| if matches!(change, Change::Pack(_) | Change::Here | Change::Look(_)) { chosen.save(dir) } else { pins.save(dir) });
        if let Err(e) = saved {
            eprintln!("lumbak: the icons weren't saved: {e}");
        }
        icons.again(|key| app.is_none_or(|app| own::same(app, &key.0)) && (key.2 || !bar), icons_came);
        if !bar || chosen.icons_in_start {
            start.icons_again(app);
        }
    }
}

// ---- Trials

/// What a trial does with a made-up pointer on the settings' page: roll it to the look of all or to the app chosen;
/// press the free colour of the look of all; take the square, the strip of hues or the glow of the app's own look so
/// much of the way (in hundredths), and let go; type; and Esc.
#[derive(Clone, Copy)]
pub enum Hand {
    All,
    App,
    Free,
    Shades(u8),
    Hues(u8),
    Glow(u8),
    Up,
    Type(u16),
    Esc,
}

pub(super) fn hands() -> Vec<Hand> {
    std::mem::take(&mut *HANDS.lock().unwrap())
}

/// The hand does that now.
fn hand(what: Hand) {
    HANDS.lock().unwrap().push(what);
    post(WM_PLAY_ICONS);
}

/// In place of the dialog, a picture or a folder drawn for the occasion, chosen at once.
fn made_up_answer(ask: Ask) {
    let Some(dir) = MADE_UP.get() else { return eprintln!("would ask for a picture, or a folder, for {ask:?}") };
    match draw(dir) {
        Ok((picture, pack)) => tell(answered(ask.clone(), if matches!(ask, Ask::Pack | Ask::Folder(_)) { pack } else { picture })),
        Err(e) => eprintln!("the made-up pictures weren't drawn: {e}"),
    }
}

/// A picture, and a pack named each of the ways a file can be: by an app's id, its package, its last word, its
/// program. The others of `made_up_pins` have none.
fn draw(dir: &Path) -> io::Result<(String, String)> {
    let pack = dir.join("pack");
    std::fs::create_dir_all(&pack)?;
    let picture = dir.join("chosen.ico");
    std::fs::write(&picture, disc([240, 120, 30]))?;
    let files = [("MSEdge", [40, 170, 90]), ("Microsoft.WindowsCalculator", [170, 60, 200]), ("explorer", [230, 60, 70]), ("paint-pot", [30, 140, 230])];
    for (name, tint) in files {
        std::fs::write(pack.join(name).with_added_extension("ico"), disc(tint))?;
    }
    Ok((picture.to_string_lossy().into(), pack.to_string_lossy().into()))
}

/// An .ico with a disc of that colour, clear around it.
fn disc([r, g, b]: [u8; 3]) -> Vec<u8> {
    const SIDE: u32 = 96;
    let (pixels, mask) = (SIDE * SIDE * 4, SIDE * SIDE.div_ceil(32) * 4);
    let mut ico = vec![0, 0, 1, 0, 1, 0, SIDE as u8, SIDE as u8, 0, 0, 1, 0, 32, 0];
    // Where the picture is, and its header (its height counts the mask).
    for word in [40 + pixels + mask, 22, 40, SIDE, 2 * SIDE, 1 | 32 << 16, 0, pixels + mask, 0, 0, 0, 0] {
        ico.extend(word.to_le_bytes());
    }
    let middle = SIDE as f32 / 2.0;
    for i in 0..SIDE * SIDE {
        let (x, y) = ((i % SIDE) as f32 + 0.5 - middle, (i / SIDE) as f32 + 0.5 - middle);
        let seen = (middle - x.hypot(y)).clamp(0.0, 1.0);
        ico.extend([b, g, r, (255.0 * seen) as u8]);
    }
    ico.resize(ico.len() + mask as usize, 0);
    ico
}

/// A made-up run of it all over `pins`, the bar's apps (each step is said on stderr, with where the icon of each app
/// would come from after it): one app's icon is changed, and changed again; one's that has none; a picture that is
/// gone; a pack, under the icons chosen, and alone; the pack taken away; and a change on top of another. Then the look of
/// them all: one colour, half of another, a plate behind, its border, its glow, smaller, a colour that isn't offered; an
/// app left out of it, and with a look of its own; and nothing again. With the settings' page open, a made-up hand picks
/// a colour on it and drags a slider.
pub fn pretend(pins: Vec<String>) {
    // (The steps at which the settings' page is rolled, or taken by hand.)
    const WHITE: &str = "all in white";
    const FREE: &str = "a colour that isn't offered";
    const PLAIN: &str = "the first app without any of it";
    const OWN: &str = "and with a look of its own";
    let Some(dir) = MADE_UP.get() else { return eprintln!("--fake-icons draws its pictures in the folder of --data: there is none") };
    std::thread::spawn(move || {
        unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
        let (picture, pack) = match draw(dir) {
            Ok(drawn) => drawn,
            Err(e) => return eprintln!("the made-up pictures weren't drawn: {e}"),
        };
        let Some(first) = pins.first() else { return };
        let app = |app: &str, file: Option<&str>| Change::App(app.into(), file.map(String::from));
        let other = Path::new(&pack).join("MSEdge.ico").to_string_lossy().into_owned();
        let green = IconLook { tint: Tint::Fixed([95, 214, 168]), strength: 50, ..IconLook::NONE };
        let plated = IconLook { plate: Tint::Fixed(DARK), ..green };
        let lined = IconLook { border: Tint::Accent, thick: 8, ..plated };
        let lit = IconLook { glow: 90, ..lined };
        let small = IconLook { scale: 75, ..lit };
        let own = IconLook { tint: Tint::Fixed([255, 92, 138]), plate: Tint::Fixed(LIGHT), round: 100, border: Tint::Fixed([255, 92, 138]), glow: 100, ..IconLook::NONE };
        let steps = [
            ("the first app has a picture", vec![app(first, Some(&picture))]),
            ("and another", vec![app(first, Some(&other))]),
            ("the made-up app, which had a letter, has one", vec![app(NOBODY, Some(&picture))]),
            ("a picture that is gone: the app's own", vec![app(first, Some(r"C:\made-up\gone.png"))]),
            ("the first app has a picture again", vec![app(first, Some(&picture))]),
            ("a pack: what was chosen wins over it", vec![Change::Pack(Some(pack.clone()))]),
            ("the first app's is put back: the pack's", vec![app(first, None)]),
            ("all are put back: the pack alone", vec![Change::AllBack]),
            ("the pack is taken away: their own", vec![Change::Pack(None)]),
            ("two at once", vec![Change::Pack(Some(pack.clone())), app(first, Some(&picture))]),
            ("and nothing left", vec![Change::Pack(None), Change::AllBack]),
            (WHITE, vec![Change::Look(IconLook { tint: Tint::Fixed([255; 3]), ..IconLook::NONE })]),
            ("half of a green", vec![Change::Look(green)]),
            ("on a dark plate", vec![Change::Look(plated)]),
            ("with a border", vec![Change::Look(lined)]),
            ("that glows", vec![Change::Look(lit)]),
            ("smaller", vec![Change::Look(small)]),
            (FREE, vec![Change::Look(IconLook { tint: Tint::Fixed([240, 110, 30]), ..small })]),
            (PLAIN, vec![Change::Plain(first.clone(), true)]),
            (OWN, vec![Change::Given(first.clone(), own, true)]),
            ("and all as they were", vec![Change::Look(IconLook::NONE), Change::AllBack]),
        ];
        // From one place to another in so many steps, as a hand goes; and it lets go.
        let drag = |to: fn(u8) -> Hand, from: u8, end: u8| {
            for n in 0..=12 {
                hand(to((from as i32 + (end as i32 - from as i32) * n / 12) as u8));
                wait(40);
            }
            hand(Hand::Up);
            wait(300);
        };
        wait(3000);
        for (what, changes) in steps {
            eprintln!("step {what}");
            match what {
                WHITE => hand(Hand::All),
                PLAIN => hand(Hand::App),
                _ => {}
            }
            changes.into_iter().for_each(tell);
            wait(1300);
            if what == FREE {
                eprintln!("step on the page, a colour by hand: another hue, another shade, and typed");
                hand(Hand::Free);
                wait(500);
                drag(Hand::Hues, 10, 80);
                drag(Hand::Shades, 95, 40);
                for unit in "7c5cff".encode_utf16() {
                    hand(Hand::Type(unit));
                    wait(70);
                }
                wait(400);
                hand(Hand::Esc);
                wait(400);
            } else if what == OWN {
                eprintln!("step on the page, its own glow by hand");
                drag(Hand::Glow, 95, 10);
                drag(Hand::Glow, 10, 95);
            }
            for app in &pins {
                if let Some(file) = files(app).iter().find(|file| file.is_file()) {
                    eprintln!("  {}: {}", wins::name(app, None), file.display());
                }
            }
        }
        eprintln!("step the end");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a trial draws is read by what reads the icons; and one that isn't there, or isn't one, is none.
    #[test]
    fn a_made_up_picture_is_read() -> io::Result<()> {
        unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let dir = std::env::temp_dir().join(format!("lumbak2-own-icons-{}", std::process::id()));
        let (picture, pack) = draw(&dir)?;
        let icon = lumbak_platform::icons::picture(&picture, 22).expect("it is read");
        assert_eq!((icon.w, icon.h), (22, 22));
        assert_eq!((icon.bgra[3], icon.bgra[(11 * 22 + 11) * 4..][..4].to_vec()), (0, vec![30, 120, 240, 255]));
        let broken = dir.join("broken.png");
        std::fs::write(&broken, "no picture")?;
        for none in [broken.to_string_lossy().into_owned(), dir.join("gone.png").to_string_lossy().into_owned(), pack] {
            assert!(lumbak_platform::icons::picture(&none, 22).is_none(), "{none}");
        }
        std::fs::remove_dir_all(&dir)
    }

    fn icon(tint: u8) -> Option<Icon> {
        Some(Icon { w: 1, h: 1, bgra: vec![tint; 4] })
    }

    fn sent(icons: &Icons, round: u32, again: bool, app: &str, icon: Option<Icon>) {
        icons.to.send(Read { round, again, key: (app.into(), 22, true), icon }).unwrap();
    }

    #[test]
    fn only_what_is_another_picture_is_fresh() {
        let mut icons = Icons::new();
        sent(&icons, 0, false, "a", icon(1));
        sent(&icons, 0, false, "b", icon(1));
        assert!(icons.arrived() && icons.fresh.is_empty()); // the first time there is nothing to come through
        sent(&icons, 0, true, "a", icon(1));
        sent(&icons, 0, true, "b", icon(2));
        assert!(icons.arrived());
        assert_eq!(icons.fresh, [("b".to_string(), 22, true)]);
        assert!(!icons.arrived() && icons.fresh.is_empty());
    }

    #[test]
    fn an_icon_lost_is_a_change_too() {
        let mut icons = Icons::new();
        sent(&icons, 0, false, "a", icon(1));
        icons.arrived();
        sent(&icons, 0, true, "a", None);
        assert!(icons.arrived());
        assert_eq!(icons.fresh, [("a".to_string(), 22, true)]);
    }

    #[test]
    fn what_was_read_before_a_change_does_not_count() {
        let mut icons = Icons::new();
        icons.round = 1;
        sent(&icons, 0, false, "a", icon(1));
        assert!(!icons.arrived() && icons.have.is_empty());
    }
}
