//! The lyrics of what is playing, for the big player: asked of LRCLIB only while their view shows, once for each song
//! (`lumbak_core::lyrics` keeps the answers). A copy that is being tried asks nobody: its lyrics are made up.
use crate::update::VERSION;
use crate::{WM_LYRICS, fake_player, only_said, post};
use lumbak_core::lyrics::{self, Lyrics, Song};
use lumbak_platform::http::{self, Fail};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

/// The folder they are kept in.
pub static KEPT: OnceLock<PathBuf> = OnceLock::new();

/// As much of an answer as is read (a search finds some twenty songs), and for as long as it is waited for.
const MOST: usize = 4 << 20;
const WITHIN: Duration = Duration::from_secs(15);

/// What there is to show.
#[derive(Clone)]
pub enum Said {
    Looking,
    Here(Arc<Lyrics>),
    /// It couldn't be asked.
    Failed,
}

impl PartialEq for Said {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            // (Found once, and the one held here can't be freed for another.)
            (Said::Here(a), Said::Here(b)) => Arc::ptr_eq(a, b),
            (Said::Looking, Said::Looking) | (Said::Failed, Said::Failed) => true,
            _ => false,
        }
    }
}

/// The song they were last asked for, what came of it, and whether somebody is asking.
struct Desk {
    song: Option<Song>,
    said: Said,
    asking: bool,
}

static DESK: Mutex<Desk> = Mutex::new(Desk { song: None, said: Said::Looking, asking: false });

fn desk() -> MutexGuard<'static, Desk> {
    DESK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Those of `song`: as they are known now. If it is another than the last one, somebody goes to ask, and says so with
/// `WM_LYRICS`.
pub fn of(song: Song) -> Said {
    let mut desk = desk();
    if !desk.song.as_ref().is_some_and(|was| was.is(&song)) {
        desk.said = if only_said() { fake_player::lyrics(&song.title) } else { Said::Looking };
        desk.song = Some(song);
        if !only_said() && !std::mem::replace(&mut desk.asking, true) {
            std::thread::spawn(look);
        }
    }
    desk.said.clone()
}

/// The view opens again: what couldn't be asked then may be now.
pub fn again() {
    let mut desk = desk();
    if desk.said == Said::Failed {
        desk.song = None;
    }
}

/// One at a time: if the song is another by the time the answer comes, that one next.
fn look() {
    let agent = format!("lumbak/{VERSION}");
    let mut ask = |address: &str| match http::get(address, &[("User-Agent", &agent)], MOST, WITHIN) {
        Ok(answer) => String::from_utf8(answer).map(Some).map_err(|_| ()),
        Err(Fail::Answer(404)) => Ok(None),
        Err(_) => Err(()),
    };
    loop {
        let song = desk().song.clone();
        let found = song.as_ref().zip(KEPT.get()).and_then(|(song, dir)| lyrics::find(song, dir, &mut ask));
        let mut desk = desk();
        if desk.song == song {
            desk.said = found.map_or(Said::Failed, |lyrics| Said::Here(Arc::new(lyrics)));
            desk.asking = false;
            break;
        }
    }
    post(WM_LYRICS);
}
