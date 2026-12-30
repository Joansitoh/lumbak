use super::*;

/// Over a lumbak just installed.
fn read(settings: Option<&str>, state: Option<&str>) -> Old {
    super::read(settings, state, &Settings::default())
}

/// The installer's switch, and what else v1 has no word for, is as the user left it.
#[test]
fn what_the_old_one_says_nothing_of_stays_as_it_is_here() {
    let here = Settings { start_with_windows: false, end_task: false, accent: Accent::Fixed([1, 2, 3]), ..Settings::default() };
    let old = super::read(Some(r#"{"position":"top"}"#), None, &here);
    assert_eq!((old.settings.start_with_windows, old.settings.end_task, old.settings.accent, old.settings.position), (false, false, here.accent, Edge::Top));
    assert!(old.report.brought.contains(&(Goes::Place, 1)) && !old.report.brought.contains(&(Goes::Accent, 1)));
}

fn keys(list: &[&str]) -> Vec<String> {
    list.iter().map(|x| x.to_string()).collect()
}

fn options_of(settings: &str) -> Settings {
    read(Some(settings), None).settings
}

fn left_of(settings: &str, state: &str) -> Vec<(Stays, usize)> {
    read(Some(settings), Some(state)).report.left
}

/// As v1 writes them with nothing touched (what matters here of it).
const FRESH: &str = r##"{"style":"glass","glass":{"tint":"#ffffff","tintAlpha":0.04,"blur":1.2,"sat":1.4,"glow":0.3,"edge":0.22,"neon":0,"liquid":0},
        "iconSize":28,"barSize":0,"magnify":false,"position":"bottom","fullWidth":false,"align":"center","floating":true,"monitors":"all","perMonitor":false,
        "indicator":"dots","trayStyle":"modern","previews":true,"startMenu":"windows","startIcon":"grid","startFrequent":true,"notifyBanners":"windows","notifySound":"",
        "altTab":false,"altTabBehind":"dim","lang":"auto","updates":"stable","autoHide":false,"autoHideFull":false,"winNumbers":true,"radius":22,"accent":"#4f9dff",
        "appLooks":{},"folders":[],"bubbleOrder":[],"searchFolders":[],"charms":false,"expandWidgets":false,"schema":5,
        "widgets":[{"id":"clock-tray","type":"clock","place":"tray","opts":{"show":"both","seconds":false}}]}"##;

#[test]
fn one_nobody_touched_brings_only_what_began_otherwise_there() {
    let old = read(Some(FRESH), Some(r#"{"pins":[],"layout":[],"chevronAt":-1,"startPins":[],"soundWas":null}"#));
    assert_eq!(old.settings, Settings { start_menu: StartMenu::Windows, widgets: Vec::new(), clock_date: true, ..Settings::default() });
    assert_eq!((old.state, old.report), (State::default(), Report { brought: vec![(Goes::Widgets, 1), (Goes::Clock, 1), (Goes::Start, 1)], ..Report::default() }));
}

#[test]
fn what_a_file_doesnt_say_is_as_v1_had_it() {
    assert_eq!(options_of(r#"{"schema":5,"glass":{},"updates":"stable"}"#), Settings { start_menu: StartMenu::Windows, widgets: Vec::new(), ..Settings::default() });
}

const ALL_SET: &str = r##"{"style":"frosted","glass":{"liquid":0.6},"iconSize":36,"barSize":60,"magnify":true,"position":"left","align":"left","floating":true,"fullWidth":false,
        "monitors":"primary","perMonitor":true,"autoHide":true,"autoHideFull":true,"radius":8,"accent":"#E0508a","previews":false,"winNumbers":false,"charms":true,
        "startMenu":"board","startPosition":"","startIcon":"dots","startFrequent":false,"notifyBanners":"lumbak","notifySound":"C:\\ding.wav","lang":"pt","updates":"all",
        "altTab":true,"altTabView":"list","altTabSize":"large","altTabBehind":"peek","altTabSearch":false,"altTabHere":true,"altTabKeys":false,"expandWidgets":true,
        "searchFolders":["D:\\things"],"searchExclude":["node_modules","*.bak"],"schema":5,
        "appLooks":{"*":{"tint":"accent","tintStrength":0.4,"scale":0.8,"shadow":true},"C:\\a.exe":{"plate":"accent"},"C:\\b.exe":{"name":"Bee","image":"data:image/png;base64,AAAA"}},
        "folders":[{"id":"f1","name":"Work","apps":["C:\\c.exe","shell:AppsFolder\\D_x!App"],"color":"#ff0000","icon":"","look":""}],
        "widgets":[{"id":"s","type":"system","place":"bubble","group":"g1","opts":{"show":["gpuMem","cpu","cpuTemp","net","diskSpace"],"format":"graph","netDir":"total"}},
            {"id":"w","type":"weather","place":"bubble","group":"g1","opts":{}},{"id":"a","type":"ai","place":"dock","opts":{"sources":["zai","nobody","claude_cli"],"hide":["zai"],"format":"line","emphasis":"remaining"}},
            {"id":"c","type":"clock","place":"tray","opts":{"show":"time","seconds":true}},{"id":"m","type":"media","place":"dock","opts":{"showArtist":false}},
            {"id":"p","type":"peripherals","place":"bubble","opts":{"showValue":false,"onlyLow":true}}],
        "bubbleOrder":["w:a","tray","main","w:p","g:g1"]}"##;

#[test]
fn everything_there_is_an_equal_of_goes_over() {
    let expected = Settings {
        look: Look::Islands,
        position: Edge::Left,
        hide_automatically: true,
        screens: Screens::MainOnly,
        apps_by_monitor: true,
        islands_glass: Glass::Liquid,
        widgets: vec![Widget::Load, Widget::Ai, Widget::Devices],
        devices_many: 4,
        devices_numbers: false,
        devices_only_low: true,
        alt_tab: AltTab::List,
        alt_tab_size: AltTabSize::Large,
        alt_tab_behind: AltTabBehind::Dim,
        alt_tab_search: false,
        alt_tab_here: true,
        alt_tab_keys: false,
        alt_tab_docked: true,
        charms: true,
        corners: 8,
        accent: Accent::Fixed([0xE0, 0x50, 0x8A]),
        pill_artist: false,
        quiet_banners: true,
        load_values: vec![Load::Vram, Load::Cpu, Load::Down, Load::Up, Load::Disk],
        load_look: ValueLook::Charts,
        ai_providers: ["zai", "claude_cli"].iter().filter_map(|id| Ai::of(id)).collect(),
        ai_panel: Ai::of("zai").into_iter().collect(),
        ai_shows: AiShows::Left,
        start_menu: StartMenu::Tile,
        start_icon: StartIcon::Dots,
        start_place: StartPlace::Middle,
        search: Search { folders: vec![r"D:\things".into()], leave_out: vec!["*.bak".into()], ..Search::default() },
        clock_seconds: true,
        icon_look: IconLook { tint: Tint::Accent, strength: 40, scale: 80, ..IconLook::NONE },
        update_channel: Channel::Nightly,
        order: [Part::Lumbi, Part::Talk, Part::Ai, Part::Notes, Part::Status, Part::Clock, Part::Pill, Part::Apps, Part::Devices, Part::Load],
        language: Language::PtBr,
        ..Settings::default()
    };
    assert_eq!(options_of(ALL_SET), expected);
}

#[test]
fn what_has_no_equal_is_told_by_kind() {
    let state = r#"{"pins":[{"app":"C:\\a.exe","name":"A"}],"layouts":{"m1":["C:\\a.exe"]},"startTileSizes":{"C:\\a.exe":"wide"},"widgetFloats":{"w":{"x":1}},"lyricsView":["m"]}"#;
    let left: Vec<Stays> = left_of(ALL_SET, state).iter().map(|(what, n)| { assert_eq!(*n, 1, "{what}"); *what }).collect();
    use Stays::*;
    assert_eq!(left, [OverFullScreen, GlassColour, IconSize, Thickness, Magnifier, Alignment, StartKind, Sound, Previews, NumberKeys, SearchFolders, Widgets, IconPictures, IconEffects, AppNames, FolderLooks, MonitorOrders, TileSizes, Floats, Lyrics]);
}

#[test]
fn an_app_with_a_look_of_its_own_is_left_out_of_the_others() {
    let state = read(Some(ALL_SET), None).state;
    assert_eq!((state.plain, state.looks), (keys(&[r"C:\a.exe"]), vec![(r"C:\a.exe".to_string(), IconLook { plate: Tint::Accent, ..IconLook::NONE })]));
}

#[test]
fn what_is_in_the_folder_that_goes_is_ours_or_nobodys() {
    let (old, new) = (Path::new(r"C:\R\lumbak"), Path::new(r"C:\L\lumbak"));
    let all = [
        r"C:\a.exe", r"C:\R\lumbak\links\Work.lnk", r"c:\r\LUMBAK\Links\Año.LNK", r"C:\R\lumbak\links\dead.lnk", r"C:\R\lumbak\links\sub\x.lnk", r"C:\R\lumbak\links\..\x.lnk",
        r"C:\R\lumbak\links\a.exe", r"C:\R\lumbak\links\x.exe:y.lnk", r"C:\R\lumbak\settings.json", r"C:\R\lumbak\links\", r"C:\R\lumbaks\links\b.lnk", "MSEdge",
    ];
    let looks = [r"C:\R\lumbak\links\Work.lnk", r"C:\R\lumbak\x"].map(|app| (app.to_string(), IconLook::NONE)).to_vec();
    let folder = Folder { apps: keys(&[r"C:\R\lumbak\links\Work.lnk", r"C:\a.exe"]), ..Folder::default() };
    let mut state = State { pins: keys(&all), start: Some(keys(&all[1..5])), plain: keys(&all[3..4]), folders: vec![folder], looks, ..State::default() };
    let copies = rehome(&mut state, old, new, |link| !link.ends_with("dead.lnk"));
    let (work, year) = (r"C:\L\lumbak\links\Work.lnk", r"C:\L\lumbak\links\Año.LNK");
    // (Those of a folder are together, in its order.)
    assert_eq!(state.pins, [work, r"C:\a.exe", year, r"C:\R\lumbaks\links\b.lnk", "MSEdge"]);
    assert_eq!((state.start.unwrap(), state.plain, &state.folders[0].apps[..]), (keys(&[work, year]), vec![], &keys(&[work, r"C:\a.exe"])[..]));
    assert_eq!(state.looks, [(work.to_string(), IconLook::NONE)]);
    assert_eq!(copies, [(old.join(r"links\Work.lnk"), work.into()), (old.join(r"links\Año.LNK"), PathBuf::from(year))]);
}

#[test]
fn only_that_folder_is_its() {
    let its = |old: &str, roaming: &str| is_its_folder(Path::new(old), Path::new(roaming));
    assert!(its(r"C:\R\lumbak", r"C:\R") && its(r"C:\R\Lumbak", r"C:\R\"));
    for (old, roaming) in [(r"C:\R\lumbak2", r"C:\R"), (r"C:\R\x\lumbak", r"C:\R"), (r"C:\R", r"C:\"), (r"C:\R", r"C:\R"), (r"lumbak", ""), (r"R\lumbak", "R"), (r"C:\R\lumbak\..", r"C:\R"), (r"C:\R\lumbak\..\x", r"C:\R")] {
        assert!(!its(old, roaming), "{old}");
    }
}

/// Whatever v1 had, what it becomes is as if it had been chosen here.
#[test]
fn it_is_saved_and_read_back_the_same() {
    let dir = crate::store::default_dir().join("migrated");
    let old = read(Some(ALL_SET), Some(r#"{"pins":[{"app":"C:\\a.exe"}],"trayPins":["C:\\t.exe:3"],"startPins":["C:\\a.exe"]}"#));
    old.settings.save(&dir).unwrap();
    old.state.save(&dir).unwrap();
    assert_eq!((Settings::load(&dir), State::load(&dir)), (old.settings, old.state));
}

#[test]
fn a_bar_of_an_older_windows_is_that_one_here() {
    let look = |indicator, tray, floating: bool| options_of(&format!(r#"{{"indicator":"{indicator}","trayStyle":"{tray}","floating":{floating},"fullWidth":{}}}"#, !floating)).look;
    assert_eq!([look("line", "win10", false), look("flat", "win8", false), look("button", "win7", false)], [Look::Windows10, Look::Windows81, Look::Windows7]);
    assert_eq!([look("line", "win10", true), look("line", "modern", false), look("button", "win10", false)], [Look::Islands, Look::Base, Look::Base]);
}

#[test]
fn the_pins_are_in_the_order_they_had_on_the_bar_with_the_folders_in_their_places() {
    let settings = r#"{"folders":[{"id":"f1","name":"Work","apps":["C:\\c.exe","C:\\d.exe"]},{"id":"f2","name":"One","apps":["C:\\e.exe"]},{"id":"f3","apps":["C:\\f.exe","C:\\g.exe"]}]}"#;
    let state = r#"{"pins":[{"app":"C:\\a.exe","name":"A"},{"app":"C:\\b.exe","name":"B"},{"app":"c:\\A.exe","name":"again"},{"app":"C:\\h.exe"}],
            "layout":["C:\\b.exe","folder:f1","C:\\open.exe","folder:gone","C:\\a.exe","folder:f2"]}"#;
    let old = read(Some(settings), Some(state));
    assert_eq!(old.state.pins, [r"C:\b.exe", r"C:\c.exe", r"C:\d.exe", r"C:\a.exe", r"C:\e.exe", r"C:\h.exe", r"C:\f.exe", r"C:\g.exe"]);
    // (One of a single app is that app.)
    let of = |id, name: &str, apps: &[&str]| Folder { id, name: name.into(), apps: keys(apps), ..Folder::default() };
    assert_eq!(old.state.folders, [of(1, "Work", &[r"C:\c.exe", r"C:\d.exe"]), of(3, "", &[r"C:\f.exe", r"C:\g.exe"])]);
    assert_eq!(old.report.brought[..2], [(Goes::Pins, 8), (Goes::Folders, 2)]);
}

#[test]
fn only_what_names_an_app_of_this_pc_is_pinned() {
    for app in [r"C:\a b\ñ.exe", r"shell:AppsFolder\Some.App_x!App", "::{645FF040-5081-101B-9F08-00AA002F954E}", r"d:\x.lnk"] {
        assert!(is_app(app), "{app}");
    }
    for app in ["", "a.exe", r"C:", r"C:\", r"\\somewhere\share\a.exe", r"\\?\C:\a.exe", "https://a.b", "cmd /c x", r"shell:AppsFolder\", "shell:Startup", "proc:a.exe", "hwnd:7", "ñ:\\a"] {
        assert!(!is_app(app), "{app}");
    }
    let long = "x".repeat(LONG);
    let state = format!(r#"{{"pins":[{{"app":"C:\\{long}.exe"}},{{"app":"C:\\a\n.exe"}},{{"app":7}},{{}},"x",{{"app":"\\\\pc\\a.exe"}},{{"app":"C:\\good.exe"}}]}}"#);
    let old = read(None, Some(&state));
    assert_eq!((old.state.pins, old.report.left), (keys(&[r"C:\good.exe"]), vec![(Stays::OddPins, 6)]));
}

#[test]
fn a_list_without_end_has_one_here() {
    let pins: Vec<String> = (0..5_000).map(|n| format!(r#"{{"app":"C:\\{n}.exe"}}"#)).collect();
    let folders: Vec<String> = (0..100).map(|f| format!(r#"{{"id":"{f}","apps":[{}]}}"#, (0..100).map(|n| format!(r#""C:\\{f}\\{n}.exe""#)).collect::<Vec<_>>().join(","))).collect();
    let old = read(Some(&format!(r#"{{"folders":[{}]}}"#, folders.join(","))), Some(&format!(r#"{{"pins":[{}]}}"#, pins.join(","))));
    assert_eq!(old.state.pins.len(), 2 * MOST);
}

#[test]
fn the_trays_icons_keep_their_places() {
    let state = read(None, Some(r#"{"trayPins":["C:\\t.exe:3","7820AE73-23E3-4229-82C1-E41CB67D5B9C"],"trayOrder":["C:\\u.exe:1","c:\\T.exe:3","C:\\v.exe:0"],"chevronAt":1}"#)).state;
    assert_eq!((state.tray_shown, state.tray_hidden), (keys(&[r"C:\t.exe:3", "7820AE73-23E3-4229-82C1-E41CB67D5B9C"]), keys(&[r"C:\u.exe:1", r"C:\v.exe:0"])));
}

/// From before there were widgets, a channel to choose or knobs in the glass.
#[test]
fn one_of_an_older_version_is_read_as_that_one_was() {
    let old = read(Some(r##"{"style":"glass","iconSize":40,"position":"top","aiWidget":true,"accent":"#112233"}"##), Some(r#"{"pins":[{"app":"C:\\a.exe","name":"A"}],"layout":["C:\\a.exe"]}"#));
    let expected = Settings { position: Edge::Top, islands_glass: Glass::Liquid, accent: Accent::Fixed([0x11, 0x22, 0x33]), start_menu: StartMenu::Windows, widgets: Vec::new(), clock_date: true, update_channel: Channel::Nightly, ..Settings::default() };
    assert_eq!((old.settings, old.state.pins, old.report.damaged), (expected, keys(&[r"C:\a.exe"]), false));
    assert_eq!(old.report.left, [(Stays::IconSize, 1), (Stays::Magnifier, 1)]);
}

#[test]
fn a_value_that_makes_no_sense_takes_only_its_own_default() {
    let s = options_of(r##"{"position":7,"radius":"round","accent":"#12","floating":"yes","monitors":["primary"],"widgets":{"a":1},"appLooks":[1],"folders":"x","startIcon":null,"autoHide":true,"glass":{"liquid":"a"},"schema":"x","updates":"stable"}"##);
    assert_eq!(s, Settings { hide_automatically: true, start_menu: StartMenu::Windows, widgets: Vec::new(), ..Settings::default() });
}

#[test]
fn garbage_is_a_lumbak_just_installed() {
    for text in ["", "\0\0\0\0", "hello", "[1,2]", "7", "null", "{", "{]", "<html>", "\"{}\"", &"[".repeat(100_000), &"{\"a\":".repeat(100_000)] {
        let old = read(Some(text), Some(text));
        assert_eq!((old.settings, old.state, old.report), (Settings::default(), State::default(), Report { damaged: true, ..Report::default() }), "{:.20}", text);
    }
    let none = read(None, None);
    assert_eq!((none.settings, none.report), (Settings::default(), Report::default()));
}

/// Cut anywhere, what comes before is read, and nothing is made up of what was lost.
#[test]
fn a_half_written_file_gives_what_it_has() {
    let state = r#"{"pins":[{"app":"C:\\a.exe","name":"A"},{"app":"C:\\b.exe","name":"B"}],"layout":["C:\\b.exe"]}"#;
    let half = read(Some(r##"{"position":"top","autoHide":true,"accent":"#1122"##), Some(&state[..state.find("\"name\":\"B").unwrap()]));
    assert_eq!((half.settings, half.state.pins), (Settings { position: Edge::Top, hide_automatically: true, ..Settings::default() }, keys(&[r"C:\a.exe", r"C:\b.exe"])));
    assert_eq!(half.report, Report { brought: vec![(Goes::Pins, 2), (Goes::Place, 1), (Goes::Hiding, 1)], left: vec![], damaged: true });
    for end in 0..ALL_SET.len() {
        read(Some(&ALL_SET[..end]), state.get(..end));
    }
}

#[test]
fn the_old_bar_is_told_for_who_draws_it() {
    let glimpse = |settings, state| read(settings, state).glimpse;
    let is = Glimpse { edge: Edge::Bottom, floating: true, wide: false, glass: "glass", icon: 28.0, corners: 22.0, accent: [0x4f, 0x9d, 0xff], pins: 0 };
    assert_eq!([glimpse(None, None), glimpse(Some(FRESH), None)], [is.clone(), is.clone()]);
    assert_eq!(glimpse(Some(ALL_SET), Some(r#"{"pins":[{"app":"C:\\a.exe"}]}"#)), Glimpse { edge: Edge::Left, glass: "frosted", icon: 36.0, corners: 8.0, accent: [0xE0, 0x50, 0x8A], pins: 3, ..is.clone() });
    let odd = glimpse(Some(r#"{"style":"C:\\x","iconSize":1e30,"radius":-5,"floating":false,"accent":"accent"}"#), None);
    assert_eq!(odd, Glimpse { floating: false, wide: true, glass: "custom", icon: 64.0, corners: 0.0, ..is });
}

#[test]
fn what_there_is_here_stays_after_what_comes() {
    let old = read(Some(r#"{"folders":[{"id":"f","apps":["C:\\a.exe","C:\\b.exe"]}]}"#), Some(r#"{"pins":[{"app":"C:\\c.exe"}]}"#));
    let folder = |id, apps: &[&str]| Folder { id, apps: keys(apps), ..Folder::default() };
    let here = State { pins: keys(&[r"C:\x.exe", r"C:\y.exe", r"C:\C.exe"]), folders: vec![folder(1, &[r"C:\x.exe", r"C:\y.exe"])], tray_shown: keys(&["t"]), update_asked: 7, ..State::default() };
    let both = onto(old.state.clone(), here);
    assert_eq!(both.pins, [r"C:\c.exe", r"C:\a.exe", r"C:\b.exe", r"C:\x.exe", r"C:\y.exe"]);
    assert_eq!(both.folders, [folder(1, &[r"C:\x.exe", r"C:\y.exe"]), folder(2, &[r"C:\a.exe", r"C:\b.exe"])]);
    assert_eq!((both.tray_shown.clone(), both.update_asked), (keys(&["t"]), 7));
    assert_eq!(onto(old.state, both.clone()), both);
}
