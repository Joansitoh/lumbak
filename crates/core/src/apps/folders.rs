//! Folders on the bar: pinned apps kept together in one place among the apps. The pins are still all of them,
//! in order (so an older lumbak sees plain pins); a folder ([`State::folders`]) says which go together, and stands where
//! the first of its apps would.
//!
//! On the bar a folder is a button like the others, with a key that says which one it is and what it holds: when that
//! changes it is another key, and only then is its face painted again. Which one it is ([`own`]) never changes: by that
//! its name, its sign, its picture and its look are kept (`crate::own_icons`), whatever comes in or goes out of it.
use crate::state::{self, State, find};

use std::time::Duration;

/// How long an app is held over another before it goes in with it when let go. (v1's.)
pub const HOLD: Duration = Duration::from_millis(380);
/// How near the middle of another, in places, one in the hand is over it and not on its way past. (v1's.)
const MIDDLE: f32 = 0.28;
/// How many of its apps a folder's face shows.
pub const FACE: usize = 4;
/// Columns of an open one, at most.
const COLUMNS: usize = 5;

const KEY: &str = "folder:";
/// (No app's key has one: they are paths and ids.)
const BETWEEN: char = '\n';
/// The longest name one can have, in bytes: some three times what the head of an open one shows.
pub const NAME: usize = 60;
/// The signs a folder can have in place of its apps' icons, all in Windows' icon font: a folder, a star, a heart, a game
/// pad, music, code, work, chat, a camera, the world, studies and shopping.
pub const SIGNS: [char; 12] = ['\u{E8B7}', '\u{E734}', '\u{EB51}', '\u{E7FC}', '\u{EC4F}', '\u{E943}', '\u{E821}', '\u{E8BD}', '\u{E722}', '\u{E774}', '\u{E7BE}', '\u{E7BF}'];

/// A folder among the pins.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Folder {
    /// Its own among those there are, and never 0 once they are [in order](tidy).
    pub id: u32,
    /// What the user calls it. (Nothing: it goes by its apps.)
    pub name: String,
    /// What its face shows, one of [`SIGNS`]. None: its apps' icons.
    pub sign: Option<char>,
    pub apps: Vec<String>,
}

impl Folder {
    /// The bar's button of it.
    pub fn key(&self) -> String {
        self.apps.iter().fold(format!("{KEY}{}", self.id), |key, app| key + &BETWEEN.to_string() + app)
    }

    /// What `state.toml` has of it besides its apps, in a line; and back. What makes no sense in one is as if it wasn't there.
    pub(crate) fn line(&self) -> String {
        format!("{}|{}|{}", self.id, self.sign.map(|c| format!("{:x}", c as u32)).unwrap_or_default(), self.name)
    }

    pub(crate) fn from_line(line: &str, apps: Vec<String>) -> Folder {
        let mut parts = line.splitn(3, '|');
        let mut part = || parts.next().unwrap_or_default();
        // (A number near the end of them all would leave none for the next.)
        let id = part().parse().ok().filter(|id| *id < u32::MAX / 2).unwrap_or(0);
        let sign = u32::from_str_radix(part(), 16).ok().and_then(char::from_u32).filter(|c| SIGNS.contains(c));
        Folder { id, sign, name: named(part()), apps }
    }
}

/// A name as it is kept: with nothing that can't be seen, no spaces around it, and no longer than [`NAME`].
pub fn named(name: &str) -> String {
    let clean: String = name.chars().filter(|c| !c.is_control()).collect();
    let clean = clean.trim();
    let end = clean.char_indices().map(|(i, c)| i + c.len_utf8()).take_while(|end| *end <= NAME).last().unwrap_or(0);
    clean[..end].trim_end().to_string()
}

/// Whether that button of the bar is a folder.
pub fn is(button: &str) -> bool {
    button.starts_with(KEY)
}

/// Which folder that button is, whatever it holds; an app is itself.
pub fn own(button: &str) -> &str {
    if is(button) { button.split(BETWEEN).next().unwrap_or(button) } else { button }
}

/// That button's among them.
pub fn of<'a>(folders: &'a [Folder], button: &str) -> Option<&'a Folder> {
    let id = own(button).strip_prefix(KEY)?.parse().ok()?;
    folders.iter().find(|f| f.id == id)
}

