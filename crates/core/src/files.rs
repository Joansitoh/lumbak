//! Files and folders of the user's, as the search has them: which are worth showing, and how they are told.

/// Not worth a place in what is found: libraries and what a build leaves behind, and what is in folders of such.
pub fn junk(path: &str) -> bool {
    const ENDS: [&str; 13] = ["dll", "pdb", "obj", "o", "rlib", "rmeta", "ilk", "exp", "pyc", "class", "mui", "sys", "tmp"];
    let mut parts = path.split('\\');
    let name = parts.next_back().unwrap_or_default();
    if name.eq_ignore_ascii_case("desktop.ini") || name.rsplit_once('.').is_some_and(|(_, end)| ENDS.iter().any(|x| end.eq_ignore_ascii_case(x))) {
        return true;
    }
    let mut target = false; // a build's folder: only some of those in it are leftovers
    parts.any(|part| {
        let is = |names: &[&str]| names.iter().any(|name| part.eq_ignore_ascii_case(name));
        target |= is(&["target"]);
        is(&["node_modules", ".git", "__pycache__"]) || target && is(&["deps", "incremental", ".fingerprint", "build"])
    })
}

/// A file's name as it is shown: a shortcut's without its ending, as Explorer has it.
pub fn title(path: &str) -> &str {
    let name = path.trim_end_matches('\\').rsplit('\\').next().unwrap_or(path);
    if shortcut(name) { name.rsplit_once('.').map_or(name, |n| n.0) } else { name }
}

/// It only leads to something else.
pub fn shortcut(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, end)| ["lnk", "url"].iter().any(|x| end.eq_ignore_ascii_case(x)))
}

/// Where a file is, in few words: the folder it is in and the one that is in, which tell it from others of its name.
pub fn place(path: &str) -> String {
    let Some((folder, _)) = path.trim_end_matches('\\').rsplit_once('\\') else { return String::new() };
    let mut last = folder.rsplitn(3, '\\');
    let (name, over, more) = (last.next().unwrap_or_default(), last.next().unwrap_or_default(), last.next());
    match (over, more) {
        ("", _) => format!(r"{name}\"),
        // (Of a drive, all of it is short enough.)
        (_, None) => format!(r"{over}\{name}"),
        _ if name.len() + over.len() > 40 => name.to_string(),
        _ => format!(r"{over}\{name}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leftovers_are_not_shown() {
        for path in [r"C:\a\b.DLL", r"C:\src\x\target\debug\deps\x-1.exe", r"C:\src\node_modules\a\README.md", r"C:\a\Desktop.ini"] {
            assert!(junk(path), "{path}");
        }
        for path in [r"C:\src\x\target\release\x.exe", r"C:\a\build\notes.txt", r"C:\a\node_modules", r"C:\a\LICENSE"] {
            assert!(!junk(path), "{path}");
        }
    }

    #[test]
    fn a_file_is_told_by_its_name_and_the_folders_around_it() {
        assert_eq!([title(r"C:\a\Notes.txt"), title(r"C:\a\A game.url"), title(r"D:\")], ["Notes.txt", "A game", "D:"]);
        assert_eq!([place(r"C:\Made up\Work\2026\a.txt"), place(r"D:\Work\a.txt"), place(r"D:\a.txt"), place(r"D:\")], [r"Work\2026", r"D:\Work", r"D:\", ""]);
    }
}
