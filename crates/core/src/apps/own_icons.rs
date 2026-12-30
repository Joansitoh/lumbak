//! The user's own icons for the apps: the file chosen for one app, and a pack, a folder of pictures named after
//! apps. Which file is whose is decided here; an app's own chosen file goes before the pack's, and the pack's
//! before the icon the app brings.
use crate::line_up::LineUp;
use crate::folders;
use crate::icon_look::IconLook;
use std::collections::HashMap;

/// The pictures a pack may have. With two of the same name the first kind here counts: an .ico may have been
/// drawn for the small sizes too.
const KINDS: [&str; 8] = ["ico", "svg", "png", "webp", "jpg", "jpeg", "bmp", "gif"];
const APPS: &str = r"shell:AppsFolder\";
/// Between an app and its file in a line of the state's. No path can have one.
const BETWEEN: char = '|';

/// The two name the same app. (A notification says an app's id without the folder it is listed in. A folder of the bar
/// is one more of them, and the same whatever it holds: `folders::own`.)
pub fn same(a: &str, b: &str) -> bool {
    id(a).eq_ignore_ascii_case(id(b))
}

fn id(app: &str) -> &str {
    let app = folders::own(app);
    app.strip_prefix(APPS).unwrap_or(app)
}

/// The file chosen for `app`.
pub fn chosen<'a>(icons: &'a [(String, String)], app: &str) -> Option<&'a str> {
    icons.iter().find(|(a, _)| same(a, app)).map(|(_, file)| &file[..])
}

/// That file is the app's icon from now on; with none, it has its own again.
pub fn choose(icons: &mut Vec<(String, String)>, app: &str, file: Option<&str>) {
    icons.retain(|(a, _)| !same(a, app));
    icons.extend(file.map(|file| (folders::own(app).to_string(), file.to_string())));
}

/// Whether `app` is among those left out of the look all icons have.
pub fn is_plain(plain: &[String], app: &str) -> bool {
    plain.iter().any(|a| same(a, app))
}

/// It is from now on, or no longer.
pub fn leave_out(plain: &mut Vec<String>, app: &str, out: bool) {
    plain.retain(|a| !same(a, app));
    plain.extend(out.then(|| folders::own(app).to_string()));
}

/// The look `app` has: the one they `all` have or, left out of it, its own; and with none of its own, none.
pub fn look(all: IconLook, plain: &[String], looks: &[(String, IconLook)], app: &str) -> IconLook {
    if is_plain(plain, app) { own_look(looks, app) } else { all }
}

/// The look `app` has, or had, when it is left out of the others'. (One that goes back among them keeps it for the next time.)
pub fn own_look(looks: &[(String, IconLook)], app: &str) -> IconLook {
    looks.iter().find(|(a, _)| same(a, app)).map_or(IconLook::NONE, |(_, look)| *look)
}

/// That is its own from now on.
pub fn give(looks: &mut Vec<(String, IconLook)>, app: &str, look: IconLook) {
    let app = folders::own(app);
    looks.retain(|(a, _)| !same(a, app));
    looks.extend((look != IconLook::NONE).then(|| (app.to_string(), look)));
}

/// As `state.toml` has them, a line for each app; and back.
pub fn look_lines(looks: &[(String, IconLook)]) -> Vec<String> {
    looks.iter().map(|(app, look)| format!("{app}{BETWEEN}{}", look.line())).collect()
}

pub fn looks(lines: &[String]) -> Vec<(String, IconLook)> {
    let mut looks = Vec::new();
    for (app, look) in lines.iter().filter_map(|line| line.rsplit_once(BETWEEN)).filter(|(app, _)| !app.is_empty()) {
        give(&mut looks, app, IconLook::from_line(look));
    }
    looks
}

/// As `state.toml` has them, a line for each app; and back. A line that makes no sense is left out, and of two
/// about an app the last one counts.
pub fn lines(icons: &[(String, String)]) -> Vec<String> {
    icons.iter().map(|(app, file)| format!("{app}{BETWEEN}{file}")).collect()
}

pub fn from_lines(lines: &[String]) -> Vec<(String, String)> {
    let mut icons = Vec::new();
    for (app, file) in lines.iter().filter_map(|line| line.rsplit_once(BETWEEN)).filter(|(app, file)| !app.is_empty() && !file.is_empty()) {
        choose(&mut icons, app, Some(file));
    }
    icons
}

