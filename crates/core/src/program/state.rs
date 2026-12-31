//! What the user arranged by hand on the bar, and what the updater remembers. Not options: Settings doesn't show them.
use crate::line_up::LineUp;
use crate::own_icons;
use crate::folders::{self, Folder};
use crate::icon_look::IconLook;
use crate::mail::imap::ear::Mark;
use crate::resume::Place;
use crate::store::{self, Table, Value};
use crate::wins::Area;
use std::io;
use std::path::Path;

const FILE: &str = "state.toml";

/// The place kept on the bar for what is being dragged onto it, among the buttons' keys. (It is no app that starts, so it
/// goes in no folder: `folders::joins`.)
pub const COMING: &str = "hwnd:coming";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// Pinned apps, in order: `shell:AppsFolder\...` or the path of the exe, as the open windows' buttons
    /// name their app. Compared ignoring ASCII case.
    pub pins: Vec<String>,
    /// The Start menu's own, once the user has changed them there; none: they are the bar's.
    pub start: Option<Vec<String>>,
    /// And its own folders, which go with those: while they are the bar's, so are the folders ([`State::start_folders`]).
    pub start_folders: Vec<Folder>,
    /// How big the tiles of a Start that has them are, those that aren't of the usual size: the app, or the folder whatever it holds.
    pub tile_sizes: Vec<(String, crate::tiles::Size)>,
    /// Those of Windows' own Start as last read, in its order, which follow them (`crate::start_pins`): each app's key, and
    /// the program it starts, which the bar may know it by; or the key again. None while the option is off.
    pub windows: Vec<(String, String)>,
    /// Those of them the user took off here, by their keys. In Windows' they stay.
    pub windows_off: Vec<String>,
    /// Those that go together in a folder (`crate::folders`), and what each folder has of its own.
    pub folders: Vec<Folder>,
    /// The tray's icons on the bar, and those kept away in its drawer, in order (`crate::drawer`), by
    /// `Item::id` of the platform's tray.
    // ponytail: those of programs long gone stay. A limit when somebody has hundreds.
    pub tray_shown: Vec<String>,
    pub tray_hidden: Vec<String>,
    /// And those that are neither on the bar nor behind its arrow.
    pub tray_gone: Vec<String>,
    /// The icon chosen for an app: its key, and the picture's file (`crate::own_icons`).
    pub icons: Vec<(String, String)>,
    /// The apps left out of the look the icons are given (`crate::icon_look`): each has the one it has of its own in
    /// `looks`, or none.
    pub plain: Vec<String>,
    pub looks: Vec<(String, IconLook)>,
    /// All the rows of quick actions show in Windows 10's notifications panel, not only the first (`crate::action_center`).
    pub tiles_unfolded: bool,
    /// How many times a part of the bar was hooked to another edge, up to where the hint that tells of it is needed no more.
    pub hooks_learnt: i64,
    /// The month under the quick settings is one line, with the clock in the status pill (`crate::settings::Settings::clock_in_status`).
    pub calendar_folded: bool,
    /// When a newer version was last asked for and an answer came (seconds since 1970; 0: never), and the
    /// last one that was put in place (or nothing): offered again, it did not run.
    pub update_asked: i64,
    pub update_tried: String,
    /// And when it was last asked for, answered or not.
    pub update_sought: i64,
    /// The newer version the user was told of: once.
    pub update_told: String,
    /// The version whose news were shown (none yet, or it is a first install: then there is nothing new to tell).
    pub news_seen: String,
    /// Of the nightlies' news, a mark for each line: those of the last one shown, and those that had been told by then.
    pub news_lines: Vec<String>,
    pub news_known: Vec<String>,
    /// The welcome tour was seen, or skipped.
    pub welcomed: bool,
    /// Who came from the old lumbak was asked what to bring from it, and answered. Until then it is asked at every start, whatever was
    /// chosen here meanwhile; and what the old one had is there until then.
    pub moved: bool,
    /// That administrators' windows can be worked with was said, and the user wants no more of it.
    pub admin_told: bool,
    /// What lumbak has muted of the apps in a call and must give back, as lines (`crate::talk::Owed`).
    pub talk_muted: Vec<String>,
    /// How the last new password was made (`crate::vault::make::Recipe::line`): only what was chosen, and nothing of what came out.
    pub vault_make: String,
    pub float: Float,
    /// Where the passwords were left the last time they were free on the screen (`on` says nothing here): a place, and nothing of them.
    pub vault: Float,
    /// Up to where the new messages of each mailbox were told (`crate::mail::imap::ear::Mark`), in the order the settings have them; none:
    /// never yet. Two numbers: nothing of a message, nor whose they are.
    pub mail_marks: Vec<Option<Mark>>,
}

