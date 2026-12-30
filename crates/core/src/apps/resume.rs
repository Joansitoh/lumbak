//! The apps that were open when the Windows session ended, to open them again in the next one: what is kept of them and
//! its file, whether this is another session, what is still to be opened and one after another, and where a window goes
//! on the monitors there are now.
//!
//! The file is written as the session ends and at no other time, so lumbak closing or updating by itself leaves none. It
//! is read once, deleted there and then, and nothing in it is believed: any program of the user's can write it.
use crate::store::{self, Value};
use crate::wins::{Area, Monitor};
use std::collections::VecDeque;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::path::Path;
use std::time::{Duration, Instant};

pub const FILE: &str = "resume.toml";
/// Of a file, bytes; of what it says, apps, and letters in the id of one.
const LONGEST: u64 = 64 * 1024;
const MOST: usize = 30;
const ID: usize = 400;
/// And windows of one of them.
const WINDOWS: usize = 10;
/// Windows' own coordinates end sooner than this.
const FAR: i32 = 1 << 16;
/// The question goes by itself after this.
pub const ASKED: Duration = Duration::from_secs(120);
/// So many open at a time, and how long each has to bring its window before another's turn.
const AT_ONCE: usize = 4;
pub const WAIT: Duration = Duration::from_secs(4);
/// How long the windows of one are waited for since it was opened, to go to their places: the first may only say that it is loading.
const WATCHED: Duration = Duration::from_secs(45);
/// A window is put in its place again after this: many go to one of their own once they are seen.
const AGAIN: Duration = Duration::from_millis(1200);
/// An app that closed this soon before the session began to end is taken to have closed because of it: Windows tells the
/// programs one by one, in no order we know.
const JUST: Duration = Duration::from_secs(5);

/// Where a window was, in px of the desktop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// Its box when it is neither maximised nor minimised.
    pub area: Area,
    pub maximised: bool,
    pub minimised: bool,
    /// The monitor it was on, all of it.
    pub monitor: Area,
    pub dpi: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    /// As the taskbar knows it: `shell:AppsFolder\…`, or its program's path.
    pub id: String,
    /// One for each of its windows, as they were opened; there is one at least.
    pub places: Vec<Place>,
}

// ---- What is remembered

/// The apps there are, kept as the bar hears of them.
#[derive(Default)]
pub struct Memory(Vec<(App, Option<Instant>)>);

impl Memory {
    /// These are open now. With the session `ending`, those no longer there were closed by that.
    pub fn saw(&mut self, mut open: Vec<App>, ending: bool, now: Instant) {
        // (And so were the windows that an app has no more.)
        for app in open.iter_mut().filter(|_| ending) {
            if let Some((was, _)) = self.0.iter_mut().find(|(was, _)| was.id == app.id && was.places.len() > app.places.len()) {
                std::mem::swap(&mut was.places, &mut app.places);
            }
        }
        self.0.retain(|(app, gone)| gone.is_none_or(|at| now.duration_since(at) < JUST) && open.iter().all(|a| a.id != app.id));
        for (_, gone) in &mut self.0 {
            *gone = if ending { None } else { gone.or(Some(now)) };
        }
        self.0.extend(open.into_iter().map(|app| (app, None)));
    }

    /// Those to be opened again, if the session ended now.
    pub fn last(&self, now: Instant) -> Vec<App> {
        self.0.iter().filter(|(_, gone)| gone.is_none_or(|at| now.duration_since(at) < JUST)).map(|(app, _)| app.clone()).collect()
    }
}

// ---- The file

/// Something the taskbar can start: not one that has only a process' name, nor anything on another PC, which could take its
/// time to say whether it is there.
pub fn starts(id: &str) -> bool {
    let program = || id.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) && id[1..].starts_with(":\\") && id.to_ascii_lowercase().ends_with(".exe");
    id.len() <= ID && !id.chars().any(char::is_control) && (id.starts_with("shell:AppsFolder\\") || program())
}

/// Keeps them for the session after this one (`session`: what tells it from others). With none, no file.
pub fn save(dir: &Path, session: i64, apps: &[App]) -> io::Result<()> {
    if apps.is_empty() {
        return forget(dir);
    }
    // (A line for each window.)
    let line = |(id, place): (&str, &Place)| {
        let Place { area: a, monitor: m, dpi, .. } = place;
        let how = place.maximised as u8 | (place.minimised as u8) << 1;
        format!("{how}|{}|{}|{}|{}|{}|{}|{}|{}|{dpi}|{id}", a.left, a.top, a.right, a.bottom, m.left, m.top, m.right, m.bottom)
    };
    let apps = apps.iter().filter(|a| starts(&a.id)).take(MOST).flat_map(|a| a.places.iter().take(WINDOWS).map(|place| line((&a.id, place)))).collect();
    store::save(dir, FILE, &[("session", Value::Int(session)), ("apps", Value::List(apps))])
}