/// The files of a folder of icons, by the name each goes by.
#[derive(Debug, Default)]
pub struct Pack(HashMap<String, String>);

impl Pack {
    /// Of the files in the folder (their names alone), those that are pictures.
    pub fn new(files: impl IntoIterator<Item = String>) -> Pack {
        let mut found: Vec<(usize, String, String)> = files
            .into_iter()
            .filter_map(|file| {
                let (name, kind) = file.rsplit_once('.')?;
                let rank = KINDS.iter().position(|k| kind.eq_ignore_ascii_case(k))?;
                let name = plain(program(name));
                (!name.is_empty()).then_some((rank, name, file))
            })
            .collect();
        found.line_up();
        let mut pack = HashMap::new();
        for (_, name, file) in found {
            pack.entry(name).or_insert(file);
        }
        Pack(pack)
    }

    /// The file for `app`, which people call `shown`.
    pub fn find(&self, app: &str, shown: &str) -> Option<&str> {
        names(app, shown).iter().find_map(|name| self.0.get(name)).map(String::as_str)
    }
}

/// What a pack may call an app, the surest first: its whole id; its program, or its package without the publisher's
/// number; the last word of an id with dots; and the name it is shown with.
fn names(app: &str, shown: &str) -> Vec<String> {
    let app = id(app);
    if app.starts_with("hwnd:") {
        return Vec::new(); // a window that nobody can say whose it is
    }
    let app = app.strip_prefix("proc:").unwrap_or(app);
    let last = app.rsplit(['\\', '/']).next().unwrap_or(app);
    let package = last.split_once('!').and_then(|(family, _)| Some(family.rsplit_once('_')?.0));
    let mut names = vec![app, program(package.unwrap_or(last))];
    // ("Microsoft.Office.WINWORD.EXE.15" is WINWORD. A program's file has no such words: its dots are its own.)
    if package.is_some() || last == app && program(last) == last {
        names.extend(package.unwrap_or(last).rsplit('.').find(|w| !w.eq_ignore_ascii_case("exe") && !w.bytes().all(|b| b.is_ascii_digit())));
    }
    names.push(program(shown));
    names.into_iter().map(plain).filter(|name| !name.is_empty()).collect()
}

/// `name` without its ".exe".
fn program(name: &str) -> &str {
    match name.len().checked_sub(4).and_then(|at| name.split_at_checked(at)) {
        Some((before, exe)) if exe.eq_ignore_ascii_case(".exe") => before,
        _ => name,
    }
}

