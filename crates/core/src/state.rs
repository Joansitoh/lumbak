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
        store::save(dir, FILE, &self.values())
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
mod tests {
    use super::*;

    fn keys(list: &[&str]) -> Vec<String> {
        list.iter().map(|x| x.to_string()).collect()
    }

    /// Once, and only to who is new: not to somebody with settings, whatever the state says, nor again once it was closed.
    #[test]
    fn the_tour_comes_once_and_to_who_is_new() {
        let dir = store::default_dir().join("tour");
        _ = std::fs::remove_dir_all(&dir);
        let asked = || (State::load(&dir).wants_tour(crate::settings::Settings::are_there(&dir)), crate::settings::Settings::are_there(&dir));
        assert_eq!(asked(), (true, false));
        // (Pins alone are nothing chosen.)
        State { pins: keys(&["a"]), ..State::default() }.save(&dir).unwrap();
        assert_eq!(asked(), (true, false));
        State { welcomed: true, ..State::default() }.save(&dir).unwrap();
        assert_eq!(asked(), (false, false));
        State::default().save(&dir).unwrap();
        crate::settings::Settings::default().save(&dir).unwrap();
        assert_eq!(asked(), (false, true));
    }

    #[test]
    fn what_another_bar_has_is_added_and_nothing_taken() {
        let pair = |app: &str, file: &str| (app.to_string(), file.to_string());
        let mut s = State { pins: keys(&["b", r"C:\d.exe"]), ..State::default() };
        assert_eq!(bring(&mut s, &[pair("a", "a"), pair("B", "b"), pair("Desk", r"c:\D.exe"), pair("c", "c"), pair("a", "a")]), 2);
        assert_eq!(s.pins, ["b", r"C:\d.exe", "a", "c"]);
        assert_eq!(bring(&mut s, &[pair("c", "c")]), 0);
    }

    #[test]
    fn saved_and_loaded() {
        let dir = store::default_dir().join("state");
        _ = std::fs::remove_dir_all(&dir);
        assert_eq!(State::load(&dir), State::default());
        let mut s = State { pins: keys(&[r"shell:AppsFolder\Some.App_x!App", r"C:\Año\a.exe"]), tray_shown: keys(&["7820AE73-23E3-4229-82C1-E41CB67D5B9C"]), tray_hidden: keys(&[r"C:\t.exe:3"]), tray_gone: keys(&[r"C:\u.exe:1"]), tile_sizes: vec![(r"C:\Año\a.exe".into(), (2, 2))], windows: vec![("Acme.A".into(), r"C:\a.exe".into()), ("x".into(), "x".into())], windows_off: keys(&["x"]), icons: vec![(r"C:\Año\a.exe".into(), r"D:\a.png".into())], plain: keys(&["MSEdge"]), looks: vec![("MSEdge".into(), IconLook { glow: 30, ..IconLook::NONE })], tiles_unfolded: true, hooks_learnt: 2, calendar_folded: true, update_asked: 1_800_000_000, update_sought: 1_800_000_060, update_tried: "1.2.3".into(), update_told: "1.2.4".into(), welcomed: true, moved: true, talk_muted: keys(&[r"microphone|C:\Año\a.exe"]), mail_marks: vec![Some(Mark { valid: 1_797_868_506, last: 4_294_967_295 }), None, Some(Mark { valid: 1, last: 0 })], ..State::default() };
        let area = |left, top, right, bottom| Area { left, top, right, bottom };
        s.float = Float { on: true, at: Some(Place { area: area(-900, 40, -540, 620), monitor: area(-1920, 0, 0, 1080), dpi: 144, ..Place::default() }) };
        s.vault = Float { on: false, ..s.float.clone() };
        s.save(&dir).unwrap();
        assert_eq!(State::load(&dir), s);
        let clean = s.clone();
        s.pins.push(r"c:\Año\A.EXE".into());
        s.save(&dir).unwrap();
        assert_eq!(State::load(&dir), clean);
    }