/// The apps of that button: a folder's, or itself.
pub fn inside(button: &str) -> impl Iterator<Item = &str> {
    button.split(BETWEEN).skip(is(button).into())
}

/// The bar's buttons with each folder in the place of the first of its apps, and none of them by itself.
pub fn fold(apps: &[String], folders: &[Folder]) -> Vec<String> {
    let mut bar = Vec::new();
    for app in apps {
        let button = folders.iter().find(|f| find(&f.apps, app).is_some()).map_or_else(|| app.clone(), Folder::key);
        if !bar.contains(&button) {
            bar.push(button);
        }
    }
    bar
}

/// And back: every app, those of a folder in its place.
pub fn unfold<'a>(bar: impl IntoIterator<Item = &'a String>) -> Vec<String> {
    bar.into_iter().flat_map(|button| inside(button)).map(str::to_string).collect()
}

/// Whether two buttons have an app in common: one came out of the other, or went into it.
pub fn kin(a: &str, b: &str) -> bool {
    inside(a).any(|x| inside(b).any(|y| x.eq_ignore_ascii_case(y)))
}

/// Whether `app` can go in a folder with `onto`, or into it if it is one. Not a folder into anything, nor what only names
/// a process that runs: closed, there would be nothing to start.
pub fn joins(app: &str, onto: &str) -> bool {
    let starts = |key: &str| !key.starts_with("proc:") && !key.starts_with("hwnd:");
    !is(app) && starts(app) && starts(onto) && !kin(app, onto)
}


// ---- What the user does with them

/// Put in order what a file or a change left: an app is in one folder at most, one in a folder is pinned, those of
/// a folder are together among the pins, one left alone is no folder, each has a number of its own (a file from before
/// they had one says none), and nothing is kept of one that is no more.
pub fn tidy(s: &mut State) {
    let mut last = s.folders.iter().map(|f| f.id).max().unwrap_or(0);
    let mut ids: Vec<u32> = Vec::new();
    for folder in &mut s.folders {
        if folder.id == 0 || ids.contains(&folder.id) {
            last += 1;
            folder.id = last;
        }
        ids.push(folder.id);
    }
    let mut seen: Vec<String> = Vec::new();
    for folder in s.folders.iter_mut().map(|f| &mut f.apps) {
        folder.retain(|app| {
            let new = find(&seen, app).is_none();
            if new {
                seen.push(app.clone());
            }
            new
        });
        let at = s.pins.iter().position(|pin| find(folder, pin).is_some()).unwrap_or(s.pins.len());
        s.pins.retain(|pin| find(folder, pin).is_none());
        s.pins.splice(at..at, folder.iter().cloned());
    }
    s.folders.retain(|folder| folder.apps.len() > 1);
    // (Or the next one with its number would come with its picture.)
    let State { folders, icons, plain, looks, .. } = s;
    let there = |key: &str| !is(key) || of(folders, key).is_some();
    icons.retain(|(key, _)| there(key));
    plain.retain(|key| there(key));
    looks.retain(|(key, _)| there(key));
}

/// `app` was let go over `onto`, a button of `bar`: it goes last in that folder, or the two make one there. Both are
/// pinned by it.
pub fn put(s: &mut State, app: &str, onto: &str, bar: &[String]) {
    if !joins(app, onto) {
        return;
    }
    leave(s, app);
    state::unpin(s, app); // (the folder is where the other one is, not where this one was)
    let Some(first) = inside(onto).next() else { return };
    if !state::is_pinned(s, first) {
        let before = unfold(bar.iter().take_while(|button| *button != onto)).iter().filter(|a| state::is_pinned(s, a)).count();
        state::pin(s, first, Some(before));
    }
    match s.folders.iter_mut().find(|f| find(&f.apps, first).is_some()) {
        Some(folder) => folder.apps.push(app.to_string()),
        None => s.folders.push(Folder { apps: vec![first.to_string(), app.to_string()], ..Folder::default() }),
    }
    tidy(s);
}

/// That folder is called so from now on; with nothing, by its apps again. False if it was.
pub fn rename(s: &mut State, folder: &str, name: &str) -> bool {
    let name = named(name);
    change(s, folder, |f| std::mem::replace(&mut f.name, name.clone()) != name)
}

/// And that is its sign; with none, its apps' icons are its face again.
pub fn sign(s: &mut State, folder: &str, sign: Option<char>) -> bool {
    change(s, folder, |f| std::mem::replace(&mut f.sign, sign) != sign)
}

