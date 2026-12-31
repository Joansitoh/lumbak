//! Having one of the packs of icons that are ready (`lumbak_core::icon_packs`): it is fetched when the user chooses it and never
//! before, some pictures at a time, into a folder of lumbak's own; and that folder is then the pack in use, as one of the
//! user's would be. The next time it is there already.
//!
//! It is all or nothing: the pictures come to a folder on the side, which gets its name with the last of them. Choosing
//! something else meanwhile leaves it.
use crate::bar::apps::own_icons::{Change, tell};
use crate::{TRIAL, sheet_icons_came};
use lumbak_core::icon_packs::{READY, Picture, Ready};
use lumbak_platform::http;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// Where they are kept. (None: a trial with no folder of its own.)
pub(in crate::bar) static KEPT: OnceLock<PathBuf> = OnceLock::new();
/// The one that is coming, or that couldn't.
static NOW: Mutex<Option<(&'static str, How)>> = Mutex::new(None);
/// Another with each thing chosen: who was fetching for the one before leaves it.
static TURN: AtomicU32 = AtomicU32::new(0);
/// How many pictures at once.
const HANDS: usize = 6;
/// No picture of an icon is this big.
const MOST: usize = 512 << 10;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::bar) enum How {
    /// So much of a hundred is here.
    Coming(u8),
    Failed,
}

pub(in crate::bar) fn coming() -> Option<(&'static str, How)> {
    *lumbak_core::held(&NOW)
}

/// It is so now, if `turn` still is the last thing chosen; and the settings' page says it.
fn say(turn: u32, now: Option<(&'static str, How)>) -> bool {
    let mut there = lumbak_core::held(&NOW);
    let same = TURN.load(Relaxed) == turn;
    if same && *there != now {
        *there = now;
        sheet_icons_came();
    }
    same
}

/// Which of them is in that folder.
pub(in crate::bar) fn of(folder: &str) -> Option<&'static Ready> {
    let folder = Path::new(folder);
    READY.iter().find(|ready| KEPT.get().is_some_and(|kept| kept.join(ready.id) == folder))
}

/// Something else was chosen: what was coming is left.
pub(in crate::bar) fn stop() {
    say(TURN.fetch_add(1, Relaxed) + 1, None);
}

/// The folder of that one, if it is here.
pub(in crate::bar) fn here(ready: &Ready) -> Option<String> {
    KEPT.get().map(|kept| kept.join(ready.id)).filter(|there| there.is_dir()).map(|there| there.to_string_lossy().into())
}

/// That pack is the one in use from now on, or as soon as it is here; or it is only to be here (`Settings::look_icons`).
pub(in crate::bar) fn want(ready: &'static Ready, in_use: bool) {
    let Some(kept) = KEPT.get() else { return eprintln!("would fetch the icons of {}", ready.id) };
    if coming().is_some_and(|(id, how)| id == ready.id && how != How::Failed) {
        return;
    }
    stop();
    let (turn, there) = (TURN.load(Relaxed), kept.join(ready.id));
    let done = move |there: &Path| tell(if in_use { Change::Pack(Some(there.to_string_lossy().into())) } else { Change::Here });
    if there.is_dir() {
        return done(&there);
    }
    say(turn, Some((ready.id, How::Coming(0))));
    lumbak_core::aside::spawn(move || {
        let aside = there.with_extension(format!("new{}", std::process::id()));
        let came = fetch(ready, &aside, &|part| say(turn, Some((ready.id, How::Coming(part))))) && std::fs::rename(&aside, &there).is_ok();
        if !came {
            _ = std::fs::remove_dir_all(&aside);
        }
        // (Left halfway, it is nobody's business any more.)
        if say(turn, (!came).then_some((ready.id, How::Failed))) && came {
            done(&there);
        }
    });
}

/// All of its pictures in `dir`, which is made. `far`: how far it is, and whether to go on. True once they all are.
fn fetch(ready: &Ready, dir: &Path, far: &(dyn Fn(u8) -> bool + Sync)) -> bool {
    // (Whose they are goes with them.)
    let about = format!("{}\n{}\n", ready.by, ready.page);
    if std::fs::create_dir_all(dir).and_then(|()| std::fs::write(dir.join("about.txt"), about)).is_err() {
        return false;
    }
    let pictures = ready.pictures();
    let (next, here) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let hand = || {
        while let Some(picture) = pictures.get(next.fetch_add(1, Relaxed)) {
            if !one(ready, picture, &picture.url, dir) && !one(ready, picture, &picture.at_home(), dir) {
                next.store(pictures.len(), Relaxed);
                return;
            }
            // (In steps: each is said on the page.)
            let part = (here.fetch_add(1, Relaxed) + 1) * 20 / pictures.len() * 5;
            if !far(part as u8) {
                next.store(pictures.len(), Relaxed);
            }
        }
    };
    std::thread::scope(|all| (0..HANDS).for_each(|_| _ = all.spawn(hand)));
    here.into_inner() == pictures.len()
}

fn one(ready: &Ready, picture: &Picture, url: &str, dir: &Path) -> bool {
    // (A trial asks nobody: it makes its own.)
    let came = if TRIAL.load(Relaxed) {
        std::thread::sleep(Duration::from_millis(60));
        Some(r##"<svg viewBox="0 0 24 24"><path fill="#fff" d="M4 4h16v16H4z"/></svg>"##.to_string())
    } else {
        http::get(url, &[], MOST, Duration::from_secs(20)).ok().and_then(|came| String::from_utf8(came).ok())
    };
    let Some(drawn) = came.and_then(|came| ready.drawn(picture, &came)) else { return false };
    picture.files.iter().all(|file| std::fs::write(dir.join(file), &drawn).is_ok())
}