    /// Whoever wrote it: a place that is none is no place.
    #[test]
    fn a_place_that_makes_no_sense_is_none() {
        for line in [&["1", "2", "3"][..], &["0"; 9], &["9", "9", "1", "1", "0", "0", "9", "9", "96"], &["0", "0", "9", "9", "0", "0", "x", "9", "96"], &["0", "0", "9", "999999", "0", "0", "9", "9", "96"]] {
            assert_eq!(Float::from_line(true, &keys(line)), Float { on: true, at: None }, "{line:?}");
        }
    }

    #[test]
    fn a_file_from_before_an_app_had_a_look_reads_the_same() {
        let dir = store::default_dir().join("state-old");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(FILE), "plain_icons = [\"MSEdge\"]\n").unwrap();
        let s = State::load(&dir);
        assert_eq!(own_icons::look(IconLook { scale: 70, ..IconLook::NONE }, &s.plain, &s.looks, "MSEdge"), IconLook::NONE);
    }

    #[test]
    fn folders_are_saved_and_loaded() {
        let dir = store::default_dir().join("state-folders");
        _ = std::fs::remove_dir_all(&dir);
        let of = |id, name: &str, apps: &[&str]| Folder { id, name: name.into(), sign: (id == 3).then_some(folders::SIGNS[0]), apps: keys(apps) };
        let mut s = State { pins: keys(&["a", "b", "c", "d", "e"]), folders: vec![of(1, "", &["a", "b"]), of(3, "The \"work\" \\ año", &["d", "e"])], ..State::default() };
        let key = s.folders[1].key();
        own_icons::choose(&mut s.icons, &key, Some(r"D:\a.png"));
        own_icons::give(&mut s.looks, &key, IconLook { glow: 30, ..IconLook::NONE });
        s.save(&dir).unwrap();
        assert_eq!(State::load(&dir), s);
        // (As they have always been: an older lumbak finds its folders.)
        let text = std::fs::read_to_string(dir.join(FILE)).unwrap();
        assert!(text.contains("folder_2 = [\"d\", \"e\"]\n"));
        assert_eq!(store::load(&dir, FILE).lists("folder_").count(), 2);
    }

    #[test]
    fn folders_from_before_they_had_names_read_the_same() {
        let dir = store::default_dir().join("state-old-folders");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(FILE), "pins = [\"x\", \"a\", \"b\", \"c\", \"d\"]\nfolder_1 = [\"a\", \"b\"]\nfolder_2 = [\"c\", \"d\"]\n").unwrap();
        let s = State::load(&dir);
        let of = |id, apps: &[&str]| Folder { id, apps: keys(apps), ..Folder::default() };
        assert_eq!((&s.pins, &s.folders), (&keys(&["x", "a", "b", "c", "d"]), &vec![of(1, &["a", "b"]), of(2, &["c", "d"])]));
        s.save(&dir).unwrap();
        assert_eq!(State::load(&dir), s);
    }

    #[test]
    fn a_folder_of_the_file_that_is_none_takes_nothing_from_the_next() {
        let dir = store::default_dir().join("state-odd-folders");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(FILE), "folder_1 = [\"a\"]\nfolder_2 = [\"c\", \"d\"]\nfolders = [\"1||One\", \"2||Two\"]\n").unwrap();
        assert_eq!(State::load(&dir).folders, [Folder { id: 2, name: "Two".into(), apps: keys(&["c", "d"]), ..Folder::default() }]);
    }

    #[test]
    fn pins() {
        let mut s = State::default();
        for (app, at) in [("a", None), ("b", None), ("c", Some(0)), ("d", Some(99)), ("A", None)] {
            pin(&mut s, app, at);
        }
        assert_eq!(s.pins, ["c", "a", "b", "d"]);
        pin(&mut s, "C", Some(2));
        assert_eq!(s.pins, ["a", "b", "c", "d"]);
        move_pin(&mut s, 3, 0);
        move_pin(&mut s, 1, 99);
        move_pin(&mut s, 4, 0);
        assert_eq!(s.pins, ["d", "b", "c", "a"]);
        unpin(&mut s, "B");
        unpin(&mut s, "not there");
        assert_eq!(s.pins, ["d", "c", "a"]);
        assert!(is_pinned(&s, "D") && !is_pinned(&s, "b"));
    }

    /// The pins, and the bar as it is arranged from them, after `apps` land on `bar`; `x` and `y` are open and not pinned.
    fn landed(pins: &[&str], apps: &[&str], bar: &[&str]) -> (String, String) {
        let mut s = State { pins: keys(pins), ..State::default() };
        let order = land(&mut s, &keys(apps), &keys(bar));
        assert_eq!(arrange(&s.pins, &keys(&["x", "y"]), &order), order);
        (s.pins.concat(), order.concat())
    }

    #[test]
    fn what_is_let_go_on_the_bar_is_pinned_where_it_was() {
        let all = ["a", "b", "c", "x", "y"];
        let bar = |at: usize| [&all[..at], &[COMING], &all[at..]].concat();
        let on = |apps: &[&str], at| landed(&all[..3], apps, &bar(at));
        let is = |pins: &str, order: &str| (pins.to_string(), order.to_string());
        assert_eq!(on(&["n"], 0), is("nabc", "nabcxy"));
        assert_eq!(on(&["n"], 1), is("anbc", "anbcxy"));
        assert_eq!(on(&["n"], 4), is("abcn", "abcxny"));
        assert_eq!(on(&["n", "m"], 2), is("abnmc", "abnmcxy"));
        // One that was pinned moves, both ways, and isn't there twice; one that was only open is pinned.
        assert_eq!(on(&["C"], 0), is("Cab", "Cabxy"));
        assert_eq!(on(&["a"], 5), is("bca", "bcxya"));
        assert_eq!(on(&["a"], 1), is("abc", "abcxy"));
        assert_eq!(landed(&all[..3], &["n"], &all), is("abcn", "abcxyn"));
    }

    #[test]
    fn an_open_app_let_go_among_the_pins_is_one() {
        let mut s = State { pins: keys(&["a", "b"]), ..State::default() };
        assert_eq!(land(&mut s, &keys(&["x"]), &keys(&["a", COMING, "b", "x"])), ["a", "x", "b"]);
        assert_eq!(s.pins, ["a", "x", "b"]);
    }

    #[test]
    fn let_go_on_the_bar_it_is_out_of_its_folder() {
        let folder = |apps: &[&str]| Folder { id: 1, apps: keys(apps), ..Folder::default() };
        let mut s = State { pins: keys(&["a", "b", "c", "d"]), folders: vec![folder(&["a", "b", "c"])], ..State::default() };
        assert_eq!(land(&mut s, &keys(&["b"]), &keys(&["a", "b", "c", "d", COMING])), ["a", "c", "d", "b"]);
        assert_eq!((&s.pins, &s.folders), (&keys(&["a", "c", "d", "b"]), &vec![folder(&["a", "c"])]));
    }

    #[test]
    fn start_has_the_bars_pins_until_they_are_changed_there() {
        let mut s = State { pins: keys(&["a", "b"]), ..State::default() };
        pin(&mut s, "c", None);
        assert_eq!(s.start_pins(), ["a", "b", "c"]);
        pin_to_start(&mut s, "B", false);
        pin_to_start(&mut s, "d", true);
        pin_to_start(&mut s, "D", true);
        unpin(&mut s, "a");
        assert_eq!((s.start_pins(), s.pins.clone()), (keys(&["a", "c", "d"]), keys(&["b", "c"])));
        assert!(is_on_start(&s, "A") && !is_on_start(&s, "b"));
    }

    /// A bar with two pins, and a Windows' Start with three: one is the bar's, known there by an id of its own.
    fn with_windows() -> State {
        let of = |app: &str, file: &str| (app.to_string(), file.to_string());
        State { pins: keys(&[r"C:\a.exe", "b"]), windows: vec![of("x", "x"), of("Acme.A", r"c:\A.exe"), of("B", "B"), of("y", "y")], ..State::default() }
    }

    #[test]
    fn windows_pins_follow_starts_own_each_app_once() {
        assert_eq!(with_windows().start_pins(), [r"C:\a.exe", "b", "x", "y"]);
    }

    fn order_start(s: &mut State, order: &[String]) {
        on_start(s, |own| own.pins = order.to_vec());
    }

    /// The bar's stay as they are, and those of Windows' that are last as they were still are Windows'.
    #[test]
    fn put_in_order_they_are_starts_own_but_for_those_that_would_be_there_anyway() {
        let mut s = with_windows();
        order_start(&mut s, &keys(&[r"C:\a.exe", "b", "x", "y"]));
        assert_eq!(s.start, None, "nothing was moved");
        order_start(&mut s, &keys(&["b", r"C:\a.exe", "x", "y"]));
        assert_eq!((s.start_pins(), &s.start, s.pins.len()), (keys(&["b", r"C:\a.exe", "x", "y"]), &Some(keys(&["b", r"C:\a.exe"])), 2));
        order_start(&mut s, &keys(&["y", "b"]));
        assert_eq!(s.start_pins(), ["y", "b", r"C:\a.exe", "x"], "one that wasn't said stays");
        assert_eq!(s.start, Some(keys(&["y", "b", r"C:\a.exe"])));
    }

    #[test]
    fn one_of_windows_taken_off_leaves_start_following_the_bar() {
        let mut s = with_windows();
        pin_to_start(&mut s, "X", false);
        assert_eq!((s.start_pins(), &s.start, s.windows.len()), (keys(&[r"C:\a.exe", "b", "y"]), &None, 4));
    }

    #[test]
    fn one_that_is_in_both_is_taken_off_both() {
        let mut s = with_windows();
        pin_to_start(&mut s, r"C:\a.exe", false);
        pin_to_start(&mut s, "b", false);
        assert_eq!(s.start_pins(), ["x", "y"]);
    }

    #[test]
    fn one_taken_off_can_be_pinned_again_and_is_starts_own() {
        let mut s = with_windows();
        pin_to_start(&mut s, "x", false);
        pin_to_start(&mut s, "x", true);
        assert_eq!(s.start_pins(), [r"C:\a.exe", "b", "x", "y"]);
        assert_eq!(s.start, Some(keys(&[r"C:\a.exe", "b", "x"])));
    }

    #[test]
    fn one_taken_off_here_and_in_windows_shows_if_it_is_pinned_there_again() {
        let mut s = with_windows();
        let had = s.windows.clone();
        pin_to_start(&mut s, "x", false);
        assert!(!s.windows_has(had.clone()));
        assert!(!is_on_start(&s, "x"));
        assert!(s.windows_has(Vec::new()) && s.windows_has(had));
        assert!(is_on_start(&s, "x"));
    }

    fn named(folders: &[Folder]) -> Vec<String> {
        folders.iter().map(|f| format!("{}:{}", f.name, f.apps.concat())).collect()
    }

    /// Its folders are the bar's until something is changed in either place from Start; and from then on each has its own.
    #[test]
    fn starts_folders_are_the_bars_until_they_are_changed_there() {
        let mut s = State { pins: keys(&["a", "b", "c", "d"]), folders: vec![Folder { id: 4, name: "Bar".into(), apps: keys(&["b", "c"]), ..Folder::default() }], ..State::default() };
        assert_eq!(s.start_buttons(), ["a", "folder:4\nb\nc", "d"]);
        on_start(&mut s, |own| folders::rename(own, "folder:4", "Start"));
        assert_eq!((named(&s.folders), named(&s.start_folders)), (keys(&["Bar:bc"]), keys(&["Start:bc"])));
        let bar = s.start_buttons();
        on_start(&mut s, |own| folders::put(own, "d", "a", &bar));
        assert_eq!((s.start_pins().concat(), s.pins.concat()), ("adbc".to_string(), "abcd".to_string()));
        folders::undo(&mut s, "folder:4");
        assert_eq!((named(&s.folders), named(&s.start_folders)), (vec![], keys(&["Start:bc", ":ad"])));
        // Taken off Start, it is out of its folder; and one alone is none.
        pin_to_start(&mut s, "B", false);
        assert_eq!((named(&s.start_folders), s.start_pins().concat()), (keys(&[":ad"]), "adc".to_string()));
    }

    /// One of Windows' own Start, in a folder, is lumbak's from then on: gone there, the folder is whole.
    #[test]
    fn one_of_windows_put_in_a_folder_is_starts_own() {
        let mut s = with_windows();
        let bar = s.start_buttons();
        on_start(&mut s, |own| folders::put(own, "x", "b", &bar));
        assert_eq!((&s.start, s.start_pins()), (&Some(keys(&[r"C:\a.exe", "b", "x"])), keys(&[r"C:\a.exe", "b", "x", "y"])));
        s.windows_has(Vec::new());
        assert_eq!(s.start_buttons(), [r"C:\a.exe", "folder:1\nb\nx"]);
        // Undone, nothing moves.
        on_start(&mut s, |own| folders::undo(own, "folder:1"));
        assert_eq!((s.start_folders().len(), s.start_buttons().len()), (0, 3));
    }

    #[test]
    fn starts_folders_are_saved_apart_and_an_odd_one_takes_only_itself() {
        let dir = store::default_dir().join("state-start-folders");
        _ = std::fs::remove_dir_all(&dir);
        let of = |id, name: &str, apps: &[&str]| Folder { id, name: name.into(), apps: keys(apps), ..Folder::default() };
        let s = State { pins: keys(&["a", "b", "c"]), folders: vec![of(1, "Bar", &["a", "b"])], start: Some(keys(&["c", "b", "x"])), start_folders: vec![of(1, "Start", &["b", "x"])], ..State::default() };
        s.save(&dir).unwrap();
        assert_eq!(State::load(&dir), s);
        assert_eq!(store::load(&dir, FILE).lists("folder_").count(), 1, "an older lumbak finds the bar's alone");
        let odd = "pins = [\"a\", \"b\"]\nstart_pins = [\"c\", \"d\"]\nstart_folder_1 = [\"c\"]\nstart_folder_2 = [\"d\", \"e\"]\nstart_folders = [\"x\", \"|zz|Two\"]\n";
        std::fs::write(dir.join(FILE), odd).unwrap();
        let s = State::load(&dir);
        assert_eq!((named(&s.start_folders), s.start_pins().concat(), s.folders.len()), (keys(&["Two:de"]), "cde".to_string(), 0));
        // (With no pins of its own they mean nothing.)
        std::fs::write(dir.join(FILE), odd.replace("start_pins", "other")).unwrap();
        assert_eq!((State::load(&dir).start_folders.len(), State::load(&dir).start_buttons().concat()), (0, "ab".to_string()));
    }

    #[test]
    fn a_start_with_nothing_pinned_is_told_from_one_that_follows_the_bar() {
        let dir = store::default_dir().join("state-start");
        let mut s = State { pins: keys(&["a"]), ..State::default() };
        pin_to_start(&mut s, "a", false);
        s.save(&dir).unwrap();
        assert_eq!((State::load(&dir).start, State::load(&dir).pins), (Some(Vec::new()), keys(&["a"])));
    }

    #[test]
    fn order_of_the_buttons() {
        assert_eq!(arrange(&keys(&["p1", "p2", "P1"]), &keys(&["x", "P2", "y", "X"]), &[]), ["p1", "p2", "x", "y"]);
        assert_eq!(arrange(&[], &keys(&["b", "a"]), &[]), ["b", "a"]);
        assert!(arrange(&[], &[], &[]).is_empty());
    }

    #[test]
    fn an_app_that_is_not_pinned_keeps_its_place_among_the_pins() {
        let before = keys(&["x", "p1", "y", "z", "p2"]);
        assert_eq!(arrange(&keys(&["p1", "p2"]), &keys(&["x", "Y", "z", "new"]), &before), ["x", "p1", "y", "z", "p2", "new"]);
    }

    #[test]
    fn what_it_came_after_may_have_closed() {
        let before = keys(&["p1", "gone", "x", "p2"]);
        assert_eq!(arrange(&keys(&["p1", "p2"]), &keys(&["x"]), &before), ["p1", "x", "p2"]);
    }

    #[test]
    fn one_pinned_or_unpinned_where_it_is_does_not_move() {
        let before = keys(&["p1", "x", "p2"]);
        assert_eq!(arrange(&keys(&["p1", "x", "p2"]), &keys(&["x"]), &before), before);
        assert_eq!(arrange(&keys(&["p2"]), &keys(&["p1", "x"]), &before), before);
    }

    #[test]
    fn the_pins_follow_the_bar() {
        let mut s = State { pins: keys(&["a", "b", "c"]), ..State::default() };
        order_pins(&mut s, &keys(&["C", "x", "a", "b"]));
        assert_eq!(s.pins, ["c", "a", "b"]);
    }
}