pub fn forget(dir: &Path) -> io::Result<()> {
    fs::remove_file(dir.join(FILE)).or_else(|e| if e.kind() == ErrorKind::NotFound { Ok(()) } else { Err(e) })
}

/// What the session before this one left, which is there no more once read: it is offered once. None of this same session's,
/// nor with no way to tell; and if the file can't be deleted, none either, or it would come back at every start.
pub fn take(dir: &Path, session: Option<i64>) -> Vec<App> {
    let mut text = Vec::new();
    let read = File::open(dir.join(FILE)).and_then(|f| f.take(LONGEST + 1).read_to_end(&mut text));
    if forget(dir).is_err() || read.is_err() || text.len() as u64 > LONGEST {
        return Vec::new();
    }
    std::str::from_utf8(&text).ok().and_then(|text| parse(text, session?)).unwrap_or_default()
}

fn parse(text: &str, session: i64) -> Option<Vec<App>> {
    let table = store::parse(text);
    if table.int("session")? == session {
        return None;
    }
    let mut apps: Vec<App> = Vec::new();
    for (id, place) in table.list("apps")?.iter().filter_map(|line| window(line)) {
        if let Some(app) = apps.iter_mut().find(|a| a.id.eq_ignore_ascii_case(&id)) {
            app.places.extend((app.places.len() < WINDOWS).then_some(place));
        } else if apps.len() < MOST {
            apps.push(App { id, places: vec![place] });
        }
    }
    Some(apps)
}

/// Whose it is, and where it was.
fn window(line: &str) -> Option<(String, Place)> {
    let mut parts = line.splitn(11, '|');
    let mut number = || parts.next()?.parse::<i32>().ok().filter(|n| (-FAR..=FAR).contains(n));
    let how = number()?;
    let mut area = || {
        let a = Area { left: number()?, top: number()?, right: number()?, bottom: number()? };
        (a.right > a.left && a.bottom > a.top).then_some(a)
    };
    let (area, monitor) = (area()?, area()?);
    let dpi = number().filter(|dpi| (48..=960).contains(dpi))? as u32;
    let id = parts.next().filter(|id| starts(id))?;
    Some((id.into(), Place { area, maximised: how & 1 != 0, minimised: how & 2 != 0, monitor, dpi }))
}

// ---- Where a window goes

/// The box for a window that was there, on the monitors there are now: the same one if its monitor is as it was; else the
/// same to the eye, on the nearest, all of it in sight. None with no monitors.
pub fn put(at: &Place, monitors: &[Monitor]) -> Option<Area> {
    let same = monitors.iter().find(|m| m.all == at.monitor && m.dpi == at.dpi);
    // The middle of its title is what has to be somewhere: the user moves it by that. (Maximised, Windows does it on the
    // monitor its box is on.)
    let title = ((at.area.left + at.area.right) / 2, at.area.top + 16);
    if let Some(m) = same
        && if at.maximised { m.work.has(title) } else { monitors.iter().any(|m| m.work.has(title)) }
    {
        return Some(at.area);
    }
    let middle = ((at.monitor.left + at.monitor.right) / 2, (at.monitor.top + at.monitor.bottom) / 2);
    let to = same.or_else(|| monitors.iter().min_by_key(|m| m.all.far(middle)))?;
    let scaled = |v: i32| (v as f64 * to.dpi as f64 / at.dpi.max(1) as f64).round() as i32;
    let along = |from: i32, to_: i32, first: i32, (low, high): (i32, i32)| {
        let long = scaled(to_ - from).min(high - low);
        let from = low.saturating_add(scaled(from - first)).clamp(low, high - long);
        (from, from + long)
    };
    let (left, right) = along(at.area.left, at.area.right, at.monitor.left, (to.work.left, to.work.right));
    let (top, bottom) = along(at.area.top, at.area.bottom, at.monitor.top, (to.work.top, to.work.bottom));
    Some(Area { left, top, right, bottom })
}

// ---- Asking, and opening them

/// What there is to do about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Do {
    Open(String),
    /// That window goes where it was.
    Put(isize, Place),
}

/// An app whose windows go to their places as they come.
struct Seated {
    app: App,
    until: Instant,
    /// Each window that has one of its places, which, and when it is put there once more.
    given: Vec<(isize, usize, Option<Instant>)>,
}

/// The question, and once it is answered the apps opening, a few at a time, and their windows going where they were.
pub struct Back {
    /// Those to be opened still, and since when those that are opening are waited for.
    left: VecDeque<App>,
    opening: Vec<(App, Instant)>,
    seated: Vec<Seated>,
    /// It was answered: how many there were to open, and how many have.
    begun: Option<(usize, usize)>,
    /// Until when it is asked.
    until: Instant,
    wait: Duration,
}

