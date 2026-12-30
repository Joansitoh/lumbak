//! The configuration in one file, to take to another PC or to keep: the settings, and of the state what the user arranged by
//! hand. What is of this PC or of an account neither goes out nor comes in ([`stays`]). There is never a password in it: those
//! aren't in the settings.
//!
//! A file that comes in is somebody else's word. What it says is read as `settings.toml` is, wrong lines and all, and a path
//! into the network is left out of it: only looking for its icon would tell another computer who the user is.
use crate::settings::{Settings, Widget};
use crate::state::State;
use crate::store::{self, Table, Value};

/// The largest file that is read, in bytes.
pub const MOST: u64 = 1 << 20;
/// The first line, by which a file is known to be one of these.
const HEAD: &str = "lumbak_configuration";
const VERSION: i64 = 1;
/// Before the state's keys: one of them is called as one of the settings'.
const STATE: &str = "state_";
/// In place of the user's folder, which has another name on another PC (and is nobody else's business).
const HOME: &str = "%USERPROFILE%";
/// How many things a list has at most.
const MANY: usize = 500;

/// Whether that setting is this PC's own, or of an account: it isn't written, and one that comes is not looked at.
fn stays(key: &str) -> bool {
    ["mail_", "vault_", "lumbi_"].iter().any(|start| key.starts_with(start)) || ["start_with_windows", "update_channel", "notices_on"].contains(&key)
}

/// Whether that part of the state is what the user arranged, and not what lumbak remembers of this PC.
fn arranged(key: &str) -> bool {
    const THOSE: [&str; 11] = ["pins", "start_pins", "windows_start_off", "tray_shown", "tray_hidden", "tray_gone", "app_icons", "plain_icons", "icon_looks", "tiles_unfolded", "calendar_folded"];
    key.starts_with("folder") || key.starts_with("start_folder") || THOSE.contains(&key)
}

/// The file. `home` is the user's folder.
pub fn out(chosen: &Settings, state: &State, home: &str) -> String {
    let settings = chosen.values().into_iter().filter(|(key, _)| !stays(key)).map(|(key, value)| (key.to_string(), value));
    let state = state.values().into_iter().filter(|(key, _)| arranged(key)).map(|(key, value)| (format!("{STATE}{key}"), value));
    let all = settings.chain(state).map(|(key, value)| (key, moved(value, home, HOME)));
    store::write(&[(HEAD.to_string(), Value::Int(VERSION))].into_iter().chain(all).collect::<Vec<_>>())
}

/// What there is to be with that file, over what there is. None: it isn't one of these. (One of a newer lumbak is: what isn't
/// known in it is passed over.)
pub fn read(text: &str, chosen: &Settings, state: &State, home: &str) -> Option<(Settings, State)> {
    let table = store::parse(text);
    table.int(HEAD).filter(|version| *version >= VERSION)?;
    let mut settings: Vec<_> = chosen.values().into_iter().filter(|(key, _)| stays(key)).map(|(key, value)| (key.to_string(), value)).collect();
    let mut arrangement: Vec<_> = state.values().into_iter().filter(|(key, _)| !arranged(key)).collect();
    for (key, value) in table.entries() {
        let Some(value) = clean(value) else { continue };
        let value = moved(value, HOME, home);
        match key.strip_prefix(STATE) {
            Some(key) if arranged(key) => arrangement.push((key.to_string(), value)),
            None if !stays(key) => settings.push((key.to_string(), value)),
            _ => {}
        }
    }
    let (mut settings, mut state) = (Settings::from_table(&Table::of(settings)), State::from_table(&Table::of(arrangement)));
    // (Who has it, has given it a key and a microphone.)
    if settings.has(Widget::Lumbi) != chosen.has(Widget::Lumbi) {
        settings.turn(Widget::Lumbi);
    }
    for path in [&mut settings.start_image, &mut settings.icon_pack] {
        if !on_a_drive(path) {
            path.clear();
        }
    }
    settings.search.folders.retain(|path| on_a_drive(path));
    state.pins.retain(|app| near(app));
    state.start.iter_mut().for_each(|pins| pins.retain(|app| near(app)));
    state.icons.retain(|(_, file)| on_a_drive(file));
    // (Those of a folder too: one that isn't pinned would be, by it.)
    state.folders.iter_mut().chain(&mut state.start_folders).for_each(|folder| folder.apps.retain(|app| near(app)));
    state.tidy();
    Some((settings, state))
}

/// Without what would break a line, which nothing of ours has; and a list no longer than it can be.
fn clean(value: &Value) -> Option<Value> {
    let whole = |text: &String| !text.contains(char::is_control);
    match value {
        Value::Text(text) => whole(text).then(|| value.clone()),
        Value::List(list) => Some(Value::List(list.iter().filter(|text| whole(text)).take(MANY).cloned().collect())),
        _ => Some(value.clone()),
    }
}