/// A mailbox's line there, and back.
fn mark_line(mark: &Option<Mark>) -> String {
    mark.map_or(String::new(), |mark| format!("{} {}", mark.valid, mark.last))
}

fn mark_from(line: &str) -> Option<Mark> {
    let (valid, last) = line.split_once(' ')?;
    Some(Mark { valid: valid.parse().ok()?, last: last.parse().ok()? })
}

/// The big player off its bar, free on the screen: whether the user left it so, and where. (Never what it plays.)
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Float {
    pub on: bool,
    pub at: Option<Place>,
}

impl Float {
    /// Its box, all of its monitor, and that one's dpi.
    fn line(&self) -> Vec<String> {
        let of = |a: &Area| [a.left, a.top, a.right, a.bottom];
        self.at.iter().flat_map(|p| [of(&p.area), of(&p.monitor)].concat().into_iter().chain([p.dpi as i32])).map(|n| n.to_string()).collect()
    }

    fn from_line(on: bool, line: &[String]) -> Float {
        let numbers: Vec<i32> = line.iter().filter_map(|n| n.parse().ok()).filter(|n: &i32| n.abs() < 1 << 16).collect();
        let area = |n: &[i32]| Area { left: n[0], top: n[1], right: n[2], bottom: n[3] };
        let whole = |a: &Area| a.right > a.left && a.bottom > a.top;
        let at = (numbers.len() == 9 && line.len() == 9).then(|| Place { area: area(&numbers), monitor: area(&numbers[4..]), dpi: numbers[8].max(1) as u32, ..Place::default() });
        Float { on, at: at.filter(|p| whole(&p.area) && whole(&p.monitor)) }
    }
}


impl State {
    /// `state.toml` in `dir`, without repeated keys.
    pub fn load(dir: &Path) -> State {
        State::from_table(&store::load(dir, FILE))
    }

    pub(crate) fn from_table(t: &Table) -> State {
        let list = |key| arrange(t.list(key).unwrap_or_default(), &[], &[]);
        // (Their apps are in lists of their own, all that a file from before they had names has; the rest is a line for
        // each in the same order, under a key that doesn't begin as those do, for an older lumbak to pass it over.)
        let folders = |each: &str, all| {
            let about = t.list(all).unwrap_or_default();
            t.lists(each).enumerate().map(|(n, apps)| Folder::from_line(about.get(n).map_or("", |line| line), apps.to_vec())).collect()
        };
        let start = t.list("start_pins").map(|pins| arrange(pins, &[], &[]));
        let start_folders = folders("start_folder_", "start_folders");
        let folders = folders("folder_", "folders");
        let windows = own_icons::from_lines(t.list("windows_start").unwrap_or_default());
        let mut s = State { pins: list("pins"), start, start_folders, tile_sizes: crate::tiles::from_lines(t.list("tile_sizes").unwrap_or_default()), windows, windows_off: list("windows_start_off"), folders, tray_shown: list("tray_shown"), tray_hidden: list("tray_hidden"), tray_gone: list("tray_gone"), icons: own_icons::from_lines(t.list("app_icons").unwrap_or_default()), plain: list("plain_icons"), looks: own_icons::looks(t.list("icon_looks").unwrap_or_default()), tiles_unfolded: t.flag("tiles_unfolded").unwrap_or(false), hooks_learnt: t.int("hooks_learnt").unwrap_or(0), calendar_folded: t.flag("calendar_folded").unwrap_or(false), update_asked: t.int("update_asked").unwrap_or(0), update_tried: t.text("update_tried").unwrap_or_default().to_string(), update_sought: t.int("update_sought").unwrap_or(0), update_told: t.text("update_told").unwrap_or_default().to_string(), news_seen: t.text("news_seen").unwrap_or_default().to_string(), news_lines: list("news_lines"), news_known: list("news_known"), welcomed: t.flag("welcomed").unwrap_or(false), moved: t.flag("moved").unwrap_or(false), admin_told: t.flag("admin_told").unwrap_or(false), talk_muted: list("talk_muted"), vault_make: t.text("vault_make").unwrap_or_default().to_string(), float: Float::from_line(t.flag("player_free").unwrap_or(false), t.list("player_at").unwrap_or_default()), vault: Float::from_line(false, t.list("vault_at").unwrap_or_default()), mail_marks: t.list("mail_told").unwrap_or_default().iter().map(|line| mark_from(line)).collect() };
        s.tidy();
        s
    }

