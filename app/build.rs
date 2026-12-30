//! The file's icon: `lumbak.res` is `lumbak.rc` compiled once with Windows' own `rc.exe` and kept in
//! the repo, so that a build needs no resource compiler and no crate for it. The linker takes it as it is.
//! `scripts/icon.ps1` draws the mark into `lumbak.ico` and compiles it again.
#[path = "../crates/compose/pack.rs"]
mod pack;

fn main() {
    // The builds for trying the program carry what is made up for it (`--fake-…`); the one that ships, the only one made for
    // size, doesn't.
    println!("cargo:rustc-check-cfg=cfg(trials)");
    if std::env::var("OPT_LEVEL").is_ok_and(|level| level != "z") {
        println!("cargo:rustc-cfg=trials");
    }
    tongues();
    // Which commit this build is of and when that was made, for the settings to say: whoever tries each build
    // has to know which one is running.
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git").args(args).output().ok().filter(|o| o.status.success())?;
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
    };
    if let Some(log) = git(&["rev-parse", "--git-path", "logs/HEAD"]) {
        println!("cargo:rerun-if-changed={log}");
    }
    let build = git(&["log", "-1", "--format=%h, %cd", "--date=format:%d/%m %H:%M"]).unwrap_or_default();
    println!("cargo:rustc-env=LUMBAK_BUILD={build}");
    println!("cargo:rerun-if-changed=lumbak.res");
    // (The program tells only the changes of the newest version, with those of 2.1.0 in 2.1.4: the rest is not carried
    // in it. What is still "Unreleased" is what a nightly tells.)
    println!("cargo:rerun-if-changed=../CHANGELOG.md");
    let notes = std::fs::read_to_string("../CHANGELOG.md").expect("CHANGELOG.md is in the repo");
    let newest = notes.match_indices("\n## ").map(|(at, _)| &notes[at + 1..]).find(|s| !s.starts_with("## Unreleased")).unwrap_or_default();
    let same = newest.lines().next().and_then(|line| line.rsplit_once('.')).map_or("## ", |v| v.0);
    let end = newest.match_indices("\n## ").map(|(at, _)| at + 1).find(|at| !newest[*at..].starts_with(&format!("{same}.")));
    let newest = &newest[..end.unwrap_or(newest.len())];
    std::fs::write(format!("{}/latest.md", std::env::var("OUT_DIR").unwrap_or_default()), newest).expect("the build's own folder can be written");
    println!("cargo:rerun-if-env-changed=LUMBAK_VERSION");
    let nightly = std::env::var("LUMBAK_VERSION").is_ok_and(|version| version.contains("-nightly"));
    let coming = notes.split_once("\n## Unreleased").filter(|_| nightly).map_or("", |(_, rest)| rest.split("\n## ").next().unwrap_or_default());
    std::fs::write(format!("{}/coming.md", std::env::var("OUT_DIR").unwrap_or_default()), coming).expect("the build's own folder can be written");
    let of = |name: &str| std::env::var(name).unwrap_or_default();
    let version = std::env::var("LUMBAK_VERSION").unwrap_or_else(|_| of("CARGO_PKG_VERSION"));
    let mut res = std::fs::read("lumbak.res").expect("lumbak.res is in the repo");
    res.extend(resource(16, about(&version)));
    println!("cargo:rerun-if-changed=lumbak.manifest");
    res.extend(resource(24, std::fs::read("lumbak.manifest").expect("lumbak.manifest is in the repo")));
    let out = format!("{}\\lumbak.res", of("OUT_DIR"));
    std::fs::write(&out, res).expect("the build's own folder can be written");
    println!("cargo:rustc-link-arg-bins={out}");
}

