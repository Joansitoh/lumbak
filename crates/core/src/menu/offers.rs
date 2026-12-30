//! What a right click on a thing of the Start menu offers, and in which groups: what Windows does, as far as each
//! applies. The words, the signs and the doing are the app's.
//!
//! What a thing can be asked is told by the shell when the apps are read ([`Can`]); of one that isn't among them (a
//! pin of an app that is gone, or the first moment, before they are read) its key says what it can.
use crate::files::{program, shortcut};
use crate::search::PAGE;

/// What the shell can do with an app, besides opening it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Can {
    /// Run as administrator.
    pub elevate: bool,
    /// Show where it is: its shortcut in its folder.
    pub place: bool,
    pub uninstall: bool,
    /// It is the recycle bin.
    pub empty: bool,
}

const APPS: &str = r"shell:appsfolder\";
/// The recycle bin, as the shell calls it whatever it is found by.
const BIN: &str = "{645ff040-5081-101b-9f08-00aa002f954e}";

/// That key, or what a shortcut points to, is the recycle bin.
pub fn is_bin(place: &str) -> bool {
    place.to_ascii_lowercase().ends_with(BIN)
}

/// Who signs what is part of Windows: nobody uninstalls it.
const WINDOWS: &str = "_cw5n1h2txyewy";

impl Can {
    /// Of the app `key`, which points to `target` (empty: nobody knows). `elevates`: the shell says that it can be run
    /// as administrator. `windows` is Windows' folder: what is in it came with it.
    pub fn of(key: &str, target: &str, elevates: bool, windows: &str) -> Can {
        let (key, target, windows) = (key.to_lowercase(), target.to_lowercase(), windows.to_lowercase());
        if key.starts_with(PAGE) {
            return Can::default();
        }
        if is_bin(&key) || is_bin(&target) {
            return Can { empty: true, ..Can::default() };
        }
        if let Some(family) = package(&key) {
            return Can { elevate: elevates, place: false, uninstall: !family.ends_with(WINDOWS), empty: false };
        }
        // (Links of other kinds, `steam://` and the shell's own places, are no program of theirs.)
        let installed = target.get(1..3) == Some(r":\") && !target.starts_with(&format!(r"{}\", windows.trim_end_matches('\\')));
        Can { elevate: elevates, place: !key.ends_with(r"\microsoft.windows.explorer"), uninstall: installed, empty: false }
    }

    /// Of one that isn't among those read, by its key alone. A package doesn't say in it whether it can be elevated.
    /// Of a file or a folder of the user's. (A drive is in no other folder, nor are the shell's own places.)
    pub fn of_file(path: &str, folder: bool) -> Can {
        Can { elevate: !folder && program(path), place: path.trim_end_matches('\\').contains('\\'), ..Can::default() }
    }

    pub fn guess(key: &str, windows: &str) -> Can {
        let low = key.to_lowercase();
        Can::of(key, if low.starts_with(APPS) { "" } else { key }, package(&low).is_none(), windows)
    }
}

/// The package's family, if a key (in lower case) is a packaged app's: `<name>_<publisher>!<app>`.
fn package(key: &str) -> Option<&str> {
    key.strip_prefix(APPS)?.split_once('!').map(|(family, _)| family).filter(|family| family.contains('_'))
}

/// Something that can be done with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Do {
    Open,
    Elevate,
    Place,
    /// Among Start's pins, or out of them.
    PinStart,
    UnpinStart,
    /// The same on the bar.
    PinBar,
    UnpinBar,
    /// Never again among the most used.
    Unlist,
    Uninstall,
    /// What is in the recycle bin goes for good.
    Empty,
    /// Of a file: choose which program opens it.
    With,
    /// It, to be pasted in a folder; or its path, as text.
    Copy,
    CopyPath,
    /// What Windows says of it.
    Details,
    /// Of a folder of apps: write its name; and it is no more, its apps are where it was.
    Rename,
    Undo,
}

/// What a thing is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    App,
    /// A page of Windows' settings, or something in one.
    Page,
    File,
    Folder,
    /// Apps kept together among Start's pins (`crate::folders`).
    Kept,
}

impl Sort {
    /// Of a path.
    pub fn of(folder: bool) -> Sort {
        if folder { Sort::Folder } else { Sort::File }
    }
}

/// What was clicked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Thing {
    pub sort: Sort,
    pub can: Can,
    pub on_start: bool,
    pub on_bar: bool,
    /// It was clicked among the most used.
    pub used: bool,
    /// Another program may open it.
    pub with: bool,
}

