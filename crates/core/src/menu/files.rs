//! Files and folders of the user's, as the search has them: which are worth showing, and how they are told.

/// Where the search looks for files, as the user has it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Search {
    /// Folders, or whole drives, that lumbak keeps a list of by itself.
    pub folders: Vec<String>,
    /// Never found: whole paths, or names with `*` for anything. (Besides those of [`LeaveOut`].)
    pub leave_out: Vec<String>,
    /// In those folders, also what Explorer hides.
    pub hidden: bool,
    /// In Windows' own index too.
    pub windows: bool,
}

impl Default for Search {
    fn default() -> Search {
        Search { folders: Vec::new(), leave_out: Vec::new(), hidden: false, windows: true }
    }
}

/// Those with plain text in them, by how their name ends: these are read when it is looked for inside.
pub const TEXT: [&str; 84] = [
    "txt", "md", "markdown", "log", "csv", "tsv", "json", "jsonc", "xml", "yaml", "yml", "toml", "ini", "cfg", "conf", "env", "html", "htm", "css", "scss", "less", "js", "mjs", "cjs", "ts",
    "tsx", "jsx", "vue", "svelte", "py", "rs", "go", "java", "kt", "kts", "c", "h", "cc", "cpp", "hpp", "cs", "fs", "vb", "php", "rb", "pl", "lua", "swift", "dart", "scala", "sh", "bash",
    "zsh", "ps1", "psm1", "bat", "cmd", "sql", "graphql", "proto", "tex", "bib", "rtf", "srt", "vtt", "nfo", "properties", "gradle", "cmake", "mk", "dockerfile", "gitignore", "slint",
    "rst", "adoc", "org", "ics", "vcf", "eml", "reg", "inf", "svg", "ahk", "r",
];

/// Folders nobody looks for anything in: what programs, builds and Windows keep for themselves.
pub const OWN: [&str; 14] =
    ["node_modules", ".git", ".svn", ".hg", "__pycache__", ".venv", ".cache", ".gradle", ".vs", ".idea", "AppData", "$RECYCLE.BIN", "System Volume Information", "WinSxS"];

/// What isn't to be found: [`OWN`], leftovers ([`junk`]), and what the user says.
pub struct LeaveOut {
    /// In small letters, both.
    names: Vec<String>,
    paths: Vec<String>,
}

impl LeaveOut {
    pub fn new(user: &[String]) -> LeaveOut {
        let user = user.iter().map(|one| one.trim().trim_end_matches('\\').to_lowercase()).filter(|one| !one.is_empty());
        // (A drive has no `\` left.)
        let (paths, mut names): (Vec<String>, Vec<String>) = user.partition(|one| one.contains(['\\', ':']));
        names.extend(OWN.map(str::to_lowercase));
        LeaveOut { names, paths }
    }

    /// Whether what is called so, at `path`, is one of them; and then so is all that is in it.
    pub fn has(&self, name: &str, folder: bool, path: impl Fn() -> String) -> bool {
        if folder && junk(&(path() + r"\a")) || !folder && leftover(name) {
            return true;
        }
        let name = name.to_lowercase();
        self.names.iter().any(|one| like(&name, one)) || !self.paths.is_empty() && self.path(&path())
    }

    /// Whether that is one of the user's paths, or in one.
    fn path(&self, path: &str) -> bool {
        self.paths.iter().any(|one| within(path, one))
    }

    /// Whether a path that comes from elsewhere is one of them, or in one.
    pub fn holds(&self, path: &str) -> bool {
        junk(path) || self.path(path) || path.split('\\').any(|part| self.names.iter().any(|one| like(&part.to_lowercase(), one)))
    }
}

/// Whether `name` is as `one` says, `*` being anything.
fn like(name: &str, one: &str) -> bool {
    let Some((first, rest)) = one.split_once('*') else { return name == one };
    let (middle, last) = rest.rsplit_once('*').unwrap_or(("", rest));
    let Some(mut name) = name.strip_prefix(first) else { return false };
    for part in middle.split('*') {
        let Some((_, after)) = name.split_once(part) else { return false };
        name = after;
    }
    name.ends_with(last)
}

/// Whether that is this folder, or something in it.
pub fn within(path: &str, folder: &str) -> bool {
    let folder = folder.trim_end_matches('\\');
    path.get(..folder.len()).is_some_and(|start| start.to_lowercase() == folder.to_lowercase()) && matches!(path.as_bytes().get(folder.len()), None | Some(b'\\'))
}

/// A file nobody looks for, by its name alone.
fn leftover(name: &str) -> bool {
    const ENDS: [&str; 13] = ["dll", "pdb", "obj", "o", "rlib", "rmeta", "ilk", "exp", "pyc", "class", "mui", "sys", "tmp"];
    name.eq_ignore_ascii_case("desktop.ini") || name.rsplit_once('.').is_some_and(|(_, end)| ENDS.iter().any(|x| end.eq_ignore_ascii_case(x)))
}

/// Not worth a place in what is found: libraries and what a build leaves behind, and what is in folders of such.
pub fn junk(path: &str) -> bool {
    let mut parts = path.split('\\');
    if leftover(parts.next_back().unwrap_or_default()) {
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

/// It is a program, which can be started as an administrator.
pub fn program(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, end)| ["exe", "bat", "cmd", "com"].iter().any(|x| end.eq_ignore_ascii_case(x)))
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
    fn what_is_left_out() {
        let out = LeaveOut::new(&["*.bak".into(), r"D:\Made up\Old\".into(), "a*b*c".into(), " ".into(), "E:\\".into()]);
        let has = |path: &str, folder| out.has(path.rsplit('\\').next().unwrap(), folder, || path.to_string());
        for (path, folder) in [(r"D:\x\Node_Modules", true), (r"D:\x\n.BAK", false), (r"D:\made up\old", true), (r"D:\Made up\Old\n.txt", false), (r"D:\axxbyyc", false), (r"C:\$Recycle.Bin", true), (r"D:\x.dll", false), (r"D:\x\target\deps", true), (r"E:\n.txt", false)] {
            assert!(has(path, folder), "{path}");
        }
        for (path, folder) in [(r"D:\x\n.bak.txt", false), (r"D:\Made up\Older", true), (r"D:\acb", false), (r"D:\x\my.dll", true), (r"D:\x\target", true)] {
            assert!(!has(path, folder), "{path}");
        }
        assert!(out.holds(r"C:\x\.git\config") && out.holds(r"D:\Made up\Old\a\b.txt") && !out.holds(r"D:\Made up\b.txt"));
        assert!(like("ab", "a*b") && !like("ab", "ab*ab") && like("x", "*"));
    }

    #[test]
    fn a_file_is_told_by_its_name_and_the_folders_around_it() {
        assert_eq!([title(r"C:\a\Notes.txt"), title(r"C:\a\A game.url"), title(r"D:\")], ["Notes.txt", "A game", "D:"]);
        assert_eq!([place(r"C:\Made up\Work\2026\a.txt"), place(r"D:\Work\a.txt"), place(r"D:\a.txt"), place(r"D:\")], [r"Work\2026", r"D:\Work", r"D:\", ""]);
    }
}
