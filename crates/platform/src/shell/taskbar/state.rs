//! What Windows' taskbar was like before ours, on the disk before anything of it is touched, and whose turn it is to change it.

use super::*;

/// What must be put back.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct State {
    /// The process that hid the taskbar. Its guard acts only on its own file: a new lumbak may have
    /// taken over (and rewritten it) by the time an old one's guard gets to it.
    pub(super) owner: u32,
    /// `ABM_GETSTATE`'s answer before we touched it: the user's own auto-hide choice. Or `UNSEEN`.
    pub(super) autohide: u32,
    /// Our windows registered as app bars.
    pub(super) bars: Vec<isize>,
    /// Work areas we set ourselves (`keep_work_areas`): Explorer doesn't take those back.
    pub(super) work: Vec<Forced>,
}

/// Explorer had no taskbar, so nothing of it was touched. (No bit of `ABM_GETSTATE`'s.)
pub(super) const UNSEEN: u32 = 1 << 31;

/// Monitor `monitor`'s work area was made to end at `edge` on side `at`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Forced {
    pub(super) monitor: RECT,
    pub(super) at: Edge,
    pub(super) edge: i32,
}

impl Default for State {
    /// Windows' own default, when what was saved can't be read.
    fn default() -> Self {
        State { owner: 0, autohide: ABS_ALWAYSONTOP, bars: Vec::new(), work: Vec::new() }
    }
}

pub(super) fn state_file(dir: &Path) -> PathBuf {
    dir.join("taskbar.txt")
}

pub(super) fn format_state(s: &State) -> String {
    let mut out = format!("owner {}\nautohide {}\n", s.owner, s.autohide);
    for b in &s.bars {
        _ = writeln!(out, "bar {b}");
    }
    for Forced { monitor: m, at, edge } in &s.work {
        _ = writeln!(out, "work {} {} {} {} {} {edge}", m.left, m.top, m.right, m.bottom, abe(*at));
    }
    out
}

/// None: not a state file. Lines it doesn't know (a newer lumbak's) are skipped.
pub(super) fn parse_state(text: &str) -> Option<State> {
    let (mut owner, mut autohide, mut bars, mut work) = (None, None, Vec::new(), Vec::new());
    for line in text.lines() {
        let (key, value) = line.split_once(' ')?;
        match key {
            "owner" => owner = Some(value.parse().ok()?),
            "autohide" => autohide = Some(value.parse().ok()?),
            "bar" => bars.push(value.parse().ok()?),
            "work" => {
                let n = value.split(' ').map(|n| n.parse().ok()).collect::<Option<Vec<i32>>>()?;
                let [left, top, right, bottom, at, edge] = n[..] else { return None };
                let at = [Edge::Bottom, Edge::Top, Edge::Left, Edge::Right].into_iter().find(|&e| abe(e) as i32 == at)?;
                work.push(Forced { monitor: RECT { left, top, right, bottom }, at, edge });
            }
            _ => {}
        }
    }
    Some(State { owner: owner?, autohide: autohide?, bars, work })
}

/// `Ok(None)`: no file, nothing to put back. `Err`: there is one and it can't be read.
pub(super) fn read_state(dir: &Path) -> io::Result<Option<State>> {
    match fs::read_to_string(state_file(dir)) {
        Ok(text) => parse_state(&text).map(Some).ok_or_else(|| ErrorKind::InvalidData.into()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Whether somebody who used this folder left Windows' taskbar to be given back, or has it now.
pub fn taken(dir: &Path) -> bool {
    state_file(dir).exists()
}

/// Written next to the old one, on the disk for real (Explorer remembers auto-hide through a power
/// cut, so this has to as well), and swapped in.
pub(super) fn write_state(dir: &Path, s: &State) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let new = dir.join("taskbar.txt.new");
    let mut f = fs::File::create(&new)?;
    f.write_all(format_state(s).as_bytes())?;
    f.sync_all()?;
    drop(f);
    fs::rename(new, state_file(dir))
}

/// The file is gone (it may have been already).
pub(super) fn remove_state(dir: &Path) -> bool {
    fs::remove_file(state_file(dir)).map_or_else(|e| e.kind() == ErrorKind::NotFound, |()| true)
}

/// While we own the taskbar: the folder of the state file and what it says.
pub(super) static LIVE: Mutex<Option<(PathBuf, State)>> = Mutex::new(None);

/// We own the taskbar. Not once the file is gone: someone (`--restore`) gave it back.
pub(super) fn owned() -> bool {
    held(&LIVE).as_ref().is_some_and(|(dir, _)| state_file(dir).exists())
}

/// Change what must be put back, on disk first. False: it couldn't be written down.
pub(super) fn record(change: impl FnOnce(&mut State)) -> bool {
    let mut live = held(&LIVE);
    let Some((dir, state)) = live.as_mut().filter(|(dir, _)| state_file(dir).exists()) else { return false };
    let mut new = state.clone();
    change(&mut new);
    if new != *state {
        if write_state(dir, &new).is_err() {
            return false;
        }
        *state = new;
    }
    true
}

// ---------------------------------------------------------------------------------------------
// Locks. None of the process's own is ever held over a call to Explorer: it may be waiting on the
// thread that wants it.
// ---------------------------------------------------------------------------------------------

/// `lock`, for `restore`: a panic's hook comes there, maybe on the very thread that holds it. Half a
/// second, then on without it.
pub(super) fn grab<T>(m: &Mutex<T>) -> Option<MutexGuard<'_, T>> {
    for _ in 0..50 {
        match m.try_lock() {
            Ok(g) => return Some(g),
            Err(std::sync::TryLockError::Poisoned(p)) => return Some(p.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) => thread::sleep(Duration::from_millis(10)),
        }
    }
    None
}

/// Whose turn it is to hide or show Explorer's taskbars, between threads and between processes (an
/// old lumbak's guard putting back while a new lumbak hides). Windows frees it if its holder dies,
/// and the same thread may take it twice, so a panic inside `hide` can still `restore`.
pub(crate) struct Turn(Owned<HANDLE>);
/// The one for the taskbars.
pub(super) const TURN: PCWSTR = w!(r"Local\lumbak2-taskbar");

impl Turn {
    pub(crate) fn take(name: PCWSTR, most: Duration) -> Option<Turn> {
        unsafe {
            let m = Owned::new(CreateMutexW(None, false, name).ok()?);
            let got = WaitForSingleObject(*m, most.as_millis() as u32);
            (got == WAIT_OBJECT_0 || got == WAIT_ABANDONED).then_some(Turn(m))
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        unsafe { _ = ReleaseMutex(*self.0) };
    }
}

// ---------------------------------------------------------------------------------------------
// Explorer's taskbars
// ---------------------------------------------------------------------------------------------