    /// The folders in order ([`folders::tidy`]), the bar's and the Start menu's own.
    pub(crate) fn tidy(&mut self) {
        folders::tidy(self);
        if let Some(pins) = &mut self.start {
            let mut own = State { pins: std::mem::take(pins), folders: std::mem::take(&mut self.start_folders), ..State::default() };
            folders::tidy(&mut own);
            (*pins, self.start_folders) = (own.pins, own.folders);
        } else {
            self.start_folders.clear();
        }
    }

    pub fn save(&self, dir: &Path) -> io::Result<()> {
        store::save_behind(dir, FILE, &self.values())
    }

    pub(crate) fn values(&self) -> Vec<(String, Value)> {
        let list = |l: &[String]| Value::List(l.to_vec());
        let names: Vec<String> = (1..=self.folders.len()).map(|n| format!("folder_{n}")).collect();
        let on_start: Vec<String> = (1..=self.start_folders.len()).map(|n| format!("start_folder_{n}")).collect();
        let mut all = vec![("pins", list(&self.pins))];
        all.extend(self.start.iter().map(|pins| ("start_pins", list(pins))));
        if !on_start.is_empty() {
            all.extend(on_start.iter().map(String::as_str).zip(self.start_folders.iter().map(|f| list(&f.apps))));
            all.push(("start_folders", Value::List(self.start_folders.iter().map(Folder::line).collect())));
        }
        if !self.tile_sizes.is_empty() {
            all.push(("tile_sizes", Value::List(crate::tiles::lines(&self.tile_sizes))));
        }
        all.extend([("windows_start", Value::List(own_icons::lines(&self.windows))), ("windows_start_off", list(&self.windows_off))]);
        all.extend(names.iter().map(String::as_str).zip(self.folders.iter().map(|f| list(&f.apps))));
        all.extend([("folders", Value::List(self.folders.iter().map(Folder::line).collect())), ("tray_shown", list(&self.tray_shown)), ("tray_hidden", list(&self.tray_hidden)), ("tray_gone", list(&self.tray_gone)), ("app_icons", Value::List(own_icons::lines(&self.icons))), ("plain_icons", list(&self.plain)), ("icon_looks", Value::List(own_icons::look_lines(&self.looks))), ("tiles_unfolded", Value::Bool(self.tiles_unfolded)), ("hooks_learnt", Value::Int(self.hooks_learnt)), ("calendar_folded", Value::Bool(self.calendar_folded)), ("update_asked", Value::Int(self.update_asked)), ("update_tried", Value::Text(self.update_tried.clone())), ("update_sought", Value::Int(self.update_sought)), ("update_told", Value::Text(self.update_told.clone())), ("news_seen", Value::Text(self.news_seen.clone())), ("news_lines", list(&self.news_lines)), ("news_known", list(&self.news_known)), ("welcomed", Value::Bool(self.welcomed)), ("moved", Value::Bool(self.moved)), ("admin_told", Value::Bool(self.admin_told)), ("talk_muted", list(&self.talk_muted)), ("vault_make", Value::Text(self.vault_make.clone())), ("player_free", Value::Bool(self.float.on)), ("player_at", Value::List(self.float.line())), ("vault_at", Value::List(self.vault.line())), ("mail_told", Value::List(self.mail_marks.iter().map(mark_line).collect()))]);
        all.into_iter().map(|(key, value)| (key.to_string(), value)).collect()
    }