impl Thing {
    /// A file or a folder of the user's.
    pub fn of_file(path: &str, folder: bool) -> Thing {
        Thing { sort: Sort::of(folder), can: Can::of_file(path, folder), with: !shortcut(path), ..Thing::default() }
    }
}

/// What it offers, in Windows' order: what is done with it now, where it is kept, and getting rid of it.
// ponytail: a page of the settings isn't pinned: a pin is an app for all that shows it (its icon, its name before the
// apps are read, the bar). When somebody misses it, `Start::gather` and `Bar::dress` have to know of pages.
pub fn groups(thing: Thing) -> Vec<Vec<Do>> {
    if thing.sort == Sort::Kept {
        return vec![vec![Do::Rename], vec![Do::Undo]];
    }
    let some = |all: &[(bool, Do)]| all.iter().filter(|d| d.0).map(|d| d.1).collect::<Vec<Do>>();
    let (app, can) = (thing.sort == Sort::App, thing.can);
    let (file, folder) = (thing.sort == Sort::File, thing.sort == Sort::Folder);
    [
        some(&[(true, Do::Open), (can.elevate, Do::Elevate), (file && !can.elevate && thing.with, Do::With), (can.place, Do::Place)]),
        some(&[
            (app || can.elevate || can.place, if thing.on_start { Do::UnpinStart } else { Do::PinStart }),
            (app || can.elevate || can.place, if thing.on_bar { Do::UnpinBar } else { Do::PinBar }),
            (app && thing.used, Do::Unlist),
        ]),
        some(&[((file || folder) && can.place, Do::Copy), ((file || folder) && can.place, Do::CopyPath)]),
        some(&[(can.uninstall, Do::Uninstall), (can.empty, Do::Empty), (file || folder, Do::Details)]),
    ]
    .into_iter()
    .filter(|group| !group.is_empty())
    .collect()
}

