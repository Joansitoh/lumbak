use super::*;
use crate::icon_look;

#[test]
fn a_joined_clock_keeps_the_month_it_had_until_it_is_said_otherwise() {
    let month = |text: &str| Settings::from_table(&store::parse(text)).calendar_on_clock;
    assert!(!month("") && month("calendar_on_clock = true") && month("calendar_on_clock = false\nclock_in_status = true"));
    assert!(!month("month_on_clock = false\nclock_in_status = true"));
}

#[test]
fn the_look_says_what_is_at_the_ends_until_the_user_does() {
    let cuts = |look, text: &str| Settings { look, ..Settings::from_table(&store::parse(text)) }.cuts();
    assert_eq!([cuts(Look::Islands, ""), cuts(Look::Base, "")], [(0, 0), (5, 3)]);
    assert_eq!([cuts(Look::Islands, "order_left = 1\norder_right = 2"), cuts(Look::Base, "order_left = 1\norder_right = 2")], [(1, 2); 2]);
    assert_eq!([cuts(Look::Islands, "order_left = 7\norder_right = 4"), cuts(Look::Islands, "order_left = 9223372036854775807\norder_right = 1")], [(0, 0); 2]);
    let mut s = Settings { look: Look::Base, ..Settings::default() };
    s.set_order(Part::FIRST, (0, 9));
    assert_eq!(s.order_cuts, Some((0, 9)));
    s.set_order(Part::FIRST, (5, 3));
    assert_eq!(s.order_cuts, None);
}

#[test]
fn an_arrangement_of_the_users_own_outlives_a_ready_made_one() {
    use crate::blocks::{Kind, Style, with};
    let ready = |style: Style| Menu::of(style.laid(), 15);
    let own = Menu::of(with(&Style::Essential.laid(), Kind::Timer).unwrap(), 18);
    let mut s = Settings::default();
    s.arrange(ready(Style::Work));
    assert_eq!(s.start_own, Menu::default());
    s.arrange(own.clone());
    s.arrange(ready(Style::Day));
    s.arrange(Menu::default());
    assert!(s.start_own == own && s.start_blocks.is_empty());
    // A file of before it was kept: what the menu is made of, if that is the user's.
    let of = |menu: &Menu| Settings::from_table(&store::parse(&format!("start_blocks = {:?}", menu.lines()))).start_own;
    assert_eq!((of(&own), of(&ready(Style::Work))), (own.clone(), Menu::default()));
}

/// Whoever chose Windows' task view keeps it; whoever never chose has ours.
#[test]
fn the_task_view_is_ours_until_windows_is_chosen() {
    let of = |text: &str| Settings::from_table(&store::parse(text)).win_tab;
    assert_eq!([of(""), of("alt_tab = \"windows\""), of("win_tab = \"lumbak\""), of("win_tab = \"windows\"")], [WinTab::Lumbak, WinTab::Lumbak, WinTab::Lumbak, WinTab::Windows]);
    let chose = Settings { win_tab: WinTab::Windows, ..Settings::default() };
    assert_eq!(of(&store::write(&chose.values())), WinTab::Windows);
}

