//! Bringing what the old lumbak (v1) had: its two files are read, and ours written from them. What goes over and what doesn't
//! is `lumbak_core::migrate`'s; the whole of it, `docs/MIGRATE.md`.
//!
//! The old folder is only read, until the user has answered what to bring: then [`forget`] deletes it. The folders come from who
//! calls, so the tests have theirs. No name, path or text of the user's is in what is answered here: only kinds, and how many.
use crate::install::linked;
use lumbak_core::migrate::{LARGEST, LINKS, Old, Report, is_its_folder, onto, read, rehome};
use lumbak_core::settings::Settings;
use lumbak_core::state::State;
use std::io;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, fs, thread};
use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT};

/// The user's folder of programs' settings: `%APPDATA%`.
pub fn roaming() -> Option<PathBuf> {
    env::var_os("APPDATA").map(PathBuf::from).filter(|p| p.is_absolute())
}

/// Where v1 keeps its own on this PC: `%APPDATA%\lumbak`.
pub fn old_folder() -> Option<PathBuf> {
    roaming().map(|p| p.join("lumbak"))
}

/// What the old lumbak of that folder had, over the settings there are `here`. None: there is none. (An error: there is, and it
/// can't be read now.)
pub fn found(old: &Path, here: &Settings) -> io::Result<Option<Old>> {
    let (settings, state) = (text(&old.join("settings.json"))?, text(&old.join("state.json"))?);
    Ok((settings.is_some() || state.is_some()).then(|| read(settings.as_deref(), state.as_deref(), here)))
}

/// Write what the old one had to `new`, our data folder. With settings there already it is an error (`AlreadyExists`) and nothing
/// is touched, unless `over`; what was arranged there on the bar stays, after what comes. Nothing there to bring is `NotFound`.
///
/// For when no lumbak runs with that folder: one that does has [`bring_onto`].
pub fn bring(old: &Path, new: &Path, over: bool) -> io::Result<Report> {
    if !over && Settings::are_there(new) {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "there are settings already"));
    }
    bring_onto(old, new, &Settings::load(new), &State::load(new)).map(|had| had.report)
}

/// No shortcut is so big, by far.
const LINK_MOST: u64 = 1 << 20;

/// The same for the lumbak that runs with `new`, over the settings and the state it has in its memory. Written, and answered: they
/// are the ones it has from now on, and what to bring isn't asked again. If it fails they are as they were, on the disk too.
pub fn bring_onto(old: &Path, new: &Path, settings: &Settings, state: &State) -> io::Result<Old> {
    // (Windows takes a path in any case.)
    let whole = |p: &Path| std::path::absolute(p).map(|p| PathBuf::from(p.to_string_lossy().to_lowercase()));
    if whole(new)?.starts_with(whole(old)?) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "the new folder is the old one"));
    }
    let had = found(old, settings)?.ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "there is no old lumbak"))?;
    // What a pin has in the old folder comes too: that one is going to be deleted.
    let (old, new, mut brought) = (std::path::absolute(old)?, &std::path::absolute(new)?, had.state);
    let there = !linked(&old.join(LINKS));
    let copies = rehome(&mut brought, &old, new, |link| there && fs::symlink_metadata(link).is_ok_and(|file| file.is_file() && file.len() <= LINK_MOST));
    if !copies.is_empty() {
        fs::create_dir_all(new.join(LINKS))?;
    }
    for (from, to) in copies {
        fs::write(to, fs::read(from)?)?;
    }
    let had = Old { state: onto(brought, State { moved: true, ..state.clone() }), ..had };
    // (The settings last: once they are there it is done, and until then it can be asked for again.)
    had.state.save(new)?;
    had.settings.save(new).inspect_err(|_| _ = state.save(new))?;
    Ok(had)
}

// ---- The old folder goes

/// What there is in the old folder, and itself, in the order it can be deleted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gone {
    File(PathBuf),
    /// Or a link to one: the link goes, and what it leads to isn't looked at.
    Folder(PathBuf),
}

/// All that would be deleted with that folder. Nothing, if it isn't there.
pub fn all_of(old: &Path) -> Vec<Gone> {
    fn look(at: PathBuf, all: &mut Vec<Gone>) {
        let Ok(what) = fs::symlink_metadata(&at) else { return };
        if what.file_attributes() & FILE_ATTRIBUTE_DIRECTORY.0 == 0 {
            return all.push(Gone::File(at));
        }
        // (Whatever kind of link it is, or a folder that is really somewhere else.)
        if what.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 == 0 {
            fs::read_dir(&at).into_iter().flatten().flatten().for_each(|inside| look(inside.path(), all));
        }
        all.push(Gone::Folder(at));
    }
    let mut all = Vec::new();
    look(old.to_path_buf(), &mut all);
    all
}

/// Delete the folder of the old one's settings, with all that is in it: what to bring from it was answered. `old` is refused if it isn't
/// `lumbak` right in `roaming`. What can't be deleted stays, and the rest goes; answered is how many stay. Not on the thread that draws.
pub fn forget(old: &Path, roaming: &Path) -> io::Result<usize> {
    if !is_its_folder(old, roaming) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "that is not the old lumbak's folder"));
    }
    let gone = |one: &Gone| {
        let (Gone::File(at) | Gone::Folder(at)) = one;
        // (Looked at again: nothing is deleted through a link.)
        if at != old && at.parent().is_none_or(linked) {
            return false;
        }
        let done = if matches!(one, Gone::File(_)) { fs::remove_file(at) } else { fs::remove_dir(at) };
        done.is_ok() || fs::symlink_metadata(at).is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
    };
    let mut all = all_of(old);
    // (An antivirus may have one open for a moment.)
    for again in 0..5 {
        if again > 0 {
            thread::sleep(Duration::from_millis(200));
        }
        all.retain(|one| !gone(one));
        if all.is_empty() {
            break;
        }
    }
    Ok(all.len())
}

/// All of a file of v1's; None if it isn't there. One that is busy (v1 saving, an antivirus) is tried again for a moment.
fn text(path: &Path) -> io::Result<Option<String>> {
    let mut tries = 0;
    loop {
        // (None of v1's is so big: one that is counts as one that makes no sense.)
        match fs::metadata(path).and_then(|file| if file.len() > LARGEST { Ok(Vec::new()) } else { fs::read(path) }) {
            Ok(all) => return Ok(Some(String::from_utf8_lossy(&all).into_owned())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) if tries == 9 => return Err(e),
            Err(_) => tries += 1,
        }
        thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests;