    /// The tour comes by itself: to somebody who has chosen nothing yet (there is no settings file) and hasn't seen it.
    pub fn wants_tour(&self, settings_there: bool) -> bool {
        !settings_there && !self.welcomed
    }

    /// What the Start menu has pinned: its own, and those of Windows' that are not among them nor were taken off.
    pub fn start_pins(&self) -> Vec<String> {
        let own = self.ours_on_start();
        let theirs = self.windows.iter().filter(|(app, file)| find(own, file).is_none() && find(&self.windows_off, app).is_none());
        arrange(own, &theirs.map(|(app, _)| app.clone()).collect::<Vec<_>>(), &[])
    }

    /// Those that go together there.
    pub fn start_folders(&self) -> &[Folder] {
        if self.start.is_some() { &self.start_folders } else { &self.folders }
    }

    /// What the Start menu shows of them: each folder in the place of the first of its apps.
    pub fn start_buttons(&self) -> Vec<String> {
        folders::fold(&self.start_pins(), self.start_folders())
    }

    fn ours_on_start(&self) -> &[String] {
        self.start.as_deref().unwrap_or(&self.pins)
    }

    /// Windows' own Start has these now. One that was taken off here and is no longer there is forgotten: pinned there
    /// again, it shows. Whether anything changed.
    pub fn windows_has(&mut self, pins: Vec<(String, String)>) -> bool {
        let off = self.windows_off.len();
        self.windows_off.retain(|app| pins.iter().any(|(pin, _)| pin.eq_ignore_ascii_case(app)));
        std::mem::replace(&mut self.windows, pins) != self.windows || off != self.windows_off.len()
    }

    /// The Start menu's own list, to change it: from now on it doesn't follow the bar's.
    pub fn own_start(&mut self) -> &mut Vec<String> {
        if self.start.is_none() {
            self.start_folders.clone_from(&self.folders);
        }
        self.start.get_or_insert_with(|| self.pins.clone())
    }
}

pub(crate) fn find(list: &[String], app: &str) -> Option<usize> {
    list.iter().position(|x| x.eq_ignore_ascii_case(app))
}

pub fn is_pinned(s: &State, app: &str) -> bool {
    find(&s.pins, app).is_some()
}

pub fn is_on_start(s: &State, app: &str) -> bool {
    find(&s.start_pins(), app).is_some()
}

/// Pin `app` to the Start menu, last of its own, or take it off. The bar's pins stay as they are, and Windows' too: one of
/// those only shows no more.
pub fn pin_to_start(s: &mut State, app: &str, on: bool) {
    let own = find(s.ours_on_start(), app);
    if on {
        if !is_on_start(s, app) {
            s.own_start().push(app.to_string());
        }
        return;
    }
    if let Some(at) = own {
        s.own_start().remove(at);
        s.start_folders.iter_mut().for_each(|f| f.apps.retain(|x| !x.eq_ignore_ascii_case(app)));
        s.start_folders.retain(|f| f.apps.len() > 1);
    }
    let theirs = s.windows.iter().filter(|(pin, file)| pin.eq_ignore_ascii_case(app) || file.eq_ignore_ascii_case(app)).map(|(pin, _)| pin.clone());
    s.windows_off = arrange(&s.windows_off, &theirs.collect::<Vec<_>>(), &[]);
}

