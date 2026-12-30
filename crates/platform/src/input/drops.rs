//! What is dragged over a window of ours and let go there, from any program: an OLE drop target that only says what happens
//! (from v1's `shell/dragdrop.rs`), and what the bar pins for each thing dropped.
//!
//! What is dropped is data. A path is looked at, and a shortcut read: nothing here opens, starts, moves or deletes any. (What is let go
//! on the bin is `bin::put`'s.)
use crate::programs;
use crate::wins::{self, APPS, canonical_app, program_of, same_key, same_program};
use std::cell::{Cell, RefCell};
use std::path::Path;
use windows::Win32::Foundation::{HWND, POINTL};
use windows::Win32::System::Com::{DVASPECT_CONTENT, FORMATETC, IDataObject, TYMED_HGLOBAL};
use windows::Win32::System::DataExchange::RegisterClipboardFormatW;
use windows::Win32::System::Ole::{CF_HDROP, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_LINK, DROPEFFECT_MOVE, DROPEFFECT_NONE, IDropTarget, IDropTarget_Impl, OleInitialize, RegisterDragDrop, ReleaseStgMedium, RevokeDragDrop};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::UI::Shell::{DragQueryFileW, HDROP, IShellItemArray, SHCreateShellItemArrayFromDataObject, SIGDN_DESKTOPABSOLUTEPARSING};
use windows::core::{Ref, Result, implement, w};

/// How many things at once are still programs to pin, and not a folder's worth of files.
const MOST: u32 = 16;
/// How the shell names the Apps folder, before the name of an app in it.
const APPS_FOLDER: &str = "::{4234d49b-0245-4df3-b780-3893943456e1}\\";

/// What a drag does over a window. Points are the screen's px.
#[derive(Debug, PartialEq)]
pub enum Drag {
    /// It is there. `pins`: all of it can be pinned. `files`: it is files, that a bin takes.
    Over { x: i32, y: i32, pins: bool, files: bool },
    /// It went, or was let go with nothing to pin.
    Leave,
    /// It was let go there: files' paths, and apps as `shell:AppsFolder\...`. For [`keys`].
    Drop { x: i32, y: i32, things: Vec<String> },
    /// The same while it was over the bin ([`to_bin`]): all the files, however many.
    Bin { x: i32, y: i32, files: Vec<String> },
}

thread_local! {
    static REFUSED: Cell<bool> = const { Cell::new(false) };
    static BINS: Cell<bool> = const { Cell::new(false) };
}

/// Until told otherwise, or something else is dragged, nothing can be let go where the pointer is: Windows shows so. Said on
/// the windows' own thread.
pub fn refuse(yes: bool) {
    REFUSED.set(yes);
}

/// Until told otherwise, or something else is dragged, the pointer is over a bin: files can be let go there, and Windows shows that they
/// move. On that thread too.
pub fn to_bin(yes: bool) {
    BINS.set(yes);
}

#[implement(IDropTarget)]
struct Target {
    window: HWND,
    on: fn(HWND, Drag),
    /// What the drag over it brings, if all of it can be pinned.
    things: RefCell<Vec<String>>,
    /// It brings files.
    files: Cell<bool>,
    /// Where it was last said to be: OLE says it over and over with the pointer still.
    at: Cell<Option<(i32, i32)>>,
}

impl Target {
    /// What the source is told, of what it allows. Never that it was moved: it would delete its own.
    fn answer(&self, effect: *mut DROPEFFECT) {
        // SAFETY: OLE gives a place for the answer with what is allowed in it, for the length of the call.
        if let Some(effect) = unsafe { effect.as_mut() } {
            let ways = match () {
                () if REFUSED.get() => &[][..],
                () if self.bins() => &[DROPEFFECT_MOVE, DROPEFFECT_COPY, DROPEFFECT_LINK],
                () if self.things.borrow().is_empty() => &[],
                () => &[DROPEFFECT_LINK, DROPEFFECT_COPY],
            };
            *effect = ways.iter().copied().find(|way| effect.contains(*way)).unwrap_or(DROPEFFECT_NONE);
        }
    }