fn change(s: &mut State, folder: &str, to: impl FnOnce(&mut Folder) -> bool) -> bool {
    let id = of(&s.folders, folder).map(|f| f.id);
    s.folders.iter_mut().find(|f| Some(f.id) == id).is_some_and(to)
}

/// `app` comes out of its folder, to the place after it.
pub fn take_out(s: &mut State, app: &str) {
    let Some(folder) = s.folders.iter().map(|f| &f.apps).find(|f| find(f, app).is_some()).cloned() else { return };
    leave(s, app);
    s.pins.retain(|pin| !pin.eq_ignore_ascii_case(app));
    let after = s.pins.iter().rposition(|pin| find(&folder, pin).is_some()).map_or(s.pins.len(), |n| n + 1);
    s.pins.insert(after, app.to_string());
    tidy(s);
}

/// That folder is no more: its apps are where it was.
pub fn undo(s: &mut State, folder: &str) {
    if let Some(id) = of(&s.folders, folder).map(|f| f.id) {
        s.folders.retain(|f| f.id != id);
        tidy(s);
    }
}

/// `app` is in no folder.
pub(crate) fn leave(s: &mut State, app: &str) {
    s.folders.iter_mut().for_each(|f| f.apps.retain(|x| !x.eq_ignore_ascii_case(app)));
}

/// What a button in the hand asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Over {
    /// That place among the others.
    Place(usize),
    /// It is over that one, which stays: held there, it goes in with it.
    On(usize),
}

/// The button of place `n` of `count` is `at` places along the bar, in the user's hand. One that it `joins` gives way
/// only once its middle has been passed, not at half the way as the rest: or there would be no being over it.
pub fn over(at: f32, n: usize, count: usize, joins: impl Fn(usize) -> bool) -> Over {
    let near = at.round().clamp(0.0, count.saturating_sub(1) as f32) as usize;
    let past = at - near as f32;
    if near == n || !joins(near) {
        Over::Place(near)
    } else if past.abs() < MIDDLE {
        Over::On(near)
    } else if near > n && past < 0.0 {
        Over::Place(near - 1)
    } else if near < n && past > 0.0 {
        Over::Place(near + 1)
    } else {
        Over::Place(near)
    }
}

/// The same among rows of them, as in the Start menu: the middle of the one in the hand, the `n`th, is so `far` from that of the
/// `k`th, in places, and `way` goes from the place of the first to that of the other. That one stays while the hand comes to it
/// from there, whatever row that is, and gives way once it is beside or behind.
pub fn over_one(n: usize, k: usize, far: (f32, f32), way: (f32, f32)) -> Over {
    let past = (far.0 * way.0 + far.1 * way.1) / way.0.hypot(way.1).max(f32::EPSILON);
    match () {
        _ if far.0.abs().max(far.1.abs()) < MIDDLE => Over::On(k),
        _ if past > -MIDDLE => Over::Place(k),
        _ => Over::Place(n),
    }
}

/// `app` goes to place `to` among the apps of its folder.
pub fn shift(s: &mut State, app: &str, to: usize) {
    let Some(apps) = s.folders.iter_mut().map(|f| &mut f.apps).find(|f| find(f, app).is_some()) else { return };
    if let Some(from) = find(apps, app) {
        let app = apps.remove(from);
        apps.insert(to.min(apps.len()), app);
    }
    tidy(s);
}

// ---- An open one

/// Columns and rows for `n` apps: about as many of both, in a row up to three.
pub fn grid(n: usize) -> (usize, usize) {
    let n = n.max(1);
    let columns = ((n as f32).sqrt().ceil() as usize).max(n.min(3)).min(COLUMNS);
    (columns, n.div_ceil(columns))
}

/// The one of `n` whose cell, of that size, is at `x`, `y` from the corner of the first.
pub fn cell_at(x: f32, y: f32, cell: (f32, f32), n: usize) -> Option<usize> {
    let columns = grid(n).0;
    let (column, row) = ((x / cell.0).floor(), (y / cell.1).floor());
    (column >= 0.0 && row >= 0.0 && column < columns as f32).then(|| row as usize * columns + column as usize).filter(|i| *i < n)
}

#[cfg(test)]
mod tests;