/// What the Start menu has pinned is changed by the rules of the bar's (`crate::folders`), as if it were a bar with those pins and
/// those folders. If anything was changed they are its own from here, but for the pins of Windows' that are where they would be
/// anyway, and in no folder: they still go with Windows'.
pub fn on_start<R>(s: &mut State, change: impl FnOnce(&mut State) -> R) -> R {
    let was = State { pins: s.start_pins(), folders: s.start_folders().to_vec(), ..State::default() };
    let mut now = was.clone();
    let out = change(&mut now);
    let order = arrange(&now.pins, &was.pins, &[]);
    if order == was.pins && now.folders == was.folders {
        return out;
    }
    let had = s.start.clone();
    let least = order.iter().rposition(|app| now.folders.iter().any(|f| find(&f.apps, app).is_some())).map_or(0, |last| last + 1);
    for n in least..=order.len() {
        s.start = Some(order[..n].to_vec());
        if s.start_pins() == order {
            s.start_folders = now.folders;
            return out;
        }
    }
    s.start = had;
    out
}

/// Pin `app` at that place among the pins, or last. One already pinned moves there, or stays.
pub fn pin(s: &mut State, app: &str, at: Option<usize>) {
    match (find(&s.pins, app), at) {
        (Some(from), Some(to)) => move_pin(s, from, to),
        (Some(_), None) => {}
        (None, at) => {
            let end = s.pins.len();
            s.pins.insert(at.unwrap_or(end).min(end), app.to_string());
        }
    }
}

/// Another bar's pins, each by its key and by the program it starts: those that aren't here go last, in their order. How many.
pub fn bring(s: &mut State, theirs: &[(String, String)]) -> usize {
    let had = s.pins.len();
    for (app, file) in theirs {
        if find(&s.pins, app).is_none() && find(&s.pins, file).is_none() {
            pin(s, app, None);
        }
    }
    s.pins.len() - had
}

pub fn unpin(s: &mut State, app: &str) {
    s.pins.retain(|x| !x.eq_ignore_ascii_case(app));
    folders::leave(s, app);
    folders::tidy(s);
}

/// `to` is the pin's place once moved; past the end is the end. No pin at `from`: nothing happens.
pub fn move_pin(s: &mut State, from: usize, to: usize) {
    if from < s.pins.len() {
        let app = s.pins.remove(from);
        s.pins.insert(to.min(s.pins.len()), app);
    }
}

/// The pins go in the order their apps have on the bar.
pub fn order_pins(s: &mut State, bar: &[String]) {
    s.pins.line_up_by_key(|pin| find(bar, pin).unwrap_or(usize::MAX));
}

/// `apps` were let go on the bar, whose apps are `bar` with [`COMING`] where they land (last, without it): they are pinned
/// there, in their order, wherever they were before, also in a folder. The bar's apps from then on.
pub fn land(s: &mut State, apps: &[String], bar: &[String]) -> Vec<String> {
    let mut bar: Vec<String> = bar.iter().filter(|b| find(apps, b).is_none()).cloned().collect();
    apps.iter().for_each(|app| unpin(s, app));
    let at = find(&bar, COMING).unwrap_or(bar.len());
    let place = bar[..at].iter().filter(|b| is_pinned(s, b)).count();
    apps.iter().rev().for_each(|app| pin(s, app, Some(place)));
    bar.retain(|b| b != COMING);
    bar.splice(at..at, apps.iter().cloned());
    bar
}

/// The buttons on the bar: the pins in their order, open or not, and the other open apps. Those keep
/// the place they had in `before`, the buttons as they were, also among the pins: after whatever
/// they came after. New ones go last, in the order of `open`. Each app once.
pub fn arrange(pins: &[String], open: &[String], before: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let add = |out: &mut Vec<String>, apps: &[String]| {
        for app in apps {
            if find(out, app).is_none() {
                out.push(app.clone());
            }
        }
    };
    add(&mut out, pins);
    for (n, app) in before.iter().enumerate() {
        if find(open, app).is_some() && find(&out, app).is_none() {
            let after = before[..n].iter().rev().find_map(|b| find(&out, b));
            out.insert(after.map_or(0, |i| i + 1), app.clone());
        }
    }
    add(&mut out, open);
    out
}

#[cfg(test)]
mod tests;
