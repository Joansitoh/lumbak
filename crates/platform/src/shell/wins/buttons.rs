//! The windows as the bar's buttons: one for each app.

use super::*;

/// One app on the bar and its open windows.
#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    pub app: String,
    /// In an order that doesn't change as they are used.
    pub windows: Vec<Win>,
    /// The one last used.
    pub recent: isize,
}

/// App keys are file names and ids: the same in any case.
pub fn same_key(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// The windows of a snapshot (front-most first) grouped by app. The apps in `before` (the keys as
/// they were last shown, or the pins) keep that order, new ones go at the end; an app in `before`
/// without a window gets no button here.
pub fn buttons(windows: Vec<Win>, before: &[String]) -> Vec<Button> {
    let mut out: Vec<Button> = Vec::new();
    for w in windows {
        match out.iter_mut().find(|b| same_key(&b.app, &w.app)) {
            Some(b) => b.windows.push(w),
            None => out.push(Button { app: w.app.clone(), recent: w.hwnd, windows: vec![w] }),
        }
    }
    for b in &mut out {
        b.windows.line_up_by_key(|w| w.hwnd);
    }
    // The sort is stable: the new ones, all `usize::MAX`, stay as they came.
    out.line_up_by_key(|b| before.iter().position(|k| same_key(k, &b.app)).unwrap_or(usize::MAX));
    out
}

/// `program_of` results that are one program: the same, or a launcher stub and the program it
/// starts from a folder under it (Squirrel's `App\app.exe` and `App\app-1.2.3\app.exe`).
pub fn same_program(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    if a.starts_with("pkg:") || b.starts_with("pkg:") {
        return false;
    }
    let (Some((da, fa)), Some((db, fb))) = (a.rsplit_once('\\'), b.rsplit_once('\\')) else { return false };
    fa == fb && (da.starts_with(&format!("{db}\\")) || db.starts_with(&format!("{da}\\")))
}

/// A Store app's package from a file in it (lowercase): `...\windowsapps\<name>_<version>_<arch>__<publisher>\...`.
pub(super) fn package_of(exe: &str) -> Option<String> {
    let folder = exe.split_once(PACKAGES)?.1.split('\\').next()?;
    let (name, publisher) = (folder.split_once('_')?.0, folder.rsplit_once("__")?.1);
    Some(format!("pkg:{name}_{publisher}"))
}

/// The last part of an app key, for one that has no better name: `C:\x\app.exe` -> `app`.
pub(super) fn last_part(app: &str) -> &str {
    let app = app.strip_prefix("proc:").unwrap_or(app);
    let end = app.rsplit(['\\', '/', '!']).next().unwrap_or(app);
    end.strip_suffix(".exe").filter(|s| !s.is_empty()).unwrap_or(end)
}

/// The program of a command line: `"C:\x y\app.exe" --a "b c"` -> `C:\x y\app.exe`.
pub(super) fn command_exe(c: &str) -> &str {
    let c = c.trim_start();
    match c.strip_prefix('"') {
        Some(r) => r.split('"').next().unwrap_or(r),
        None => c.split(' ').next().unwrap_or(c),
    }
}

/// The `<Application Id>` whose `Executable` is `rel` (the exe's path in the package). Several may
/// share one (Teams: the app and a "remote module" container): the one named like the package,
/// else the full-trust one, else the first.
pub(super) fn manifest_app(xml: &str, name: &str, rel: &str) -> Option<String> {
    let mut found: Vec<(String, bool)> = Vec::new();
    for tag in xml.split("<Application").skip(1) {
        if !tag.starts_with(char::is_whitespace) {
            continue; // <Applications>
        }
        let tag = format!(" {}", tag.split('>').next().unwrap_or("").replace(['\r', '\n', '\t'], " "));
        let attr = |k: &str| {
            let pat = format!(" {k}=\"");
            let at = tag.find(&pat)? + pat.len();
            tag[at..].split('"').next().map(str::to_string)
        };
        let exe = attr("Executable").unwrap_or_default().replace('/', "\\");
        if exe.eq_ignore_ascii_case(rel)
            && let Some(id) = attr("Id")
        {
            found.push((id, attr("EntryPoint").as_deref() == Some("Windows.FullTrustApplication")));
        }
    }
    found.iter().find(|(id, _)| id == name).or_else(|| found.iter().find(|(_, ft)| *ft)).or(found.first()).map(|(id, _)| id.clone())
}
