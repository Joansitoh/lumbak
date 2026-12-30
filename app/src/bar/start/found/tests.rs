use super::super::super::seen::{Seen, looked_at};
use super::*;
use lumbak_core::search::Item;
use lumbak_core::settings::Look;

/// Start of a made-up user, with a few apps and a setting.
fn start() -> Start {
    let mut start = Start::of_nobody();
    let apps = ["Internet Reader", "Invoices", "Paint"].map(|name| Item { name: name.into(), key: format!(r"C:\Made up\{name}.exe"), ..Default::default() });
    let page = Item { name: "Installed apps".into(), key: "page:SettingsPageApps".into(), sign: Some('\u{E71D}'), ..Default::default() };
    start.index = Index::new(apps.into_iter().chain([page]).collect());
    start.stamp = Some(0);
    start
}

const FILES: [(&str, bool); 4] = [(r"C:\Made up\Work\2026\Invoice 114.xlsx", false), (r"C:\Made up\Work\Inbox", true), (r"C:\Made up\Paint.lnk", false), (r"D:\Interview with a very long name that nobody would read to its end.txt", false)];

fn open(look: Look, start: &mut Start) -> Result<Seen> {
    let mut seen = Seen::on(Settings { look, start_menu: StartMenu::Tile, ..Settings::default() }, 1.0, (1200, 760))?;
    let Seen { bar, engine, painter, .. } = &mut seen;
    bar.start(engine, painter, start, &[])?;
    Ok(seen)
}

fn typed(seen: &mut Seen, start: &mut Start, text: &str) -> Result<()> {
    text.encode_utf16().try_for_each(|unit| seen.bar.start_typed(&seen.painter, start, unit))
}

#[test]
fn in_every_menu_the_files_come_after_the_apps_and_enter_opens_them() -> Result<()> {
    for look in [Look::Islands, Look::Macos, Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista] {
        let mut start = start();
        let mut seen = open(look, &mut start)?;
        typed(&mut seen, &mut start, "in")?;
        // The arrow goes to the second of what was found, and it stays there when the files come.
        seen.bar.start_key(&seen.painter, &mut start, 0x28)?;
        start.pretend_found("in", &FILES);
        assert_eq!(seen.bar.start_read(&seen.painter, &mut start, Some(false))?, None);
        if std::env::var_os("LUMBAK_SHOTS").is_some() {
            std::thread::sleep(std::time::Duration::from_millis(700));
            seen.bar.start_icons(&seen.painter, &mut start)?;
            looked_at(&seen, &format!("found-{look:?}"))?;
        }
        let Some(Ask::Start(second)) = seen.bar.start_key(&seen.painter, &mut start, 0x0D)? else { panic!("{look:?}") };
        assert!(second.ends_with("Internet Reader.exe"), "{look:?}: {second}");
        // The last is a file; and a click on it opens it, by its path.
        seen.bar.start_key(&seen.painter, &mut start, 0x23)?;
        let last = seen.bar.start_key(&seen.painter, &mut start, 0x0D)?;
        assert!(matches!(&last, Some(Ask::File(path)) if FILES.iter().any(|f| f.0 == path)), "{look:?}: {last:?}");
        // Typed further, what still may be it stays until the rest is known.
        typed(&mut seen, &mut start, "v")?;
        assert_eq!(start.hunt.files.len(), 1);
    }
    Ok(())
}

/// lumbak's own options are found in every menu, as settings; and the one chosen is the one the settings are to go to.
#[test]
fn lumbaks_own_options_are_found_too() -> Result<()> {
    crate::lang::choose(lumbak_core::settings::Language::Es);
    for look in [Look::Islands, Look::Macos, Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista] {
        let mut start = start();
        let mut seen = open(look, &mut start)?;
        start.has_ours(&seen.painter, &Settings { look, ..Settings::default() })?;
        typed(&mut seen, &mut start, "iconos")?;
        if std::env::var_os("LUMBAK_SHOTS").is_some() {
            std::thread::sleep(std::time::Duration::from_millis(700));
            looked_at(&seen, &format!("ours-{look:?}"))?;
        }
        let Some(Ask::Start(key)) = seen.bar.start_key(&seen.painter, &mut start, 0x0D)? else { panic!("{look:?}") };
        assert!(start.leads(&key, RECT::default()), "{look:?}: {key}");
        assert!(start.led().is_some_and(|to| to.0.called().starts_with("Iconos (")), "{look:?}");
        // An app's key is no option of ours; and what is only said of one isn't its name.
        assert!(!start.leads(r"C:\Made up\Paint.exe", RECT::default()) && start.led().is_none());
        assert!(start.results("i", 8).iter().all(|i| start.tag(*i, "") != "lumbak"));
    }
    Ok(())
}

