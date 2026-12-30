//! How the program is installed, replaced by hand and removed: what will be written and deleted, and in which order.
//! `lumbak_platform::install` does it, and a trial only says it. Nothing here looks at the PC.
use crate::lumbi::here;
use crate::migrate::LINKS;
use crate::names::{EXE, NAME, PUBLISHER};
use crate::update::Version;
use std::fmt;
use std::path::{Path, PathBuf};

/// Where everything of ours goes. (The tests have places of their own.)
#[derive(Clone, Debug)]
pub struct Roots {
    /// The program's folder.
    pub place: PathBuf,
    /// The user's Start menu.
    pub menu: PathBuf,
    /// The settings' folder.
    pub data: PathBuf,
    /// The entry among Windows' installed apps, under `HKEY_CURRENT_USER`.
    pub entry: String,
    /// The task at log on.
    pub task: String,
    pub old: OldRoots,
}

/// Where the old lumbak (v1) is. Its entry, its shortcut and its task have the names of ours: `docs/MIGRATE.md`.
#[derive(Clone, Debug)]
pub struct OldRoots {
    /// Where its installer puts it, and the key whose own value says so when the user chose another place.
    pub place: PathBuf,
    pub key: String,
    /// What its bar holds while it runs.
    pub one: String,
    /// It starts with Windows: a value under Run, which is the switch; Windows' own mark that it was turned off in its Startup
    /// apps; and a task, which only starts it sooner.
    pub run: String,
    pub approved: String,
    pub value: String,
    pub task: Option<String>,
}

impl Roots {
    pub fn exe(&self) -> PathBuf {
        self.place.join(EXE)
    }
    /// The one to put in place, and the one there was: the updater's names too (`platform::update::Files`).
    pub fn new_exe(&self) -> PathBuf {
        self.exe().with_added_extension("new")
    }
    pub fn old_exe(&self) -> PathBuf {
        self.exe().with_added_extension("old")
    }
    pub fn shortcut(&self) -> PathBuf {
        self.menu.join(format!("{NAME}.lnk"))
    }
}

// ---- What was asked

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Install,
    Remove,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    /// Nothing of this: the program runs.
    Run,
    /// The file was opened, with nothing said.
    Bare,
    Do { what: What, quiet: bool, trial: bool },
    /// It asks for this and for something else: not guessed at. (`--data` would seem to keep the real one safe.)
    Wrong,
}

/// `args`: those after the program's name. The old lumbak, which takes this file for a setup of its own, says `/S /UPDATE /R /ARGS
/// --updated`, and its `install.ps1` less: silently, an update, and start it when done. That is `--install --quiet`: what was
/// started always is, and as the taskbar.
pub fn asked(args: &[String]) -> Asked {
    let has = |flag: &str| args.iter().any(|a| a == flag);
    if has("/S") || args.first().is_some_and(|a| a.starts_with('/')) {
        let known = |a: &String| matches!(a.as_str(), "/S" | "/UPDATE" | "/R" | "/ARGS" | "--updated" | "--trial");
        return if has("/S") && args.iter().all(known) { Asked::Do { what: What::Install, quiet: true, trial: has("--trial") } } else { Asked::Wrong };
    }
    let what = match (has("--install"), has("--uninstall")) {
        (false, false) if args.is_empty() => return Asked::Bare,
        (false, false) => return Asked::Run,
        (true, false) => What::Install,
        (false, true) => What::Remove,
        (true, true) => return Asked::Wrong,
    };
    let known = |a: &String| matches!(a.as_str(), "--install" | "--uninstall" | "--quiet" | "--trial");
    if args.iter().all(known) { Asked::Do { what, quiet: has("--quiet"), trial: has("--trial") } } else { Asked::Wrong }
}

/// What installing this file is, beside the one that is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    New,
    /// Another version is there, or one that doesn't say which it is.
    Update(Option<Version>),
    Back(Version),
    Same,
}

/// `there`: the program in its place, and the version it says.
pub fn offer(mine: Version, there: Option<Option<Version>>) -> Offer {
    match there {
        None => Offer::New,
        Some(Some(version)) if version == mine => Offer::Same,
        Some(Some(version)) if version > mine => Offer::Back(version),
        Some(version) => Offer::Update(version),
    }
}

/// The old lumbak, beside what is to be installed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Old {
    #[default]
    None,
    /// Its uninstaller, which takes all of it away but its settings; and its program.
    Goes { uninstaller: PathBuf, exe: PathBuf },
    /// It is there, and what its entry names is not its uninstaller in its place: nothing of it is run.
    Stays,
}