/// Everything away from its default.
fn away() -> Settings {
    Settings {
        look: Look::Windows11,
        position: Edge::Top,
        hide_automatically: true,
        hide_only_covered: true,
        screens: Screens::MainOnly,
        apps_by_monitor: true,
        app_names: true,
        start_with_windows: false,
        resume_apps: true,
        rest_windows: true,
        light_motion: true,
        windows11_apps: Apps::Left,
        islands_glass: Glass::Liquid,
        pointer_light: true,
        font: Font::Windows,
        bar_tint: Tint::Fixed([0x14, 0x28, 0x50]),
        bar_tint_strength: 85,
        bar_blur: 20,
        widgets: Vec::new(),
        alt_tab: AltTab::List,
        alt_tab_keys: false,
        alt_tab_search: false,
        alt_tab_minimized: false,
        alt_tab_here: true,
        alt_tab_apps: true,
        alt_tab_size: AltTabSize::Small,
        alt_tab_behind: AltTabBehind::Dim,
        alt_tab_docked: true,
        win_tab: WinTab::Windows,
        charms: false,
        corners: 6,
        accent: Accent::Fixed([224, 100, 164]),
        button_size: ButtonSize::Small,
        overflow: Overflow::Scroll,
        pill_notifications: false,
        notices_full_screen: false,
        notices_on: "3f9a01c2".into(),
        mail_notices: false,
        code_notices: false,
        pill_media: false,
        pill_waves: false,
        pill_artist: false,
        quiet_banners: true,
        quick_theme: "aurora",
        quick_accent: Tint::Fixed([0x3e, 0xe3, 0x9a]),
        quick_black: 40,
        quick_sections: vec![Section::Small, Section::Wide],
        quick_wide: vec![Tile::Sound, Tile::Night],
        quick_small: vec![Tile::Settings, Tile::Network, Tile::Saver],
        center_cards: vec![Card::Todo, Card::Day],
        quick_keys: vec![(Tile::Night, Shortcut { held: shortcut::CTRL | shortcut::ALT, key: 0x4D }), (Tile::Saver, Shortcut { held: 0, key: 0x78 })],
        load_values: vec![Load::Up, Load::Vram, Load::Disk, Load::Cpu, Load::Down, Load::Gpu],
        load_panel: vec![Load::Disk, Load::Gpu],
        load_look: ValueLook::Charts,
        load_disks: LoadDisks::All,
        load_history: false,
        ai_providers: ["zai", "codex_local", "openrouter", "openrouter:2"].iter().filter_map(|id| Ai::of(id)).collect(),
        ai_panel: ["codex_local", "openrouter:2"].iter().filter_map(|id| Ai::of(id)).collect(),
        ai_names: vec![(Ai::of("openrouter:2").unwrap(), "Work = \"ñ\"".into())],
        ai_look: ValueLook::Rings,
        ai_shows: AiShows::Left,
        ai_pace: true,
        mail_boxes: [("ana@gmail.com", ""), ("ana@example.com", "mail.example.com")].iter().filter_map(|(address, server)| Mailbox::of(address, server).ok()).collect(),
        vault_lock: After::Minutes5,
        devices_kinds: vec![Kind::Audio, Kind::Mouse],
        devices_many: 3,
        devices_numbers: false,
        devices_low: 10,
        devices_only_low: true,
        talk_time: true,
        window_marks: false,
        end_task: false,
        lock_bar: true,
        hooks: vec![Hook { part: Part::Load, edge: Edge::Right, place: 2500 }],
        hook_sections: 7,
        far_bar: true,
        drag_previews: false,
        icons_in_start: true,
        start_menu: StartMenu::Tile,
        start_icon: StartIcon::Lumbak,
        start_icon_windows: StartIcon::Dots,
        language_sign: false,
        start_image: r"C:\a b\ñ.png".into(),
        start_tint: Tint::Fixed([0xF0, 0x80, 0x20]),
        start_place: StartPlace::Middle,
        start_side: StartSide::End,
        start_key: false,
        start_pins: false,
        start_windows: false,
        start_used: true,
        start_user: false,
        start_power: false,
        start_greeting: false,
        start_blocks: Menu::of(crate::blocks::Style::Work.laid(), 16),
        start_own: Menu::of(crate::blocks::first(true, 1, true), 12),
        search: Search { folders: vec![r"D:\".into(), r"C:\Mis 'cosas'".into()], leave_out: vec!["*.bak".into()], hidden: true, windows: false },
        hours: Hours::Twelve,
        clock_seconds: true,
        clock_date: true,
        calendar_on_clock: true,
        clock_in_status: true,
        notifications: News::Own,
        icon_pack: r"D:\Mis iconos".into(),
        look_icons: true,
        icon_look: IconLook { tint: Tint::Fixed([0x5F, 0xD6, 0xA8]), strength: 35, plate: Tint::Fixed([0x12, 0x34, 0x56]), round: 20, border: Tint::Accent, thick: 9, glow: 55, scale: 85 },
        update_channel: Channel::Nightly,
        order: [Part::Clock, Part::Apps, Part::Ai, Part::Pill, Part::Devices, Part::Notes, Part::Talk, Part::Status, Part::Load],
        order_cuts: Some((1, 3)),
        language: Language::En,
        dock_grows: false,
        dock_growth: 85,
        strip: None,
    }
}

#[test]
fn saved_and_loaded() {
    let dir = store::default_dir().join("settings");
    _ = std::fs::remove_dir_all(&dir);
    assert_eq!(Settings::load(&dir), Settings::default());
    let mut s = away();
    for look in [Look::Windows11, Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista, Look::Islands, Look::Base, Look::Macos] {
        s.look = look;
        s.save(&dir).unwrap();
        assert_eq!(Settings::load(&dir), s);
    }
    for alt_tab in [AltTab::Windows, AltTab::Pictures, AltTab::Carousel, AltTab::Icons, AltTab::List] {
        s.alt_tab = alt_tab;
        s.save(&dir).unwrap();
        assert_eq!(Settings::load(&dir).alt_tab, alt_tab);
    }
    for (start_icon, _) in StartIcon::ALL {
        s.start_icon = start_icon;
        s.save(&dir).unwrap();
        assert_eq!(Settings::load(&dir).start_icon, start_icon);
    }
    for plate in [Tint::Own, Tint::Accent, Tint::Fixed(icon_look::DARK), Tint::Fixed(icon_look::LIGHT)] {
        s.icon_look.plate = plate;
        s.save(&dir).unwrap();
        assert_eq!(Settings::load(&dir).icon_look, s.icon_look);
    }
    // Every hundredth there is comes back as it was.
    for part in icon_look::SMALLEST..=100 {
        (s.icon_look.strength, s.icon_look.scale, s.icon_look.round, s.icon_look.glow) = (part, part, part, part);
        assert_eq!(Settings::from_table(&store::parse(&store::write(&s.values()))), s);
    }
    s.alt_tab_size = AltTabSize::Large;
    s.save(&dir).unwrap();
    assert_eq!(Settings::load(&dir).alt_tab_size, AltTabSize::Large);
    for language in Language::ALL.map(|l| l.0).into_iter().chain([Language::Auto]) {
        s.language = language;
        s.save(&dir).unwrap();
        assert_eq!(Settings::load(&dir).language, language);
    }
    for after in After::ALL {
        s.vault_lock = after;
        s.save(&dir).unwrap();
        assert_eq!(Settings::load(&dir).vault_lock, after);
    }
    Settings::default().save(&dir).unwrap();
    assert_eq!(Settings::load(&dir), Settings::default());
    for edge in Edge::ALL {
        s.position = edge;
        s.save(&dir).unwrap();
        assert_eq!(Settings::load(&dir).position, edge);
    }
}

#[test]
fn a_flat_look_lies_at_the_bottom_when_a_side_is_asked_for() {
    let at = |look, position| Settings { look, position, ..Settings::default() }.edge();
    for look in [Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista] {
        assert_eq!(Edge::ALL.map(|edge| at(look, edge)), Edge::ALL.map(|edge| if edge == Edge::Top { Edge::Top } else { Edge::Bottom }));
    }
    for look in [Look::Islands, Look::Base] {
        assert_eq!(Edge::ALL.map(|edge| at(look, edge)), Edge::ALL);
    }
    // (The top is the menu bar's.)
    assert_eq!(Edge::ALL.map(|edge| at(Look::Macos, edge)), [Edge::Bottom, Edge::Bottom, Edge::Left, Edge::Right]);
}

#[test]
fn the_language_is_the_nearest_to_windows_until_one_is_chosen() {
    let (spain, mexico, britain, greece, belgium, portugal, singapore, hong_kong) = (0x0C0A, 0x080A, 0x0809, 0x0408, 0x080C, 0x0816, 0x1004, 0x0C04);
    let nearest = [spain, mexico, britain, greece, belgium, portugal, singapore, hong_kong].map(|w| Language::Auto.spoken(w));
    assert_eq!(nearest, [Language::Es, Language::Es, Language::En, Language::En, Language::Fr, Language::PtBr, Language::ZhCn, Language::ZhTw]);
    for (chosen, ..) in Language::ALL {
        assert_eq!([spain, britain].map(|w| chosen.spoken(w)), [chosen; 2]);
    }
}

#[test]
fn dates_are_the_regions_if_it_speaks_the_language_chosen() {
    let (mexico, britain) = (0x080A, 0x0809);
    let keeps = |language: Language| [mexico, britain].map(|region| language.keeps_region(region));
    assert_eq!([keeps(Language::Auto), keeps(Language::En), keeps(Language::Es)], [[true, true], [false, true], [true, false]]);
}

/// Nobody's bar changes until they ask for it, whatever their file has; nor does one of Windows' looks.
#[test]
fn the_bar_is_dyed_only_when_asked_and_only_in_our_looks() {
    let read = |text: &str| Settings::from_table(&store::parse(text));
    for text in ["", "bar_tint = \"mauve\"", "bar_tint = 7\nbar_tint_strength = \"much\""] {
        assert_eq!(read(text).dye([1, 2, 3]), Dye::default(), "{text}");
    }
    let blue = "bar_tint = \"#102040\"\nbar_tint_strength = 9";
    assert_eq!(read(blue).dye([0; 3]), Dye::new(Some([16, 32, 64]), 100));
    assert_eq!(read("bar_tint = \"accent\"").dye([1, 2, 3]), Dye::new(Some([1, 2, 3]), Dye::OWN));
    for look in ["windows10", "windows81", "windows7", "windowsvista"] {
        assert_eq!(read(&format!("look = \"{look}\"\n{blue}")).dye([0; 3]), Dye::default(), "{look}");
    }
}

#[test]
fn the_icons_look_stays_within_its_limits() {
    let look = |text: &str| Settings::from_table(&store::parse(text)).icon_look;
    assert_eq!(look("icon_tint_strength = 0.02\nicon_scale = 0.1"), IconLook { strength: 10, scale: 60, ..Default::default() });
    assert_eq!(look("icon_plate_corners = 9\nicon_border = \"none\"\nicon_border_width = 0.5\nicon_glow = -1"), IconLook { round: 100, thick: 14, glow: 0, ..Default::default() });
    assert_eq!(look("icon_border = \"#0A0b0C\"\nicon_border_width = 0").border, Tint::Fixed([10, 11, 12]));
    assert_eq!(["dark", "light", "accent"].map(|was| look(&format!("icon_plate = \"{was}\"")).plate), [Tint::Fixed(icon_look::DARK), Tint::Fixed(icon_look::LIGHT), Tint::Accent]);
    assert_eq!(look("icon_tint = \"mauve\"\nicon_tint_strength = 7\nicon_plate = \"wood\"\nicon_scale = -1.5"), IconLook { scale: 60, ..Default::default() });
}

#[test]
fn a_widget_nobody_knows_is_dropped_and_each_is_there_once() {
    let widgets = |text: &str| Settings::from_table(&store::parse(text)).widgets;
    assert_eq!(widgets("widgets = [\"weather\", \"load\", \"load\"]"), [Widget::Load]);
}

#[test]
fn a_load_that_was_off_before_there_were_widgets_stays_off() {
    let widgets = |text: &str| Settings::from_table(&store::parse(text)).widgets;
    assert_eq!([widgets("system_load = false"), widgets("system_load = true"), widgets("system_load = false\nwidgets = [\"load\"]")], [vec![], vec![Widget::Load], vec![Widget::Load]]);
}

#[test]
fn an_order_of_before_a_widget_is_kept_with_it_after_the_others() {
    use Part::*;
    let order = |list: &str| Settings::from_table(&store::parse(&format!("order = [{list}]"))).order;
    assert_eq!(order(r#""clock", "load", "pill", "status", "apps""#), [Clock, Load, Ai, Devices, Talk, Pill, Notes, Status, Apps]);
    assert_eq!(order(r#""ai", "clock", "load", "pill", "status", "apps""#), [Ai, Devices, Talk, Clock, Load, Pill, Notes, Status, Apps]);
    assert_eq!(order(r#""load", "ai", "devices", "talk", "pill", "apps", "status", "clock""#), Part::FIRST);
    assert_eq!([order(r#""clock", "load""#), order(r#""clock", "pill", "status", "apps", "ai""#)], [Part::FIRST; 2]);
}

/// One that was the last of an end isn't pushed out of it by the new one, nor is another.
#[test]
fn a_new_widget_goes_to_the_end_where_the_one_before_it_is() {
    let cuts = |left: u8, right: u8, list: &str| Settings::from_table(&store::parse(&format!("order = [{list}]\norder_left = {left}\norder_right = {right}"))).order_cuts;
    let was = r#""load", "ai", "devices", "pill", "apps", "status", "clock""#;
    assert_eq!([cuts(3, 2, was), cuts(2, 2, was), cuts(4, 1, was)], [Some((4, 3)), Some((2, 3)), Some((5, 1))]);
    assert_eq!(cuts(1, 2, r#""pill", "load", "ai", "apps", "status", "clock", "devices""#), Some((1, 3)));
}

/// A file of a version that had an assistant in the bar: without it, everybody else is where the user had them.
#[test]
fn a_part_there_is_no_longer_leaves_the_others_at_their_ends() {
    let read = |left: u8, right: u8, list: &str| { let s = Settings::from_table(&store::parse(&format!("order = [{list}]\norder_left = {left}\norder_right = {right}"))); (s.order, s.order_cuts) };
    let was = r#""load", "ai", "devices", "talk", "lumbi", "pill", "apps", "notes", "status", "clock""#;
    assert_eq!([read(5, 3, was), read(2, 3, was), read(2, 6, was)], [(4, 3), (2, 3), (2, 5)].map(|cuts| (Part::FIRST, Some(cuts))));
}

/// The notifications' pill goes with the status one, wherever the user has that: at the left, in the middle, or first of the
/// right, which it doesn't push it out of.
#[test]
fn the_notifications_come_beside_the_status() {
    let read = |left: u8, right: u8, list: &str| Settings::from_table(&store::parse(&format!("order = [{list}]\norder_left = {left}\norder_right = {right}")));
    let was = r#""status", "load", "ai", "devices", "talk", "pill", "apps", "clock""#;
    let s = [read(1, 1, was), read(0, 1, was)];
    assert!(s.iter().all(|s| s.order[..2] == [Part::Notes, Part::Status]));
    assert_eq!(s.map(|s| s.order_cuts), [Some((2, 1)), Some((0, 1))]);
    assert_eq!(read(5, 2, r#""load", "ai", "devices", "talk", "pill", "apps", "status", "clock""#).order_cuts, Some((5, 3)));
}

#[test]
fn a_part_is_found_by_its_place() {
    assert!(Part::ALL.iter().enumerate().all(|(i, (part, _))| *part as usize == i));
    assert!(Widget::ALL.iter().enumerate().all(|(i, (widget, _))| *widget as usize == i));
}

#[test]
fn a_widget_turned_twice_is_as_it_was() {
    let mut s = Settings::default();
    s.turn(Widget::Load);
    assert!(!s.has(Widget::Load));
    s.turn(Widget::Load);
    assert_eq!(s, Settings::default());
}

#[test]
fn the_ai_providers_of_the_first_copies_are_read_and_those_nobody_knows_dropped() {
    let read = |text: &str| Settings::from_table(&store::parse(text));
    assert_eq!(read(r#"ai_providers = ["codex", "nobody", "claude", "claude_cli"]"#).ai_providers, [Ai::CODEX, Ai::CLAUDE]);
    assert_eq!((read("ai_providers = []").ai_providers, read("").ai_providers), (vec![], vec![Ai::CLAUDE, Ai::CODEX]));
}

#[test]
fn the_pill_takes_so_many_and_a_new_one_only_while_there_is_room() {
    let ais: Vec<Ai> = Ai::all().take(6).collect();
    let mut s = Settings::default();
    ais.iter().for_each(|ai| s.ai_add(*ai));
    assert_eq!((s.ai_providers.clone(), s.ai_pill(), s.ai_panel.clone()), (ais.clone(), ais[..4].to_vec(), ais[4..].to_vec()));
    // With no room a turn does nothing; one that leaves makes some, and nobody takes it by themselves.
    s.ai_turn(ais[5]);
    s.ai_turn(ais[0]);
    assert_eq!(s.ai_pill(), ais[1..4]);
    s.ai_turn(ais[5]);
    assert_eq!(s.ai_pill(), [ais[1], ais[2], ais[3], ais[5]]);
    // Written by hand, with more than it takes: the first ones.
    assert_eq!(Settings { ai_providers: ais.clone(), ..Default::default() }.ai_pill(), ais[..4]);
}

#[test]
fn a_provider_goes_up_one_place_and_leaves_nothing_behind() {
    let mut s = Settings::default();
    s.ai_up(Ai::CODEX);
    s.ai_up(Ai::CODEX);
    assert_eq!(s.ai_providers, [Ai::CODEX, Ai::CLAUDE]);
    s.ai_turn(Ai::CODEX);
    s.ai_remove(Ai::CODEX);
    assert_eq!((s.ai_providers, s.ai_panel), (vec![Ai::CLAUDE], vec![]));
}

#[test]
fn two_accounts_of_a_provider_are_two_and_told_apart() {
    let of = |id: &str| Ai::of(id).unwrap();
    let (one, two) = (of("openrouter"), of("openrouter:2"));
    let mut s = Settings { ai_providers: vec![two], ..Default::default() };
    // Alone it needs no number.
    assert_eq!(s.ai_told(two), "OpenRouter");
    s.ai_add(one);
    assert_eq!([s.ai_told(one), s.ai_told(two)], ["OpenRouter", "OpenRouter 2"]);
    s.ai_call(two, "  Work\nand more of what nobody would read ");
    assert_eq!((s.ai_told(one), s.ai_name(two)), ("OpenRouter".to_string(), Some("Workand more of what nob")));
    s.ai_call(two, "Work");
    assert_eq!((s.ai_told(two), s.ai_names.len()), ("OpenRouter Work".to_string(), 1));
    // Each is moved, put off the pill and taken away by itself; its name goes with it.
    s.ai_up(one);
    s.ai_turn(two);
    assert_eq!((s.ai_providers.clone(), s.ai_pill(), s.ai_panel.clone()), (vec![one, two], vec![one], vec![two]));
    s.ai_remove(two);
    assert_eq!((&s.ai_providers, s.ai_panel.len(), s.ai_names.len()), (&vec![one], 0, 0));
    s.ai_call(one, "Home");
    s.ai_call(one, " \t");
    assert!(s.ai_names.is_empty());
}

#[test]
fn a_name_is_an_accounts_that_is_there_and_short() {
    let read = |names: &str| Settings::from_table(&store::parse(&format!("ai_providers = [\"zai\", \"zai:2\"]\nai_names = [{names}]"))).ai_names;
    let all = read(r#""zai:2=Work", "zai:2=Again", "zai=a=b", "zed=Gone", "nobody=x", "zai", "zai:0=x""#);
    assert_eq!(all, [(Ai::of("zai:2").unwrap(), "Work".to_string()), (Ai::of("zai").unwrap(), "a=b".to_string())]);
    assert_eq!(read(&format!("\"zai={}\", \"zai:2= \"", "ñ".repeat(90))), [(Ai::of("zai").unwrap(), "ñ".repeat(24))]);
}

#[test]
fn a_value_of_the_load_can_be_in_its_history_alone() {
    let mut s = Settings { load_values: vec![Load::Cpu, Load::Ram, Load::Down, Load::Up], ..Settings::default() };
    s.load_turn(&[Load::Down, Load::Up]);
    s.load_turn(&[Load::Cpu]);
    assert_eq!((s.load_pill(), &s.load_panel), (vec![Load::Ram], &vec![Load::Cpu, Load::Down, Load::Up]));
    s.load_turn(&[Load::Ram]);
    assert_eq!(s.load_pill(), [Load::Ram], "the last one stays");
    s.load_turn(&[Load::Down, Load::Up]);
    assert_eq!(s.load_pill(), [Load::Ram, Load::Down, Load::Up]);
    // One that was only there and is the only one left is on the pill; and with no history all are.
    assert_eq!(Settings { load_values: vec![Load::Cpu], ..s.clone() }.load_pill(), [Load::Cpu]);
    assert_eq!(Settings { load_history: false, ..s.clone() }.load_pill(), s.load_values);
}

#[test]
fn a_quick_tile_is_wide_or_small_and_never_both() {
    let read = |text: &str| Settings::from_table(&store::parse(text));
    let s = read("quick_sections = [\"small\", \"music\", \"small\"]\nquick_wide = [\"dark\", \"power\"]\nquick_small = [\"power\", \"dark\"]");
    assert_eq!((s.quick_sections, s.quick_wide, s.quick_small), (vec![Section::Small], vec![Tile::Dark, Tile::Power], vec![]));
    let read = |text: &str| { let s = read(text); (s.quick_wide, s.quick_small) };
    let (wide, small) = (Tile::WIDE.to_vec(), Tile::FIRST.to_vec());
    assert_eq!((read(""), read("quick_small = []"), read("quick_wide = []")), ((wide.clone(), small.clone()), (wide.clone(), vec![]), (vec![], small.clone())));
    // Files of before, with each where it could only be.
    assert_eq!(read("quick_wide = [\"sound\", \"network\"]\nquick_small = [\"mail\", \"dark\"]"), (vec![Tile::Sound, Tile::Network], vec![Tile::Mail, Tile::Dark]));
    // Any of them in either; and what the file says of one goes before where it would be at first.
    assert_eq!(read("quick_wide = [\"notes\", \"dark\"]\nquick_small = [\"network\"]"), (vec![Tile::Notes, Tile::Dark], vec![Tile::Network]));
    assert_eq!(read("quick_wide = [\"dark\"]"), (vec![Tile::Dark], [&small[..1], &small[2..]].concat()));
    assert_eq!(read("quick_small = [\"network\"]"), (wide[1..].to_vec(), vec![Tile::Network]));
}

#[test]
fn a_tile_taken_out_takes_its_keys_and_a_hidden_one_only_rests() {
    let text = "quick_wide = [\"mail\"]\nquick_small = [\"dark\", \"load\"]\nquick_keys = [\"mail ctrl+alt+m\", \"dark f9\", \"notes ctrl+alt+n\", \"load\", \"mail f8\", \"\"]";
    let mut s = Settings::from_table(&store::parse(text));
    // Garbage, a second one for the same tile and one of a tile that is not there are nothing.
    assert_eq!(shortcut::lines(&s.quick_keys), ["mail ctrl+alt+m", "dark f9"]);
    assert_eq!(s.keys_live(), s.quick_keys);
    // Its section put away: they stay, and Windows is not asked for them.
    s.quick_sections = vec![Section::Wide];
    assert_eq!((s.keys_live().len(), s.quick_keys.len()), (1, 2));
    // Windows' looks have no sections, and nowhere to open what only our panel has.
    s.look = Look::Windows10;
    assert_eq!(s.keys_live().iter().map(|(tile, _)| *tile).collect::<Vec<_>>(), [Tile::Dark]);
    s.quick_small.retain(|tile| *tile != Tile::Dark);
    s.keys_follow();
    assert_eq!(shortcut::lines(&s.quick_keys), ["mail ctrl+alt+m"]);
}

#[test]
fn a_wrong_value_takes_only_its_own_default() {
    let t = store::parse("look = \"windows95\"\nposition = \"middle\"\nhide_automatically = \"yes\"\nscreens = 2\nlanguage = \"xx\"\naccent = \"#12345\"\napp_names = true\nicon_size = 48\nstart_with_windows = fal");
    assert_eq!(Settings::from_table(&t), Settings { app_names: true, ..Default::default() });
}