/// Each kind of thing has its menu, inside the monitor and with nothing of lumbak's own; and once it goes the search is as it was.
#[test]
fn what_was_found_has_a_menu_and_the_search_is_still_there_after() -> Result<()> {
    use crate::Act;
    use lumbak_core::offers::Do;
    use lumbak_core::state::State;
    for look in [Look::Islands, Look::Macos, Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista] {
        let mut start = start();
        let mut seen = open(look, &mut start)?;
        typed(&mut seen, &mut start, "in")?;
        start.pretend_found("in", &FILES);
        seen.bar.start_read(&seen.painter, &mut start, Some(false))?;
        seen.bar.start_key(&seen.painter, &mut start, 0x23)?;
        // What Enter is for, before and after.
        let last = seen.bar.start_key(&seen.painter, &mut start, 0x0D)?;
        assert!(matches!(last, Some(Ask::File(_))), "{look:?}: {last:?}");
        let key = seen.bar.start_asks(&seen.engine, &seen.painter, &start, &State::default(), None, None)?.unwrap();
        assert_eq!(last, asks(Do::Open, &key), "{look:?}");
        let acts: Vec<Act> = seen.bar.acts().into_iter().map(|a| a.0).collect();
        assert!(acts.contains(&Act::Thing(Do::CopyPath)) && acts.contains(&Act::Thing(Do::Details)), "{look:?}: {acts:?}");
        assert!(acts.iter().all(|act| matches!(act, Act::Thing(_))), "{look:?}: {acts:?}");
        for (_, at) in seen.bar.acts() {
            assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= 1200.0 && at.y + at.h <= 760.0, "{look:?}: {at:?}");
        }
        if std::env::var_os("LUMBAK_SHOTS").is_some() {
            std::thread::sleep(std::time::Duration::from_millis(700));
            seen.bar.start_icons(&seen.painter, &mut start)?;
            looked_at(&seen, &format!("found-menu-{look:?}"))?;
        }
        seen.bar.menu_away()?;
        assert!(!seen.bar.menu_shown() && seen.bar.starting(), "{look:?}");
        assert_eq!(seen.bar.start_key(&seen.painter, &mut start, 0x0D)?, last, "{look:?}");
        typed(&mut seen, &mut start, "v")?;
        assert_eq!(start.hunt.asked, "inv", "{look:?}");
    }
    Ok(())
}

#[test]
fn a_thing_keeps_its_number_and_all_goes_with_the_menu() {
    let mut start = start();
    start.pretend_found("in", &FILES);
    let first = start.results("in", 8);
    let files: Vec<&str> = first.iter().filter(|i| **i >= MORE).map(|i| &*start.entry(*i).name).collect();
    assert_eq!(files, ["Inbox", "Invoice 114.xlsx", "Interview with a very long name that nobody would read to its end.txt"]);
    let inbox = *first.iter().find(|i| &*start.entry(**i).name == "Inbox").unwrap();
    start.pretend_found("inb", &FILES[1..2]);
    assert!(start.results("inb", 8).contains(&inbox));
    assert_eq!([start.tag(inbox, "s"), start.tag(0, "s"), start.tag(3, "s")], [r"Made up\Work", "", "s"]);
    assert_eq!(start.opens(inbox), Ask::File(FILES[1].0.into()));
    start.rest();
    assert!(start.hunt.all.is_empty() && start.hunt.files.is_empty() && start.hunt.seeker.is_none());
}

#[test]
fn a_shortcut_to_an_app_that_shows_is_not_there_twice() {
    let mut start = start();
    start.pretend_found("paint", &FILES[2..3]);
    assert_eq!(start.results("paint", 8), [2]);
}

#[test]
fn nothing_is_said_of_what_is_still_looked_for() {
    let mut start = start();
    assert!(start.results("zzz", 8).is_empty() && start.knows());
    start.hunt.looking = true;
    start.hunt.none = false;
    assert!(!start.knows() && start.looking());
    // (Once there was nothing it stays said, until something is found.)
    start.hunt.none = true;
    assert!(start.knows());
}

#[test]
fn the_light_stays_on_what_the_user_went_to() {
    let place = |i| Place { key: Key::Thing(i), at: Shape { x: 0.0, y: 0.0, w: 1.0, h: 1.0, r: 0.0 } };
    let (was, now) = ([place(1), place(2), place(3)], [place(9), place(1), place(3)]);
    assert_eq!(again(&now, gone_to(&was, Some(2))), Some(2));
    assert_eq!(again(&now, gone_to(&was, Some(1))), None); // it is gone
    assert_eq!(gone_to(&was, Some(0)), None); // nobody went there
}

#[test]
fn most_files_have_the_icon_of_their_kind() {
    let of = |path: &str, kind| pictured(&Item { key: path.into(), kind, ..Default::default() }.into());
    assert_eq!(of(r"C:\a.b\Notes.TXT", search::Kind::File), "*.txt");
    assert_eq!(of(r"C:\a.b\LICENSE", search::Kind::File), "*.");
    assert_eq!(of(r"C:\a\x.exe", search::Kind::File), r"C:\a\x.exe");
    assert_eq!(of(r"C:\a.b", search::Kind::Folder), r"C:\a.b");
}