/// `said`: how what has our name among the installed apps is uninstalled. `folder`: where the old one was installed. What the
/// entry says is only compared: what will be run is the file of that folder.
pub fn old(said: Option<&str>, folder: &Path) -> Old {
    let Some(said) = said.map(str::trim).filter(|said| !said.ends_with("\" --uninstall")) else { return Old::None };
    let uninstaller = folder.join("uninstall.exe");
    let named = said.strip_prefix('"').and_then(|said| said.strip_suffix('"')).unwrap_or(said);
    let on_a_drive = matches!(named.as_bytes(), [drive, b':', b'\\', ..] if drive.is_ascii_alphabetic());
    if on_a_drive && named.to_lowercase() == uninstaller.to_string_lossy().to_lowercase() { Old::Goes { uninstaller, exe: folder.join("lumbak.exe") } } else { Old::Stays }
}

// ---- The plan

/// One thing to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    MakeFolder(PathBuf),
    /// This program is written there.
    Write(PathBuf),
    /// The copy that runs from that file is asked to end, and it and its guard are waited for.
    End(PathBuf),
    /// The old lumbak's own uninstaller is run, and waited for until nothing of the old one is left to be deleted: what has
    /// its names would go with it.
    OldAway { uninstaller: PathBuf, exe: PathBuf },
    /// The old one's files are left, and it starts with Windows no more.
    OldStays,
    /// The option is saved in that folder. (The copy that starts makes the task or takes it away.)
    WithWindows(bool, PathBuf),
    /// The file written takes the place of the one there is, if any, and is started and watched.
    Place { new: PathBuf, exe: PathBuf },
    Shortcut { at: PathBuf, exe: PathBuf },
    Entry { key: String, version: String },
    /// Windows' taskbar and its banners, if what that folder says is that they were left hidden.
    GiveBack(PathBuf),
    NoTask(String),
    /// If it is there.
    Delete(PathBuf),
    DeleteEntry(String),
    /// Only if nothing is left in it.
    DeleteFolder(PathBuf),
    /// The sign-ins to Claude that were made from lumbak, each in its folder in that one.
    SignIns(PathBuf),
}

/// What there is before installing.
#[derive(Clone, Debug, Default)]
pub struct Found {
    /// Ours, and not the old one's.
    pub entry: bool,
    pub shortcut: bool,
    pub old: Old,
}

/// `with_windows`: what the user chose; None leaves the option as it is.
pub fn install(roots: &Roots, found: &Found, version: Version, with_windows: Option<bool>) -> Vec<Step> {
    let (exe, new) = (roots.exe(), roots.new_exe());
    // All that can fail by itself (no room, no permission) comes before the one that runs is told to end.
    let mut steps = vec![Step::MakeFolder(roots.place.clone()), Step::Write(new.clone()), Step::End(exe.clone())];
    // (After ours has ended, which that uninstaller would kill by its name; and before anything it would delete is written.)
    match &found.old {
        Old::None => {}
        Old::Goes { uninstaller, exe } => steps.push(Step::OldAway { uninstaller: uninstaller.clone(), exe: exe.clone() }),
        Old::Stays => steps.push(Step::OldStays),
    }
    // (With nobody running who could write over it.)
    steps.extend(with_windows.map(|on| Step::WithWindows(on, roots.data.clone())));
    steps.push(Step::Place { new, exe: exe.clone() });
    // A user who deleted the shortcut doesn't want it back with each version.
    if found.shortcut || !found.entry {
        steps.push(Step::Shortcut { at: roots.shortcut(), exe });
    }
    steps.push(Step::Entry { key: roots.entry.clone(), version: version.to_string() });
    steps.push(Step::Delete(roots.old_exe()));
    steps
}