/// As many of them as there is room for, in the same order: what is asked for the least is left to the menu of a right click.
pub fn first(thing: Thing, most: usize) -> Vec<Do> {
    let mut all = groups(thing).concat();
    // (A document or a folder is seldom pinned: its other things come first.)
    let pins: &[Do] = if thing.sort != Sort::App && !thing.can.elevate { &[Do::PinStart, Do::UnpinStart, Do::PinBar, Do::UnpinBar] } else { &[] };
    for least in [Do::Details].iter().chain(pins).copied().chain([Do::Copy, Do::With, Do::Unlist, Do::Uninstall, Do::Empty, Do::PinStart, Do::UnpinStart]) {
        if all.len() > most {
            all.retain(|what| *what != least);
        }
    }
    all.truncate(most);
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: &str = r"C:\Windows";

    /// An app nothing is pinned of, with what the shell says of it.
    fn app(key: &str, target: &str, elevates: bool) -> Thing {
        Thing { can: Can::of(key, target, elevates, ROOT), ..Thing::default() }
    }

    #[test]
    fn an_app_with_a_shortcut_offers_all_in_windows_order() {
        let thing = app(r"shell:AppsFolder\MSEdge", r"C:\Program Files\Edge\msedge.exe", true);
        assert_eq!(groups(thing), [vec![Do::Open, Do::Elevate, Do::Place], vec![Do::PinStart, Do::PinBar], vec![Do::Uninstall]]);
    }

    #[test]
    fn a_packaged_app_has_no_place_and_is_elevated_only_if_the_shell_says_so() {
        let key = r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App";
        assert_eq!(groups(app(key, "", false)), [vec![Do::Open], vec![Do::PinStart, Do::PinBar], vec![Do::Uninstall]]);
        assert_eq!(groups(app(key, "", true))[0], [Do::Open, Do::Elevate]);
    }

    #[test]
    fn each_file_offers_what_can_be_done_with_it() {
        let of = |path: &str, folder| groups(Thing::of_file(path, folder));
        let (pins, kept) = (vec![Do::PinStart, Do::PinBar], vec![Do::Copy, Do::CopyPath]);
        assert_eq!(of(r"D:\Work\Notes.txt", false), [vec![Do::Open, Do::With, Do::Place], pins.clone(), kept.clone(), vec![Do::Details]]);
        assert_eq!(of(r"D:\Work\Setup.EXE", false), [vec![Do::Open, Do::Elevate, Do::Place], pins.clone(), kept.clone(), vec![Do::Details]]);
        assert_eq!(of(r"D:\Work\A game.url", false)[0], [Do::Open, Do::Place]);
        assert_eq!(of(r"D:\Work\Tools.exe", true), [vec![Do::Open, Do::Place], pins, kept, vec![Do::Details]]);
        // A drive, and a place of the shell's own.
        for path in [r"D:\", "::{20D04FE0-3AEA-1069-A2D8-08002B30309D}"] {
            assert_eq!(of(path, true), [[Do::Open], [Do::Details]]);
        }
    }

    #[test]
    fn a_folder_of_apps_is_renamed_or_undone() {
        assert_eq!(groups(Thing { sort: Sort::Kept, on_start: true, ..Thing::default() }), [[Do::Rename], [Do::Undo]]);
    }

    #[test]
    fn with_less_room_the_least_asked_for_is_left_out() {
        let program = Thing::of_file(r"D:\Work\Setup.exe", false);
        assert_eq!(first(program, 6), [Do::Open, Do::Elevate, Do::Place, Do::PinStart, Do::PinBar, Do::CopyPath]);
        assert_eq!(first(program, 3), [Do::Open, Do::Elevate, Do::Place]);
        assert_eq!(first(program, 20), groups(program).concat());
        assert_eq!(first(Thing::of_file(r"D:\Work\Notes.txt", false), 5), [Do::Open, Do::With, Do::Place, Do::Copy, Do::CopyPath]);
    }

    #[test]
    fn a_setting_is_only_opened() {
        let page = Thing { sort: Sort::Page, can: Can::of("page:SettingsPageDisplay", "", true, ROOT), used: true, ..Thing::default() };
        assert_eq!(groups(page), [[Do::Open]]);
    }

    #[test]
    fn what_came_with_windows_is_not_uninstalled() {
        let gone = |key, target| Can::of(key, target, true, ROOT).uninstall;
        assert!(!gone(r"C:\WINDOWS\system32\cmd.exe", r"C:\WINDOWS\system32\cmd.exe"));
        assert!(!gone(r"shell:AppsFolder\windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel", ""));
        assert!(!gone(r"shell:AppsFolder\Microsoft.Windows.ControlPanel", "::{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}"));
        assert!(gone(r"C:\WindowsTools\a.exe", r"C:\WindowsTools\a.exe"));
    }

    #[test]
    fn a_link_to_another_program_is_not_its_own_to_uninstall() {
        assert_eq!(Can::of(r"shell:AppsFolder\steam://rungameid/730", "steam://rungameid/730", false, ROOT), Can { elevate: false, place: true, uninstall: false, empty: false });
    }

    /// Pinned by its own name or by a shortcut to it.
    #[test]
    fn the_recycle_bin_is_emptied_and_nothing_else_is() {
        let bin = "::{645FF040-5081-101B-9F08-00AA002F954E}";
        for (key, target) in [(bin, ""), (r"C:\u\Bin.lnk", bin), (r"shell:AppsFolder\Microsoft.AutoGenerated.{1}", bin)] {
            assert_eq!(groups(app(key, target, true)), [vec![Do::Open], vec![Do::PinStart, Do::PinBar], vec![Do::Empty]], "{key}");
        }
        assert!(!app(r"C:\a.exe", r"C:\a.exe", true).can.empty);
    }

    #[test]
    fn file_explorer_is_in_no_folder() {
        assert!(!Can::of(r"shell:AppsFolder\Microsoft.Windows.Explorer", "::{52205FD8}", false, ROOT).place);
    }

    #[test]
    fn what_is_pinned_can_be_unpinned_each_place_by_itself() {
        let on = |on_start, on_bar| groups(Thing { on_start, on_bar, ..Thing::default() })[1].clone();
        assert_eq!(on(true, false), [Do::UnpinStart, Do::PinBar]);
        assert_eq!(on(false, true), [Do::PinStart, Do::UnpinBar]);
    }

    #[test]
    fn only_from_the_most_used_can_it_be_taken_off_that_list() {
        assert_eq!(groups(Thing { used: true, ..Thing::default() })[1], [Do::PinStart, Do::PinBar, Do::Unlist]);
        assert!(!groups(Thing::default())[1].contains(&Do::Unlist));
    }

    #[test]
    fn one_that_was_not_read_is_told_by_its_key() {
        assert_eq!(Can::guess(r"C:\Tools\a.exe", ROOT), Can { elevate: true, place: true, uninstall: true, empty: false });
        assert_eq!(Can::guess(r"shell:AppsFolder\Some.App_x!App", ROOT), Can { elevate: false, place: false, uninstall: true, empty: false });
    }
}