/// The languages' tables (`lang/`), packed: all their English lines, and each one's own in the same order, with an empty one where it
/// has none or says it as English does. (Those that share a file with the English would have it seventeen times.)
fn tongues() {
    println!("cargo:rerun-if-changed=../lang");
    let out = std::env::var("OUT_DIR").unwrap_or_default();
    let mut files: Vec<_> = std::fs::read_dir("../lang").expect("lang/ is in the repo").flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "txt")).collect();
    files.sort();
    let mut english = Vec::<String>::new();
    let mut places = std::collections::HashMap::<String, usize>::new();
    let mut index = String::new();
    for path in files {
        let file = std::fs::read_to_string(&path).expect("a table is UTF-8");
        let lines: Vec<&str> = file.lines().filter(|line| !line.is_empty() && !line.starts_with('#')).collect();
        let mut ours = vec![""; english.len()];
        for pair in lines.chunks_exact(2) {
            let at = *places.entry(pair[0].into()).or_insert_with(|| {
                english.push(pair[0].into());
                english.len() - 1
            });
            ours.resize(english.len().max(ours.len()), "");
            ours[at] = if pair[0] == pair[1] { "" } else { pair[1] };
        }
        let code = path.file_stem().unwrap_or_default().to_string_lossy();
        std::fs::write(format!("{out}/{code}.lzms"), pack::pack(ours.join("\n").as_bytes())).expect("the build's own folder can be written");
        index += &format!("(\"{code}\", include_bytes!(concat!(env!(\"OUT_DIR\"), \"/{code}.lzms\"))), ");
    }
    std::fs::write(format!("{out}/english.lzms"), pack::pack(english.join("\n").as_bytes())).expect("the build's own folder can be written");
    let index = format!("const OURS: &[(&str, &[u8])] = &[{index}];\nconst KEYS: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/english.lzms\"));\n");
    std::fs::write(format!("{out}/tongues.rs"), index).expect("the build's own folder can be written");
}

/// What Windows shows of the file in its Properties and in Task Manager: whose it is, what it is and its version.
/// A program that does not say is one that antiviruses take for something else. Written here, and not in
/// `lumbak.rc`, because the version changes with each build.
fn about(version: &str) -> Vec<u8> {
    let wide = |s: &str| s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect::<Vec<u8>>();
    let even = |v: &mut Vec<u8>| v.resize(v.len().next_multiple_of(4), 0);
    // A node of the tree: its length, its value's, whether that is text, its name, the value and what hangs from it.
    let node = |key: &str, text: bool, value: &[u8], inside: &[Vec<u8>]| {
        let count = if text { value.len() / 2 } else { value.len() } as u16;
        let mut v = vec![0; 2];
        v.extend(count.to_le_bytes());
        v.extend(u16::from(text).to_le_bytes());
        v.extend(wide(key));
        even(&mut v);
        v.extend(value);
        for one in inside {
            even(&mut v);
            v.extend(one);
        }
        let len = v.len() as u16;
        v[..2].copy_from_slice(&len.to_le_bytes());
        v
    };
    // "2.1.0-nightly.549" is 2.1.0.549.
    let mut n = version.split(|c: char| !c.is_ascii_digit()).filter_map(|p| p.parse::<u16>().ok());
    let [a, b, c, d] = std::array::from_fn(|_| u32::from(n.next().unwrap_or(0)));
    let (high, low) = (a << 16 | b, c << 16 | d);
    // VS_FIXEDFILEINFO: its mark and its own version, the file's and the product's, and that it is a program for Windows.
    let fixed = [0xFEEF_04BD, 0x1_0000, high, low, high, low, 0x3F, 0, 0x4_0004, 1, 0, 0, 0u32];
    let fixed: Vec<u8> = fixed.iter().flat_map(|n| n.to_le_bytes()).collect();
    let says = [
        ("CompanyName", "Joansitoh"),
        ("FileDescription", "lumbak"),
        ("FileVersion", version),
        ("InternalName", "lumbak"),
        ("LegalCopyright", "Joansitoh, github.com/Joansitoh/lumbak"),
        ("OriginalFilename", "lumbak.exe"),
        ("ProductName", "lumbak"),
        ("ProductVersion", version),
    ];
    let says: Vec<_> = says.iter().map(|(key, value)| node(key, true, &wide(value), &[])).collect();
    // English, in Unicode.
    let strings = node("StringFileInfo", true, &[], &[node("040904b0", true, &[], &says)]);
    let tongue = node("VarFileInfo", true, &[], &[node("Translation", false, &[0x09, 0x04, 0xB0, 0x04], &[])]);
    node("VS_VERSION_INFO", false, &fixed, &[strings, tongue])
}

/// One more thing in a .res, the first of its kind (16, a version; 24, a manifest): its head, with the lengths, the kind, its
/// number, and the flags and language; and then what it is.
fn resource(kind: u32, data: Vec<u8>) -> Vec<u8> {
    let mut out = Vec::new();
    for n in [data.len() as u32, 32, kind << 16 | 0xFFFF, 0x1_FFFF, 0, 0x0409_0030, 0, 0] {
        out.extend(n.to_le_bytes());
    }
    out.extend(data);
    out.resize(out.len().next_multiple_of(4), 0);
    out
}
