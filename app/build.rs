//! The file's icon: `lumbak.res` is `lumbak.rc` compiled once with Windows' own `rc.exe` and kept in
//! the repo, so that a build needs no resource compiler and no crate for it. The linker takes it as it is.
//! `scripts/icon.ps1` draws the mark into `lumbak.ico` and compiles it again.
fn main() {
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
    println!("cargo:rustc-link-arg-bins={}\\lumbak.res", std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
}