/// As names are compared: "Visual Studio Code", "visual-studio-code" and "visual_studio_code" are one. What no
/// file's name can have goes too; the rest stays ("notepad++" is not "notepad").
fn plain(name: &str) -> String {
    name.chars().filter(|c| !c.is_whitespace() && !r#"-_.\/:*?"<>|"#.contains(*c)).flat_map(char::to_lowercase).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(files: &[&str]) -> Pack {
        Pack::new(files.iter().map(|f| f.to_string()))
    }

    #[test]
    fn a_program_goes_by_its_file() {
        let p = pack(&["Notepad++.png", "notepad.png", "chrome.exe.ico"]);
        assert_eq!(p.find(r"C:\Program Files\Notepad++\notepad++.exe", ""), Some("Notepad++.png"));
        assert_eq!(p.find(r"C:\Windows\NOTEPAD.EXE", ""), Some("notepad.png"));
        assert_eq!(p.find("proc:chrome.exe", ""), Some("chrome.exe.ico"));
        assert_eq!(p.find(r"C:\Windows\regedit.exe", ""), None);
    }

    #[test]
    fn an_app_goes_by_its_id_its_package_or_its_last_word() {
        let app = r"shell:AppsFolder\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App";
        for file in ["Microsoft.WindowsTerminal_8wekyb3d8bbwe!App.png", "microsoft.windowsterminal.png", "Windows Terminal.png"] {
            assert_eq!(pack(&[file]).find(app, ""), Some(file));
        }
        assert_eq!(pack(&["winword.png"]).find(r"shell:AppsFolder\Microsoft.Office.WINWORD.EXE.15", ""), Some("winword.png"));
        assert_eq!(pack(&["notepad++.png"]).find(r"shell:AppsFolder\{6D809377-6AF0}\Notepad++\notepad++.exe", ""), Some("notepad++.png"));
    }

    #[test]
    fn a_dot_in_a_programs_name_is_no_new_word() {
        assert_eq!(pack(&["bar.png"]).find(r"C:\a\foo.bar.exe", ""), None);
        assert_eq!(pack(&["bar.png"]).find("proc:foo.bar.exe", ""), None);
    }

    #[test]
    fn an_app_goes_by_the_name_it_is_shown_with() {
        let p = pack(&["visual-studio-code.png"]);
        assert_eq!(p.find(r"C:\Code\Code.exe", "Visual Studio Code"), Some("visual-studio-code.png"));
    }

    #[test]
    fn the_surest_name_wins() {
        let p = pack(&["Google Chrome.png", "chrome.png"]);
        assert_eq!(p.find(r"C:\Chrome\chrome.exe", "Google Chrome"), Some("chrome.png"));
    }

    #[test]
    fn of_two_with_the_same_name_the_kind_decides() {
        assert_eq!(pack(&["code.gif", "Code.PNG", "code.ico"]).find("code.exe", ""), Some("code.ico"));
    }

    #[test]
    fn what_is_no_picture_or_has_no_name_is_nobodys() {
        let p = pack(&["code.txt", "code", ".png", "---.png"]);
        assert_eq!(p.find("code.exe", ""), None);
        assert_eq!(p.find("hwnd:42", ""), None);
        assert_eq!(p.find("", ""), None);
    }

    #[test]
    fn an_app_has_one_file_or_none() {
        let mut icons = Vec::new();
        choose(&mut icons, r"shell:AppsFolder\MSEdge", Some("a.png"));
        choose(&mut icons, "msedge", Some("b.png"));
        assert_eq!((icons.len(), chosen(&icons, r"shell:AppsFolder\msEdge")), (1, Some("b.png")));
        choose(&mut icons, "MSEdge", None);
        assert_eq!(chosen(&icons, "MSEdge"), None);
    }

    #[test]
    fn an_app_is_left_out_once_or_not() {
        let mut plain = Vec::new();
        leave_out(&mut plain, r"shell:AppsFolder\MSEdge", true);
        leave_out(&mut plain, "msedge", true);
        assert_eq!((plain.len(), is_plain(&plain, r"shell:AppsFolder\msEdge")), (1, true));
        leave_out(&mut plain, "MSEdge", false);
        assert!(plain.is_empty());
    }

    #[test]
    fn a_look_of_its_own_goes_before_the_one_of_all() {
        let (all, own) = (IconLook { scale: 80, ..IconLook::NONE }, IconLook { glow: 40, ..IconLook::NONE });
        let (plain, mut looks) = (["MSEdge".to_string(), "b".into()], Vec::new());
        give(&mut looks, r"shell:AppsFolder\msedge", own);
        give(&mut looks, "c", own);
        // Its own; none, being left out alone; and that of all, though it had one.
        assert_eq!(["MSEdge", "b", "c"].map(|app| look(all, &plain, &looks, app)), [own, IconLook::NONE, all]);
    }

    #[test]
    fn looks_are_written_and_read_back() {
        let mut looks_of = vec![(r"C:\Año\a.exe".to_string(), IconLook { glow: 40, ..IconLook::NONE }), ("proc:b".into(), IconLook { scale: 70, ..IconLook::NONE })];
        assert_eq!(looks(&look_lines(&looks_of)), looks_of);
        give(&mut looks_of, "PROC:B", IconLook::NONE);
        assert_eq!(looks_of.len(), 1);
        assert!(looks(&["no look", "|glow=3", "a|"].map(String::from)).is_empty());
    }

    #[test]
    fn written_and_read_back() {
        let icons = vec![(r"C:\Año\a.exe".to_string(), r"D:\my icons\a = 1.png".to_string()), ("proc:b".into(), "b.ico".into())];
        assert_eq!(from_lines(&lines(&icons)), icons);
        let odd = ["no file", "|x.png", "a|", "a|1.png", "A|2.png"].map(String::from);
        assert_eq!(from_lines(&odd), [("A".to_string(), "2.png".to_string())]);
    }
}