/// Every path in it that is in the folder `from`, in the folder `to`.
fn moved(value: Value, from: &str, to: &str) -> Value {
    let path = |path: &str| match path.split_at_checked(from.len()) {
        Some((head, rest)) if !from.is_empty() && head.eq_ignore_ascii_case(from) && (rest.is_empty() || rest.starts_with('\\')) => format!("{to}{rest}"),
        _ => path.to_string(),
    };
    // (An app and its picture's file are one text.)
    let text = |text: &str| text.split('|').map(path).collect::<Vec<_>>().join("|");
    match value {
        Value::Text(t) => Value::Text(text(&t)),
        Value::List(list) => Value::List(list.iter().map(|t| text(t)).collect()),
        other => other,
    }
}

fn on_a_drive(path: &str) -> bool {
    let (letter, rest) = path.split_at_checked(1).unwrap_or_default();
    letter.chars().all(|c| c.is_ascii_alphabetic()) && rest.starts_with(r":\") && near(path)
}

/// Whether that app, or that path, is of this PC: on a drive, or by its name among the apps. The rest are places of the shell's and
/// of the network's.
// ponytail: also those the user had there. They are pinned again by hand.
fn near(app: &str) -> bool {
    let app = app.replace('/', r"\");
    let after = |start: &str| app.split_at_checked(start.len()).filter(|(head, _)| head.eq_ignore_ascii_case(start)).map(|(_, rest)| rest);
    let name = match app.split_at_checked(3) {
        Some((drive, rest)) if drive.ends_with(r":\") && drive.starts_with(|c: char| c.is_ascii_alphabetic()) => rest,
        _ => after(r"shell:AppsFolder\").unwrap_or(&app),
    };
    !app.is_empty() && !name.contains(':') && !name.starts_with('\\') && !app.contains(r"\\")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::Ai;
    use crate::folders::Folder;
    use crate::settings::Look;

    const ANA: &str = r"C:\Users\Ana";

    fn list(of: &[&str]) -> Vec<String> {
        of.iter().map(|t| t.to_string()).collect()
    }

    fn hers() -> (Settings, State) {
        let mut chosen = Settings { look: Look::Windows10, start_pins: false, start_image: r"C:\Users\Ana\a.png".into(), bar_blur: 20, start_with_windows: false, ..Settings::default() };
        chosen.search.folders = list(&[r"D:\", ANA]);
        chosen.lumbi_model = "hers".into();
        let state = State {
            pins: list(&[r"shell:AppsFolder\Some.App_x!App", r"C:\Users\Ana\AppData\a.exe", r"C:\b.exe"]),
            start: Some(list(&["Acme.A", r"{6D809377-6AF0}\b.exe"])),
            folders: vec![Folder { id: 1, name: "Two".into(), sign: None, apps: list(&[r"C:\Users\Ana\AppData\a.exe", r"C:\b.exe"]) }],
            start_folders: vec![Folder { id: 1, name: "Three".into(), sign: None, apps: list(&["Acme.A", r"{6D809377-6AF0}\b.exe"]) }],
            icons: vec![(r"C:\b.exe".into(), r"C:\Users\Ana\b.png".into())],
            calendar_folded: true,
            welcomed: true,
            update_tried: "9.9.9".into(),
            ..State::default()
        };
        (chosen, state)
    }

    #[test]
    fn what_goes_out_comes_in_again() {
        let (chosen, state) = hers();
        let text = out(&chosen, &state, ANA);
        assert!(read(&text, &chosen, &state, ANA) == Some((chosen.clone(), state.clone())));
        // On another PC, with another name, and with what that one has of its own.
        let there = (Settings { lumbi_model: "theirs".into(), ..Settings::default() }, State { update_tried: "1.0.0".into(), pins: list(&["x"]), ..State::default() });
        let (now, arranged) = read(&text, &there.0, &there.1, r"D:\Homes\Bo").unwrap();
        assert_eq!((now.look, now.start_pins, now.bar_blur, &now.start_image[..]), (Look::Windows10, false, 20, r"D:\Homes\Bo\a.png"));
        assert_eq!((&now.lumbi_model[..], now.start_with_windows), ("theirs", true));
        assert_eq!(arranged.pins[1], r"D:\Homes\Bo\AppData\a.exe");
        assert_eq!((arranged.folders[0].apps.len(), arranged.start_folders[0].apps.len(), arranged.icons[0].1.as_str()), (2, 2, r"D:\Homes\Bo\b.png"));
        assert_eq!((&arranged.update_tried[..], arranged.welcomed, arranged.calendar_folded), ("1.0.0", false, true));
    }

    #[test]
    fn nothing_of_an_account_nor_of_who_the_user_is_goes_out() {
        let (mut chosen, mut state) = hers();
        state.pins.push(r"c:\users\ana\other.exe".into());
        chosen.mail_boxes = crate::mail::Mailbox::of("ana@example.com", "mail.example.com").into_iter().collect();
        assert_eq!(chosen.mail_boxes.len(), 1);
        let text = out(&chosen, &state, ANA).to_lowercase();
        assert!(["ana", "hers", "example.com", "mail_", "lumbi_", "vault_", "9.9.9"].iter().all(|word| !text.contains(word)), "{text}");
    }

    /// Which accounts of the AI's there are goes, with what they are called; whose they are and their keys aren't in the settings.
    #[test]
    fn the_accounts_of_the_ai_go_by_their_ids_and_their_names() {
        let mut chosen = Settings::default();
        ["openrouter", "openrouter:2", "claude_cli:2"].iter().filter_map(|id| Ai::of(id)).for_each(|ai| chosen.ai_add(ai));
        chosen.ai_call(Ai::of("openrouter:2").unwrap(), "Work");
        let (now, _) = read(&out(&chosen, &State::default(), ANA), &Settings::default(), &State::default(), r"D:\Bo").unwrap();
        assert!(now.ai_providers == chosen.ai_providers && now.ai_panel == chosen.ai_panel && now.ai_names == chosen.ai_names && now.ai_names.len() == 1);
    }

    /// The two halves of the file are told apart by the keys alone.
    #[test]
    fn no_setting_is_called_as_the_state_is() {
        assert!(Settings::default().values().iter().all(|(key, _)| !key.starts_with(STATE) && *key != HEAD));
    }

    #[test]
    fn another_file_is_not_taken_for_one() {
        let (chosen, state) = hers();
        for text in ["", "look = \"base\"", "lumbak_configuration = 0", "lumbak_configuration = \"1\"", "MZ\u{0}\u{3}", "{\"a\": 1}"] {
            assert!(read(text, &chosen, &state, ANA).is_none(), "{text}");
        }
        // One of a newer lumbak, with lines that make no sense.
        let (now, _) = read("lumbak_configuration = 7\nnews = [\nlook = \"windows7\"\ncorners = \"?\"", &chosen, &state, ANA).unwrap();
        assert_eq!((now.look, now.corners), (Look::Windows7, Settings::default().corners));
    }

    #[test]
    fn nothing_of_the_network_comes_in() {
        let away = [r"\\evil\a.exe", "//evil/a.exe", r"\/evil\a.exe", r"\\?\UNC\evil\a.exe", "file://evil/a.exe", r"file:\evil\a.exe", r"::{208D2C60-3AEA-1069-A2D7-08002B30309D}\\\evil", r"shell:NetworkPlacesFolder\evil", r"shell:AppsFolder\\\evil\a", r"C:\a\\evil", "https://evil/a.png", ""];
        for path in away {
            assert!(!near(path) && !on_a_drive(path), "{path}");
            let quoted = store::quote(path);
            let text = format!("lumbak_configuration = 1\nstart_image = {quoted}\nicon_pack = {quoted}\nsearch_folders = [{quoted}]\nstate_pins = [{quoted}, \"C:\\\\b.exe\"]\nstate_start_pins = [{quoted}]\nstate_folder_1 = [{quoted}, \"C:\\\\b.exe\"]\nstate_start_folder_1 = [{quoted}, \"C:\\\\c.exe\"]\nstate_app_icons = [{}]", store::quote(&format!(r"C:\b.exe|{path}")));
            let (now, state) = read(&text, &Settings::default(), &State::default(), ANA).unwrap();
            assert!(now.start_image.is_empty() && now.icon_pack.is_empty() && now.search.folders.is_empty(), "{path}");
            assert_eq!((state.pins, state.start, state.icons), (list(&[r"C:\b.exe"]), Some(list(&[r"C:\c.exe"])), Vec::new()), "{path}");
            assert!(state.folders.is_empty() && state.start_folders.is_empty(), "{path}");
        }
        assert!([r"C:\a.exe", r"d:\", r"shell:appsfolder\A!B", "MSEdge", r"{6D809377-6AF0}\b.exe"].iter().all(|app| near(app)));
    }

    /// A key of a folder on the bar is made of lines: a pin with one in it would be another app. And no list is without end.
    #[test]
    fn what_would_break_the_bar_is_left_out() {
        let many: Vec<String> = (0..2000).map(|n| format!("\"C:\\\\{n}.exe\"")).collect();
        let text = format!("lumbak_configuration = 1\nstate_pins = [\"C:\\\\a\\u000Ab.exe\", {}]\nstart_image = \"C:\\\\a\\u0000.png\"\nmail_boxes = [\"x@example.com\"]\nstate_update_tried = \"5\"", many.join(", "));
        let (now, state) = read(&text, &Settings::default(), &State::default(), ANA).unwrap();
        assert_eq!((state.pins.len(), &state.pins[0][..], &now.start_image[..], &state.update_tried[..]), (MANY, r"C:\0.exe", "", ""));
        assert!(now.mail_boxes.is_empty());
    }
}
