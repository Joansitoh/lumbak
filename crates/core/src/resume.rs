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
/// Windows' own coordinates end sooner than this.
const FAR: i32 = 1 << 16;
/// The question goes by itself after this.
pub const ASKED: Duration = Duration::from_secs(120);
/// How long an app has to bring its window before the next one's turn.
pub const WAIT: Duration = Duration::from_secs(15);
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
    pub place: Place,
}

// ---- What is remembered

/// The apps there are, kept as the bar hears of them.
#[derive(Default)]
pub struct Memory(Vec<(App, Option<Instant>)>);

impl Memory {
    /// These are open now. With the session `ending`, those no longer there were closed by that.
    pub fn saw(&mut self, open: Vec<App>, ending: bool, now: Instant) {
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
    let line = |app: &App| {
        let Place { area: a, monitor: m, dpi, .. } = app.place;
        let how = app.place.maximised as u8 | (app.place.minimised as u8) << 1;
        format!("{how}|{}|{}|{}|{}|{}|{}|{}|{}|{dpi}|{}", a.left, a.top, a.right, a.bottom, m.left, m.top, m.right, m.bottom, app.id)
    };
    let apps = apps.iter().filter(|a| starts(&a.id)).take(MOST).map(line).collect();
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
    for app in table.list("apps")?.iter().filter_map(|line| app(line)) {
        if apps.len() < MOST && !apps.iter().any(|a| a.id.eq_ignore_ascii_case(&app.id)) {
            apps.push(app);
        }
    }
    Some(apps)
}

fn app(line: &str) -> Option<App> {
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
    Some(App { id: id.into(), place: Place { area, maximised: how & 1 != 0, minimised: how & 2 != 0, monitor, dpi } })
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

/// The question, and once it is answered the apps opening one by one.
pub struct Back {
    left: VecDeque<App>,
    /// The one that is opening, and which it is of how many.
    now: Option<(App, usize, usize)>,
    /// Until when it is asked, or the one that opens is waited for.
    until: Instant,
    wait: Duration,
}

impl Back {
    /// An app that opens is waited for so long.
    pub fn new(apps: Vec<App>, wait: Duration, now: Instant) -> Self {
        Back { left: apps.into(), now: None, until: now + ASKED, wait }
    }

    /// Those it asks for.
    pub fn left(&self) -> impl Iterator<Item = &str> {
        self.left.iter().map(|a| &*a.id)
    }

    /// The one that is opening, and which it is of how many.
    pub fn opening(&self) -> Option<(&str, usize, usize)> {
        self.now.as_ref().map(|(app, n, of)| (&*app.id, *n, *of))
    }

    pub fn until(&self) -> Instant {
        self.until
    }

    /// Yes: `windows` has those an app has now.
    pub fn yes(&mut self, windows: impl Fn(&str) -> Vec<isize>, now: Instant) -> Vec<Do> {
        if self.now.is_some() {
            return Vec::new();
        }
        self.left.retain(|a| windows(&a.id).is_empty());
        let of = self.left.len();
        self.next(0, of, &windows, now).into_iter().collect()
    }

    /// To be told whenever windows come and go, and when its time is over. Whatever is open by itself is neither opened nor
    /// moved.
    pub fn look(&mut self, windows: impl Fn(&str) -> Vec<isize>, now: Instant) -> Vec<Do> {
        let Some((app, n, of)) = &self.now else {
            self.left.retain(|a| windows(&a.id).is_empty());
            if now >= self.until {
                self.left.clear();
            }
            return Vec::new();
        };
        let (n, of) = (*n, *of);
        let put = windows(&app.id).first().map(|w| Do::Put(*w, app.place));
        if put.is_none() && now < self.until {
            return Vec::new();
        }
        put.into_iter().chain(self.next(n, of, &windows, now)).collect()
    }

    fn next(&mut self, mut n: usize, of: usize, windows: &impl Fn(&str) -> Vec<isize>, now: Instant) -> Option<Do> {
        self.now = None;
        while let Some(app) = self.left.pop_front() {
            n += 1;
            if windows(&app.id).is_empty() {
                let open = Do::Open(app.id.clone());
                (self.now, self.until) = (Some((app, n, of)), now + self.wait);
                return Some(open);
            }
        }
        None
    }

    /// Nothing left to ask or to open.
    pub fn over(&self) -> bool {
        self.now.is_none() && self.left.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: Area = Area { left: 0, top: 0, right: 1920, bottom: 1080 };
    const PLACE: Place = Place { area: Area { left: 100, top: 50, right: 900, bottom: 650 }, maximised: false, minimised: false, monitor: FULL, dpi: 96 };

    fn monitor(left: i32, w: i32, h: i32, dpi: u32) -> Monitor {
        Monitor { all: Area { left, top: 0, right: left + w, bottom: h }, work: Area { left, top: 0, right: left + w, bottom: h - 48 }, dpi }
    }

    fn at(left: i32, top: i32, right: i32, bottom: i32) -> Place {
        Place { area: Area { left, top, right, bottom }, ..PLACE }
    }

    fn some(n: usize) -> App {
        App { id: format!("C:\\Apps\\app {n}.exe"), place: PLACE }
    }

    fn folder(name: &str) -> std::path::PathBuf {
        let dir = store::default_dir().join(name);
        _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn ids(apps: &[App]) -> Vec<&str> {
        apps.iter().map(|a| &*a.id).collect()
    }

    #[test]
    fn what_was_kept_is_read_once_and_only_in_another_session() {
        let dir = folder("resume");
        let apps = [some(1), App { id: "shell:AppsFolder\\Some.App_x!Main | é".into(), place: Place { maximised: true, minimised: true, dpi: 144, ..at(-1920, -7, -20, 900) } }];
        save(&dir, 10, &apps).unwrap();
        assert_eq!(take(&dir, Some(11)), apps);
        assert_eq!(take(&dir, Some(11)), [], "once");
        for session in [Some(10), None] {
            save(&dir, 10, &apps).unwrap();
            assert_eq!(take(&dir, session), []);
            assert!(!dir.join(FILE).exists());
        }
        // With nothing open, not even the file of another day stays.
        save(&dir, 10, &apps).unwrap();
        save(&dir, 11, &[]).unwrap();
        assert!(!dir.join(FILE).exists());
        forget(&dir).unwrap();
    }

    #[test]
    fn a_file_that_makes_no_sense_is_none() {
        let dir = folder("resume-bad");
        let long = vec![b'#'; LONGEST as usize + 1];
        for bad in [&b"\xff\xfe\0"[..], b"", b"session = 1", b"apps = [\"\"]", b"session = \"x\"\napps = []", b"[[[[", &long] {
            fs::write(dir.join(FILE), bad).unwrap();
            assert_eq!(take(&dir, Some(2)), []);
            assert!(!dir.join(FILE).exists());
        }
    }

    #[test]
    fn only_the_lines_that_hold_are_believed() {
        let good = "0|0|0|9|9|0|0|1920|1080|96|C:\\a.exe";
        assert!(app(good).is_some());
        let max = i32::MAX;
        for bad in [
            "", "|", "0|0|0|9|9", "x|0|0|9|9|0|0|9|9|96|C:\\a.exe",
            &format!("0|0|0|{max}|9|0|0|9|9|96|C:\\a.exe"),
            "0|9|0|0|9|0|0|9|9|96|C:\\a.exe",
            "0|0|0|9|9|0|0|0|9|96|C:\\a.exe",
            "0|0|0|9|9|0|0|9|9|0|C:\\a.exe",
            "0|0|0|9|9|0|0|9|9|96|",
        ] {
            assert_eq!(app(bad), None, "{bad}");
        }
    }

    #[test]
    fn only_what_a_taskbar_starts() {
        for good in ["C:\\Program Files\\A\\a.EXE", "shell:AppsFolder\\A.B_c!D"] {
            assert!(starts(good), "{good}");
        }
        let long = format!("C:\\{}.exe", "a".repeat(ID));
        for bad in ["", "é", "a.exe", "proc:a.exe", "hwnd:12", "\\\\other\\share\\a.exe", "C:\\a.bat", "C:\\a.exe /x", "http://a/b.exe", "shell:startup", "C:\\a\n.exe", &long] {
            assert!(!starts(bad), "{bad}");
        }
    }

    #[test]
    fn no_more_than_so_many_and_each_once() {
        let line = |n: usize| format!("\"0|0|0|9|9|0|0|9|9|96|{}\"", store_path(n));
        fn store_path(n: usize) -> String {
            format!("C:\\\\{n}.exe")
        }
        let file = |of: Vec<String>| format!("session = 1\napps = [{}]", of.join(", "));
        assert_eq!(parse(&file((0..200).map(line).collect()), 2).unwrap().len(), MOST);
        assert_eq!(parse(&file(vec![line(1), line(1).to_uppercase(), line(2)]), 2).unwrap().len(), 2);
    }

    #[test]
    fn a_window_goes_back_where_it_was() {
        let there = [monitor(0, 1920, 1080, 96), monitor(1920, 2560, 1440, 144)];
        assert_eq!(put(&PLACE, &there), Some(PLACE.area));
        // Partly out of its monitor, or over two, as the user left it.
        for place in [at(-7, 0, 960, 1040), at(1500, 100, 2700, 900)] {
            assert_eq!(put(&place, &there), Some(place.area));
        }
        assert_eq!(put(&PLACE, &[]), None);
    }

    #[test]
    fn with_its_monitor_gone_it_goes_to_the_nearest_the_same_to_the_eye() {
        let second = Place { monitor: Area { left: 1920, top: 0, right: 4480, bottom: 1440 }, dpi: 144, ..at(2070, 150, 3270, 1050) };
        assert_eq!(put(&second, &[monitor(0, 1920, 1080, 96)]), Some(Area { left: 100, top: 100, right: 900, bottom: 700 }));
        // Moved, it goes with it; and with fewer px, it is no bigger than what is free.
        let moved = Monitor { all: Area { left: -2560, top: 0, right: 0, bottom: 1440 }, work: Area { left: -2560, top: 0, right: 0, bottom: 1392 }, dpi: 144 };
        assert_eq!(put(&second, &[monitor(0, 1920, 1080, 96), moved]).unwrap().left, 100, "the nearest");
        assert_eq!(put(&second, &[moved]), Some(Area { left: -2410, top: 150, right: -1210, bottom: 1050 }));
        assert_eq!(put(&at(0, 0, 1900, 1000), &[monitor(0, 1280, 720, 96)]), Some(Area { left: 0, top: 0, right: 1280, bottom: 672 }));
    }

    /// Whatever the file says, and whatever monitors there are, all of it or its title is in sight.
    #[test]
    fn a_window_is_never_out_of_sight() {
        let monitors = [monitor(0, 1920, 1080, 96), monitor(-1280, 1280, 1024, 240)];
        let ends = [-FAR, -3000, -1, 0, 500, 5000, FAR - 1];
        for (left, top) in ends.into_iter().flat_map(|x| ends.map(|y| (x, y))) {
            for (w, h) in [(1, 1), (800, 600), (FAR, FAR)] {
                for (old, dpi) in [(FULL, 96), (Area { left: -FAR, top: -FAR, right: FAR, bottom: FAR }, 48), (Area { left: 9000, top: 9000, right: 9001, bottom: 9001 }, 960)] {
                    for maximised in [false, true] {
                        let place = Place { maximised, monitor: old, dpi, ..at(left, top, (left + w).min(FAR), (top + h).min(FAR)) };
                        let to = put(&place, &monitors).unwrap();
                        let title = ((to.left + to.right) / 2, to.top + 16);
                        let inside = |m: &Monitor| to.left >= m.work.left && to.right <= m.work.right && to.top >= m.work.top && to.bottom <= m.work.bottom;
                        assert!(monitors.iter().any(|m| m.work.has(title) || inside(m)), "{place:?}: {to:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn what_closed_as_the_session_ended_counts_and_what_the_user_closed_does_not() {
        let (now, mut m) = (Instant::now(), Memory::default());
        let after = |s| now + Duration::from_secs(s);
        m.saw(vec![some(1), some(2), some(3)], false, now);
        m.saw(vec![some(2), some(3)], false, after(10));
        assert_eq!(ids(&m.last(after(20))), ids(&[some(2), some(3)]));
        m.saw(vec![some(3)], false, after(30));
        // The end is heard two seconds later, and is long in coming.
        m.saw(vec![some(3)], true, after(32));
        m.saw(vec![], true, after(60));
        assert_eq!(ids(&m.last(after(90))), ids(&[some(2), some(3)]));
        // It is called off: they were closed, whoever did it.
        m.saw(vec![some(3)], false, after(100));
        assert_eq!(ids(&m.last(after(110))), ids(&[some(3)]));
    }

    #[test]
    fn the_last_place_of_a_window_is_the_one_kept() {
        let (now, mut m) = (Instant::now(), Memory::default());
        m.saw(vec![some(1)], false, now);
        let moved = App { place: at(0, 0, 10, 10), ..some(1) };
        m.saw(vec![moved.clone()], true, now);
        assert_eq!(m.last(now), [moved]);
    }

    /// The apps that are open, by the number in their name, each with a window of that number.
    fn open(those: &[usize]) -> impl Fn(&str) -> Vec<isize> {
        let those = those.to_vec();
        move |id| those.iter().filter(|n| some(**n).id == id).map(|n| *n as isize).collect()
    }

    #[test]
    fn one_after_another_each_window_to_its_place() {
        let now = Instant::now();
        let mut b = Back::new((1..=4).map(some).collect(), WAIT, now);
        // One opened by itself: it isn't asked for, nor moved.
        assert_eq!(b.look(open(&[2]), now), []);
        assert_eq!(b.left().count(), 3);
        assert_eq!(b.yes(open(&[2]), now), [Do::Open(some(1).id)]);
        assert_eq!(b.yes(open(&[2]), now), [], "a second click is nothing");
        assert_eq!(b.opening(), Some((&*some(1).id, 1, 3)));
        assert_eq!(b.look(open(&[2]), now), []);
        assert_eq!(b.look(open(&[1, 2]), now), [Do::Put(1, PLACE), Do::Open(some(3).id)]);
        // The third brings nothing, and meanwhile the fourth came by itself.
        assert_eq!(b.look(open(&[1, 2, 4]), now + WAIT - Duration::from_millis(1)), []);
        assert_eq!(b.look(open(&[1, 2, 4]), now + WAIT), []);
        assert!(b.over());
    }

    #[test]
    fn the_question_goes_by_itself() {
        let now = Instant::now();
        let mut b = Back::new(vec![some(1)], WAIT, now);
        b.look(open(&[]), now + ASKED - Duration::from_millis(1));
        assert!(!b.over());
        b.look(open(&[]), now + ASKED);
        assert!(b.over());
        let mut b = Back::new(vec![some(1)], WAIT, now);
        b.look(open(&[1]), now);
        assert!(b.over(), "nothing left to open");
    }
}