    fn bins(&self) -> bool {
        BINS.get() && self.files.get()
    }

    fn over(&self, at: &POINTL) {
        if self.at.replace(Some((at.x, at.y))) != Some((at.x, at.y)) {
            (self.on)(self.window, Drag::Over { x: at.x, y: at.y, pins: !self.things.borrow().is_empty(), files: self.files.get() });
        }
    }
}

impl IDropTarget_Impl for Target_Impl {
    fn DragEnter(&self, data: Ref<'_, IDataObject>, _: MODIFIERKEYS_FLAGS, at: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        self.things.replace(data.as_ref().map(things).filter(|all| all.iter().all(|one| pinnable(one))).unwrap_or_default());
        self.files.set(data.as_ref().is_some_and(|data| unsafe { data.QueryGetData(&format(CF_HDROP.0)) }.is_ok()));
        self.at.set(None);
        refuse(false);
        to_bin(false);
        self.answer(effect);
        self.over(at);
        Ok(())
    }

    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, at: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        self.answer(effect);
        self.over(at);
        Ok(())
    }

    fn DragLeave(&self) -> Result<()> {
        self.things.take();
        (self.on)(self.window, Drag::Leave);
        Ok(())
    }

    fn Drop(&self, data: Ref<'_, IDataObject>, _: MODIFIERKEYS_FLAGS, at: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        self.answer(effect);
        let things = self.things.take();
        if self.bins() && !REFUSED.get() {
            // SAFETY: as in `answer`. (It is we who move them: a source told so would delete them itself.)
            unsafe { effect.as_mut() }.into_iter().for_each(|effect| *effect = DROPEFFECT_NONE);
            let files = data.as_ref().map(|data| files(data, u32::MAX)).unwrap_or_default();
            (self.on)(self.window, Drag::Bin { x: at.x, y: at.y, files });
            return Ok(());
        }
        (self.on)(self.window, if things.is_empty() { Drag::Leave } else { Drag::Drop { x: at.x, y: at.y, things } });
        Ok(())
    }
}

/// A window that hears of drags, until this is dropped: before the window goes.
pub struct Accepts(HWND);

impl Drop for Accepts {
    fn drop(&mut self) {
        unsafe { _ = RevokeDragDrop(self.0) };
    }
}

/// `window` hears of what is dragged over it from now on. `on` is called on this thread, inside Windows' own call with the
/// other program waiting: it must only leave word. The thread is the window's, with a loop of messages, and its COM an
/// apartment, as OLE wants it and as the shell's objects do.
pub fn accept(window: HWND, on: fn(HWND, Drag)) -> Result<Accepts> {
    let target: IDropTarget = Target { window, on, things: RefCell::default(), files: Cell::new(false), at: Cell::new(None) }.into();
    unsafe {
        OleInitialize(None)?; // (nothing where it is up already)
        RegisterDragDrop(window, &target)?;
    }
    Ok(Accepts(window))
}

fn format(kind: u16) -> FORMATETC {
    FORMATETC { cfFormat: kind, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 }
}

/// What is dragged, by name: files' paths, or items of the shell with no file. Nothing for the rest (text, a picture of a
/// page), nor for more than [`MOST`].
fn things(data: &IDataObject) -> Vec<String> {
    // (Asked first if it is there: some programs make what is asked of them, and take their time.)
    let has = |kind| unsafe { data.QueryGetData(&format(kind)) }.is_ok();
    if has(CF_HDROP.0) {
        return files(data, MOST);
    }
    if has(unsafe { RegisterClipboardFormatW(w!("Shell IDList Array")) } as u16) { items(data).unwrap_or_default() } else { Vec::new() }
}

/// The files' paths; none if there are more than `most`.
fn files(data: &IDataObject, most: u32) -> Vec<String> {
    let mut all = Vec::new();
    unsafe {
        let Ok(mut medium) = data.GetData(&format(CF_HDROP.0)) else { return all };
        let list = HDROP(medium.u.hGlobal.0);
        let count = DragQueryFileW(list, u32::MAX, None);
        for n in (0..count).take_while(|_| count <= most) {
            let mut path = vec![0; DragQueryFileW(list, n, None) as usize + 1];
            let long = DragQueryFileW(list, n, Some(&mut path)) as usize;
            all.push(String::from_utf16_lossy(&path[..long]));
        }
        ReleaseStgMedium(&mut medium);
    }
    all
}