/// `data`: the names in the settings' folder, if the settings go too.
pub fn remove(roots: &Roots, found: &Found, data: Option<&[String]>) -> Vec<Step> {
    // Nothing is taken away before Windows' taskbar is back.
    let mut steps = vec![Step::End(roots.exe()), Step::GiveBack(roots.data.clone())];
    // (With the old lumbak installed again over this one, what has the name of both is its.)
    let ours_only = found.old == Old::None;
    if ours_only {
        steps.extend([Step::NoTask(roots.task.clone()), Step::Delete(roots.shortcut())]);
    }
    if let Some(names) = data {
        steps.extend(names.iter().filter(|name| ours(name)).map(|name| Step::Delete(roots.data.join(name))));
        steps.extend(["claude", "antigravity"].map(|of| Step::SignIns(roots.data.join(of))));
        let hears = here::folder(&roots.data);
        steps.extend(here::files().map(|name| Step::Delete(hears.join(name))));
        steps.extend([Step::DeleteFolder(hears), Step::DeleteFolder(roots.data.join(LINKS)), Step::DeleteFolder(roots.data.clone())]);
    }
    steps.extend([Step::Delete(roots.new_exe()), Step::Delete(roots.old_exe())]);
    if ours_only {
        steps.push(Step::DeleteEntry(roots.entry.clone()));
    }
    // (Last: it may be the one that is doing this.)
    steps.extend([Step::Delete(roots.exe()), Step::DeleteFolder(roots.place.clone())]);
    steps
}

/// Whether a file of the settings' folder is one lumbak writes. One missing here is left where it is, and the folder
/// with it.
fn ours(name: &str) -> bool {
    // (The shortcuts that came from the old lumbak.)
    if let Some((folder, link)) = name.split_once('\\') {
        return folder == LINKS && link.ends_with(".lnk") && !link.contains('\\');
    }
    const FILES: [&str; 9] = ["settings.toml", "state.toml", "started.toml", "banners.toml", "update.toml", "taskbar.txt", "tray.bin", "last.log", "before.log"];
    // (`store`'s: the copy of a damaged one, and one that was being written: `<name>.<process>.tmp`.)
    let number = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let written = |name: &str| name.strip_suffix(".tmp").and_then(|n| n.rsplit_once('.')).filter(|(_, process)| number(process)).map(|(n, _)| n.to_string());
    let plain = written(name).unwrap_or_else(|| name.strip_suffix(".bad").or(name.strip_suffix(".new")).unwrap_or(name).to_string());
    FILES.contains(&plain.as_str())
}

/// What a trial says of it.
impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Step::MakeFolder(at) => write!(f, "make the folder {}", at.display()),
            Step::Write(at) => write!(f, "write this program to {}", at.display()),
            Step::End(exe) => write!(f, "ask the copy that runs from {} to end, and wait for it and its guard", exe.display()),
            Step::OldAway { uninstaller, .. } => write!(f, "run the old lumbak's own {} /S, which keeps its settings, and wait for its entry to be gone", uninstaller.display()),
            Step::OldStays => write!(f, "leave the old lumbak's files, whose uninstaller isn't in its place, and have it start with Windows no more"),
            Step::WithWindows(on, data) => write!(f, "save start_with_windows = {on} in {}", data.join("settings.toml").display()),
            Step::Place { new, exe } => write!(f, "rename {} to {}, start it as the taskbar and watch it; if it ends, put the one before back", new.display(), exe.display()),
            Step::Shortcut { at, exe } => write!(f, "write the shortcut {} to \"{}\" --take", at.display(), exe.display()),
            Step::Entry { key, version } => write!(f, r"write the entry HKCU\{key}, version {version}"),
            Step::GiveBack(data) => write!(f, "give back Windows' taskbar and banners, if {} says they are hidden", data.display()),
            Step::NoTask(name) => write!(f, "delete the task at log on \"{name}\""),
            Step::Delete(at) => write!(f, "delete {}", at.display()),
            Step::DeleteEntry(key) => write!(f, r"delete the entry HKCU\{key}"),
            Step::DeleteFolder(at) => write!(f, "delete the folder {}, if nothing else is in it", at.display()),
            Step::SignIns(at) => write!(f, "delete the sign-ins that were made from lumbak, in {}", at.display()),
        }
    }
}

// ---- The entry among Windows' installed apps

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Text(String),
    Number(u32),
}