impl Back {
    /// An app that opens is waited for so long.
    pub fn new(apps: Vec<App>, wait: Duration, now: Instant) -> Self {
        Back { left: apps.into(), opening: Vec::new(), seated: Vec::new(), begun: None, until: now + ASKED, wait }
    }

    /// Those it asks for: what is open by itself has nothing to be asked. None once it is answered.
    pub fn asks(&self, windows: impl Fn(&str) -> Vec<isize>) -> Vec<&str> {
        self.left.iter().filter(|a| self.begun.is_none() && windows(&a.id).is_empty()).map(|a| &*a.id).collect()
    }

    /// One that is opening, and which it is of how many.
    pub fn opening(&self) -> Option<(&str, usize, usize)> {
        let ((app, _), (of, done)) = (self.opening.first()?, self.begun?);
        Some((&*app.id, done + 1, of))
    }

    /// Until when there is that to say: the question, or that they are opening.
    pub fn says_until(&self) -> Instant {
        self.opening.iter().map(|(_, since)| *since + self.wait).max().unwrap_or(self.until)
    }

    /// When it has to look again by itself, whatever windows come.
    pub fn until(&self) -> Instant {
        let waits = self.opening.iter().map(|(_, since)| *since + self.wait);
        let again = self.seated.iter().flat_map(|s| s.given.iter().filter_map(|g| g.2).chain([s.until]));
        if self.begun.is_some() { waits.chain(again).min().unwrap_or(self.until) } else { self.until }
    }

    /// Yes. `windows` says which an app has now, as they were opened.
    pub fn yes(&mut self, windows: impl Fn(&str) -> Vec<isize>, now: Instant) -> Vec<Do> {
        if self.begun.is_some() {
            return Vec::new();
        }
        // (What is open by itself only goes to its place.)
        let (open, left) = std::mem::take(&mut self.left).into_iter().partition::<VecDeque<_>, _>(|a| !windows(&a.id).is_empty());
        self.begun = Some((left.len(), 0));
        self.left = left;
        open.into_iter().for_each(|app| self.seat(app, now));
        self.step(windows, now)
    }

    /// To be told whenever windows come and go, and when its time is over.
    pub fn look(&mut self, windows: impl Fn(&str) -> Vec<isize>, now: Instant) -> Vec<Do> {
        if self.begun.is_some() {
            return self.step(windows, now);
        }
        if now >= self.until {
            self.left.clear();
        } else if self.left.iter().all(|a| !windows(&a.id).is_empty()) {
            // Nothing to ask: they all came by themselves.
            return self.yes(windows, now);
        }
        Vec::new()
    }

    fn seat(&mut self, app: App, now: Instant) {
        self.seated.push(Seated { app, until: now + WATCHED, given: Vec::new() });
    }

    fn step(&mut self, windows: impl Fn(&str) -> Vec<isize>, now: Instant) -> Vec<Do> {
        let mut does = Vec::new();
        let (come, opening) = std::mem::take(&mut self.opening).into_iter().partition::<Vec<_>, _>(|(app, since)| now >= *since + self.wait || !windows(&app.id).is_empty());
        self.opening = opening;
        let mut done = come.len();
        come.into_iter().for_each(|(app, _)| self.seat(app, now));
        while self.opening.len() < AT_ONCE
            && let Some(app) = self.left.pop_front()
        {
            if windows(&app.id).is_empty() {
                does.push(Do::Open(app.id.clone()));
                self.opening.push((app, now));
            } else {
                done += 1;
                self.seat(app, now);
            }
        }
        if let Some(begun) = &mut self.begun {
            begun.1 += done;
        }
        for Seated { app, given, .. } in &mut self.seated {
            let there = windows(&app.id);
            // (One that said it was loading leaves its place to the next.)
            given.retain(|g| there.contains(&g.0));
            for window in there {
                if given.iter().all(|g| g.0 != window)
                    && let Some(n) = (0..app.places.len()).find(|n| given.iter().all(|g| g.1 != *n))
                {
                    given.push((window, n, Some(now + AGAIN)));
                    does.push(Do::Put(window, app.places[n]));
                }
            }
            for (window, n, again) in given {
                if again.take_if(|at| now >= *at).is_some() {
                    does.push(Do::Put(*window, app.places[*n]));
                }
            }
        }
        self.seated.retain(|s| now < s.until);
        does
    }

    /// Nothing left to ask, to open nor to put anywhere.
    pub fn over(&self) -> bool {
        self.left.is_empty() && self.opening.is_empty() && self.seated.is_empty()
    }
}

#[cfg(test)]
mod tests;