fn items(data: &IDataObject) -> Result<Vec<String>> {
    unsafe {
        let list: IShellItemArray = SHCreateShellItemArrayFromDataObject(data)?;
        let count = list.GetCount()?;
        (0..count).take_while(|_| count <= MOST).map(|n| Ok(named(programs::taken(list.GetItemAt(n)?.GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING)).unwrap_or_default()))).collect()
    }
}

/// An app of the Apps folder by the name the bar has for it; the rest as the shell names it.
pub(crate) fn named(item: String) -> String {
    let name = item.strip_prefix("shell:").unwrap_or(&item);
    match name.split_at_checked(APPS_FOLDER.len()) {
        Some((folder, id)) if folder.eq_ignore_ascii_case(APPS_FOLDER) => format!("{APPS}{id}"),
        _ => item,
    }
}

/// Whether that can be pinned, by its name alone (the pointer waits for the answer): anything with a path, or an app of
/// Start's. (What is in a name comes from another program: one with a line break is no path, and would be two apps in a
/// folder's key.)
fn pinnable(thing: &str) -> bool {
    if thing.contains(char::is_control) {
        return false;
    }
    if let Some(id) = thing.strip_prefix(APPS) {
        return !id.is_empty() && !programs::hidden("", id);
    }
    Path::new(thing).is_absolute()
}

/// What the bar keeps for each of `things`, once each and in their order; none for one that isn't there. One of the apps in
/// `known` that is the same program keeps the name it has there. Blocks (files, the shell): for a worker thread.
pub fn keys(things: &[String], known: &[String]) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for key in things.iter().filter_map(|thing| key(thing)) {
        let key = known_as(key, known);
        if !all.iter().any(|k| same_key(k, &key)) {
            all.push(key);
        }
    }
    all
}

/// A program that names itself (`chrome.exe` is `Chrome`) goes by that on the bar, also if it was dropped by its file.
fn known_as(key: String, known: &[String]) -> String {
    if key.starts_with(APPS) || known.iter().any(|k| same_key(k, &key)) {
        return key;
    }
    let Some(program) = program_of(&key) else { return key };
    known.iter().find(|k| program_of(k).is_some_and(|p| same_program(&p, &program))).cloned().unwrap_or(key)
}

/// A shortcut is the app it says it is, or the program it goes to: so its pin and its windows are one. If it does more than
/// that (it passes arguments, or goes elsewhere), it is itself; and so is a document or a folder.
// ponytail: then the pin goes with the user's own file, and is dead without it. A copy in our folder if that is missed.
fn key(thing: &str) -> Option<String> {
    if let Some(id) = thing.strip_prefix(APPS) {
        return wins::in_apps_folder(thing).then(|| programs::key(id, &wins::entry_target(thing).unwrap_or_default()));
    }
    let (path, program) = (Path::new(thing), thing.to_ascii_lowercase().ends_with(".exe"));
    if !path.is_file() {
        // (A folder with a program's name is taken for one by all that reads a pin.)
        return (path.is_dir() && !program && !thing.to_ascii_lowercase().ends_with(".lnk")).then(|| thing.to_string());
    }
    if !thing.to_ascii_lowercase().ends_with(".lnk") {
        return Some(if program { canonical_app(thing) } else { thing.to_string() });
    }
    let link = wins::link(thing)?;
    if let Some(app) = link.id.map(|id| format!("{APPS}{id}")).filter(|app| wins::in_apps_folder(app)) {
        return Some(app);
    }
    // (Some installers' shortcuts say, for their program, the file its icon is in.)
    let to = link.target.to_ascii_lowercase();
    let program = !link.args && to.ends_with(".exe") && !to.starts_with(&format!(r"{}\installer\", wins::windows_dir())) && Path::new(&link.target).is_file();
    Some(if program { canonical_app(&link.target) } else { thing.to_string() })
}

#[cfg(test)]
mod tests;
