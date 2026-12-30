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