/// `size` in bytes. (A path can't have a quote in it, so between quotes it is one word whatever it is.)
pub fn entry(roots: &Roots, version: &str, size: u64) -> Vec<(&'static str, Value)> {
    let exe = roots.exe().display().to_string();
    let text = |s: &str| Value::Text(s.to_string());
    vec![
        ("DisplayName", text(NAME)),
        ("DisplayVersion", text(version)),
        ("DisplayIcon", text(&exe)),
        ("Publisher", text(PUBLISHER)),
        ("InstallLocation", text(&roots.place.display().to_string())),
        ("UninstallString", Value::Text(format!("\"{exe}\" --uninstall"))),
        ("QuietUninstallString", Value::Text(format!("\"{exe}\" --uninstall --quiet"))),
        ("EstimatedSize", Value::Number(u32::try_from(size / 1024).unwrap_or(u32::MAX))),
        ("NoModify", Value::Number(1)),
        ("NoRepair", Value::Number(1)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roots() -> Roots {
        Roots { place: r"C:\p".into(), menu: r"C:\m".into(), data: r"C:\d".into(), entry: r"Software\e".into(), task: "t".into(), old: old_roots() }
    }

    fn old_roots() -> OldRoots {
        let name = || "o".to_string();
        OldRoots { place: r"C:\o".into(), key: name(), one: name(), run: name(), approved: name(), value: name(), task: None }
    }

    fn goes() -> Old {
        Old::Goes { uninstaller: r"C:\o\uninstall.exe".into(), exe: r"C:\o\lumbak.exe".into() }
    }

    fn version(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    fn ask(args: &str) -> Asked {
        asked(&args.split_whitespace().map(String::from).collect::<Vec<_>>())
    }

    fn at(steps: &[Step], step: impl Fn(&Step) -> bool) -> usize {
        steps.iter().position(step).expect("a step is missing")
    }

    #[test]
    fn only_a_bare_start_or_its_own_flags_ask_for_this() {
        assert_eq!(ask(""), Asked::Bare);
        for args in ["--take", "--trial", "--quit-after 5", "--quiet", "--restore", "--trial --data x"] {
            assert_eq!(ask(args), Asked::Run, "{args}");
        }
        assert_eq!(ask("--install"), Asked::Do { what: What::Install, quiet: false, trial: false });
        assert_eq!(ask("--trial --uninstall --quiet"), Asked::Do { what: What::Remove, quiet: true, trial: true });
    }

    #[test]
    fn what_it_does_not_know_beside_its_flags_stops_it() {
        for args in ["--install --uninstall", "--uninstall --data x", "--install --take"] {
            assert_eq!(ask(args), Asked::Wrong, "{args}");
        }
    }

    #[test]
    fn what_the_old_one_starts_its_update_with_is_a_quiet_install() {
        let quiet = |trial| Asked::Do { what: What::Install, quiet: true, trial };
        for args in ["/S /UPDATE /R /ARGS --updated", "/S /UPDATE /R", "/S /R"] {
            assert_eq!(ask(args), quiet(false), "{args}");
        }
        assert_eq!(ask("--trial /S /UPDATE /R /ARGS --updated"), quiet(true));
        for args in ["/S --take", "/UPDATE /R", "/P /R", "/S /D=C:\\x", "/S --uninstall", "/s"] {
            assert_eq!(ask(args), Asked::Wrong, "{args}");
        }
    }

    #[test]
    fn only_the_uninstaller_in_its_place_is_run() {
        let old = |said: &str| old(Some(said), Path::new(r"C:\Some one\lumbak"));
        let goes = Old::Goes { uninstaller: r"C:\Some one\lumbak\uninstall.exe".into(), exe: r"C:\Some one\lumbak\lumbak.exe".into() };
        for said in [r#""C:\Some one\lumbak\uninstall.exe""#, r"c:\some one\LUMBAK\Uninstall.exe"] {
            assert_eq!(old(said), goes, "{said}");
        }
        for said in [
            r#""C:\Some one\lumbak\uninstall.exe" /S"#,
            r#""C:\Some one\lumbak\..\lumbak\uninstall.exe""#,
            r#""C:\other\uninstall.exe""#,
            r#""C:\Some one\lumbak\other.exe""#,
            r"\\server\lumbak\uninstall.exe",
            "uninstall.exe",
            "cmd /c x",
            "",
        ] {
            assert_eq!(old(said), Old::Stays, "{said}");
        }
        assert_eq!((old(r#""C:\Programs\lumbak\lumbak.exe" --uninstall"#), super::old(None, Path::new(r"C:\x"))), (Old::None, Old::None));
        assert_eq!(super::old(Some(r"\\server\x\uninstall.exe"), Path::new(r"\\server\x")), Old::Stays);
    }

    /// Ours is written down first, so that a full disk leaves the old one as it was; and nothing with a name of both before the
    /// old one is gone.
    #[test]
    fn the_old_one_goes_before_anything_of_its_names_is_written() {
        let steps = install(&roots(), &Found { old: goes(), ..Found::default() }, version("2.0.0"), Some(false));
        let away = at(&steps, |s| matches!(s, Step::OldAway { .. }));
        assert_eq!(steps[..away], [Step::MakeFolder(r"C:\p".into()), Step::Write(r"C:\p\lumbak.exe.new".into()), Step::End(r"C:\p\lumbak.exe".into())]);
        // (Its shortcut goes with it: ours is made.)
        assert!(at(&steps, |s| matches!(s, Step::Shortcut { .. })) > away && at(&steps, |s| matches!(s, Step::Entry { .. })) > away);
        let steps = install(&roots(), &Found { old: Old::Stays, ..Found::default() }, version("2.0.0"), None);
        assert!(at(&steps, |s| *s == Step::OldStays) < at(&steps, |s| matches!(s, Step::Place { .. })) && !steps.iter().any(|s| matches!(s, Step::OldAway { .. })));
    }

    #[test]
    fn with_the_old_one_back_what_has_its_name_is_its() {
        let steps = remove(&roots(), &Found { old: goes(), ..Found::default() }, None);
        assert!(!steps.iter().any(|s| matches!(s, Step::NoTask(_) | Step::DeleteEntry(_)) || *s == Step::Delete(roots().shortcut())));
        assert!(steps.contains(&Step::Delete(roots().exe())));
    }

    #[test]
    fn the_offer_is_about_the_version_there_is() {
        let mine = version("1.2.3");
        assert_eq!(offer(mine, None), Offer::New);
        assert_eq!(offer(mine, Some(Some(mine))), Offer::Same);
        assert_eq!(offer(mine, Some(None)), Offer::Update(None));
        assert_eq!(offer(mine, Some(Some(version("1.2.3-nightly.4")))), Offer::Update(Some(version("1.2.3-nightly.4"))));
        assert_eq!(offer(mine, Some(Some(version("1.3.0")))), Offer::Back(version("1.3.0")));
    }

    #[test]
    fn the_new_file_is_written_before_the_one_that_runs_ends() {
        let steps = install(&roots(), &Found::default(), version("1.0.0"), Some(true));
        let (write, end) = (at(&steps, |s| matches!(s, Step::Write(_))), at(&steps, |s| matches!(s, Step::End(_))));
        let (option, place) = (at(&steps, |s| matches!(s, Step::WithWindows(true, _))), at(&steps, |s| matches!(s, Step::Place { .. })));
        assert!(write < end && end < option && option < place);
    }

    #[test]
    fn a_shortcut_the_user_deleted_does_not_come_back() {
        let has = |entry, shortcut| install(&roots(), &Found { entry, shortcut, old: Old::None }, version("1.0.0"), None).iter().any(|s| matches!(s, Step::Shortcut { .. }));
        assert_eq!([has(false, false), has(true, true), has(true, false)], [true, true, false]);
    }

    #[test]
    fn nothing_is_deleted_before_the_taskbar_is_back() {
        let steps = remove(&roots(), &Found::default(), Some(&["settings.toml".into()]));
        let back = at(&steps, |s| matches!(s, Step::GiveBack(_)));
        assert!(steps[..back].iter().all(|s| matches!(s, Step::End(_))));
        assert_eq!(steps[steps.len() - 2..], [Step::Delete(r"C:\p\lumbak.exe".into()), Step::DeleteFolder(r"C:\p".into())]);
    }

    #[test]
    fn the_settings_stay_unless_asked() {
        assert!(!remove(&roots(), &Found::default(), None).iter().any(|s| matches!(s, Step::Delete(at) | Step::DeleteFolder(at) if at.starts_with(r"C:\d"))));
    }

    #[test]
    fn only_files_of_ours_go_from_the_settings_folder() {
        for name in ["settings.toml", "state.toml.bad", "state.toml.1234.tmp", "taskbar.txt.new", "last.log", r"links\Work.lnk"] {
            assert!(ours(name), "{name}");
        }
        for name in ["photo.png", "settings.toml.old", "settings.toml.tmp", "settings.toml.x1.tmp", "my.settings.toml", "", ".bad", "..", "links", r"links\x\a.lnk", r"links\a.exe", r"other\a.lnk"] {
            assert!(!ours(name), "{name}");
        }
    }

    #[test]
    fn the_command_that_removes_it_is_quoted() {
        let roots = Roots { place: r"C:\Some one & co\p".into(), ..roots() };
        let entry = entry(&roots, "1.0.0", 3 << 20);
        let of = |name: &str| entry.iter().find(|(n, _)| *n == name).unwrap().1.clone();
        assert_eq!(of("UninstallString"), Value::Text(r#""C:\Some one & co\p\lumbak.exe" --uninstall"#.into()));
        assert_eq!(of("EstimatedSize"), Value::Number(3072));
    }
}
