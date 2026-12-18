//! lumbak.exe's Windows resources: icon, version info (name, company, version) and a manifest.
//! A bare exe with none of them, unsigned, in %LOCALAPPDATA%, is what antivirus machine-learning
//! models flag as a trojan (Defender's Bearfoos.A!ml quarantined it). They're also what Task
//! Manager and Windows' Startup apps show for it.

use std::{env, fs, path::PathBuf};

fn main() {
    let dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    // CI writes the build's version here before building (major.minor.<commit count>).
    let conf = dir.join("../settings/src-tauri/tauri.conf.json");
    let icon = dir.join("../settings/src-tauri/icons/icon.ico");
    let manifest = dir.join("lumbak.exe.manifest");
    for p in [&conf, &icon, &manifest] {
        println!("cargo:rerun-if-changed={}", p.display());
    }
    let version = fs::read_to_string(&conf).ok().and_then(|s| tauri_version(&s)).unwrap_or_else(|| env::var("CARGO_PKG_VERSION").unwrap());
    // Settings shows it (General, the update check).
    println!("cargo:rustc-env=LUMBAK_VERSION={version}");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut n = version.split('.').map(|p| p.parse::<u16>().unwrap_or(0)).chain(std::iter::repeat(0));
    let num = format!("{},{},{},0", n.next().unwrap(), n.next().unwrap(), n.next().unwrap());
    // RC strings: backslashes doubled.
    let path = |p: &PathBuf| fs::canonicalize(p).unwrap_or_else(|_| p.clone()).display().to_string().trim_start_matches("\\\\?\\").replace('\\', "\\\\");

    let rc = format!(
        r#"#pragma code_page(65001)
1 ICON "{icon}"
1 24 "{manifest}"
1 VERSIONINFO
FILEVERSION {num}
PRODUCTVERSION {num}
FILEFLAGSMASK 0x3f
FILEFLAGS 0x0
FILEOS 0x40004
FILETYPE 0x1
FILESUBTYPE 0x0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "CompanyName", "lumbak"
      VALUE "FileDescription", "lumbak"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "lumbak"
      VALUE "LegalCopyright", "MIT License"
      VALUE "OriginalFilename", "lumbak.exe"
      VALUE "ProductName", "lumbak"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#,
        icon = path(&icon),
        manifest = path(&manifest),
    );
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("lumbak.rc");
    fs::write(&out, rc).unwrap();
    embed_resource::compile(&out, embed_resource::NONE).manifest_required().unwrap();
}

/// `"version": "x.y.z"` from tauri.conf.json (the first one: the top-level key).
fn tauri_version(conf: &str) -> Option<String> {
    let rest = &conf[conf.find("\"version\"")? + 9..];
    let rest = &rest[rest.find('"')? + 1..];
    Some(rest[..rest.find('"')?].to_string())
}
