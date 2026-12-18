//! Updates from GitHub Releases. Every push to main publishes a nightly: a pre-release tagged
//! `v<major.minor.commits>` (.github/workflows/build.yml). An official release is a nightly the
//! maintainer un-marks as pre-release, so both channels share one version line.
//! ponytail: the installer isn't signed; we trust GitHub's HTTPS and only download from this
//! repo's release URLs. Sign it (and check the signature) if that stops being enough.
use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const RELEASES: &str = "https://api.github.com/repos/Joansitoh/lumbak/releases?per_page=30";
const DOWNLOADS: &str = "https://github.com/Joansitoh/lumbak/releases/download/";

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Update {
    pub version: String,
    /// A pre-release (nightly), not an official release.
    pub nightly: bool,
    /// The release's `*-setup.exe`.
    pub url: String,
}

/// The newest release above `current` (nightlies too with `nightly`), or None if up to date.
pub fn check(current: &str, nightly: bool) -> Result<Option<Update>, String> {
    Ok(newest(&releases()?, current, nightly))
}

/// The installer to reinstall with: `current`'s own, or the newest on the channel when GitHub no
/// longer lists it (a dev build, an old nightly).
pub fn reinstall_url(current: &str, nightly: bool) -> Result<String, String> {
    let list = releases()?;
    same(&list, current)
        .or_else(|| newest(&list, "0.0.0", nightly).map(|u| u.url))
        .ok_or_else(|| "No lumbak release to install".into())
}

fn releases() -> Result<Value, String> {
    ureq::get(RELEASES)
        .header("User-Agent", "lumbak")
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Couldn't reach GitHub ({e})"))?
        .body_mut()
        .read_json()
        .map_err(|_| "Unexpected GitHub response".to_string())
}

/// `version`'s `*-setup.exe`, if GitHub lists that release.
fn same(list: &Value, version: &str) -> Option<String> {
    let r = list.as_array()?.iter().find(|r| r["draft"] != true && r["tag_name"].as_str().is_some_and(|t| t.trim_start_matches('v') == version))?;
    let url = r["assets"].as_array()?.iter().filter_map(|a| a["browser_download_url"].as_str()).find(|u| u.ends_with("-setup.exe"))?;
    Some(url.into())
}

/// Download `url`'s installer to the temp folder, telling `progress` (bytes so far, the total
/// when the server says it) after every chunk. Written to a `.part` file first and renamed once it
/// is all there, so a cut download is never run.
pub fn download(url: &str, mut progress: impl FnMut(u64, Option<u64>)) -> Result<PathBuf, String> {
    // The URL comes from the page: only this repo's release assets.
    if !url.starts_with(DOWNLOADS) || !url.ends_with("-setup.exe") {
        return Err("Not a lumbak release".into());
    }
    let fail = |e: &dyn std::fmt::Display| format!("Download failed ({e})");
    let path = std::env::temp_dir().join("lumbak-update-setup.exe");
    let part = path.with_extension("part");
    let mut res = ureq::get(url).header("User-Agent", "lumbak").call().map_err(|e| fail(&e))?;
    let total = res.headers().get("content-length").and_then(|v| v.to_str().ok()?.parse::<u64>().ok()).filter(|&t| t > 0);
    let mut body = res.body_mut().as_reader();
    let mut file = fs::File::create(&part).map_err(|e| fail(&e))?;
    let (mut buf, mut done) = (vec![0u8; 64 * 1024], 0u64);
    progress(0, total);
    loop {
        let n = body.read(&mut buf).map_err(|e| fail(&e))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| fail(&e))?;
        done += n as u64;
        progress(done, total);
    }
    drop(file);
    if total.is_some_and(|t| t != done) {
        _ = fs::remove_file(&part);
        return Err("Download incomplete".into());
    }
    fs::rename(&part, &path).map_err(|e| fail(&e))?;
    Ok(path)
}

/// Start the downloaded installer as an update with no window at all (`/S`): it closes the dock
/// and Settings, installs over the current version (keeps settings and shortcuts; the same version
/// goes over itself, a repair) and starts lumbak again (`/R`) with Settings open on its General
/// page (`--updated`, see the Settings exe). The caller waits for it: if it ends and the caller is
/// still alive, it didn't get to install (its exit code says why).
pub fn run_installer(path: &Path) -> Result<std::process::Child, String> {
    std::process::Command::new(path).args(["/S", "/UPDATE", "/R", "/ARGS", "--updated"]).spawn().map_err(|e| e.to_string())
}

fn newest(list: &Value, current: &str, nightly: bool) -> Option<Update> {
    let cur = semver(current)?;
    list.as_array()?
        .iter()
        .filter(|r| r["draft"] != true && (nightly || r["prerelease"] != true))
        .filter_map(|r| {
            let version = r["tag_name"].as_str()?.trim_start_matches('v').to_string();
            let v = semver(&version).filter(|v| *v > cur)?;
            let url = r["assets"].as_array()?.iter().filter_map(|a| a["browser_download_url"].as_str()).find(|u| u.ends_with("-setup.exe"))?;
            Some((v, Update { version, nightly: r["prerelease"] == true, url: url.into() }))
        })
        .max_by_key(|(v, _)| *v)
        .map(|(_, u)| u)
}

fn semver(s: &str) -> Option<(u32, u32, u32)> {
    let mut it = s.split('.').map(|p| p.parse().ok());
    Some((it.next()??, it.next()??, it.next()??))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rel(tag: &str, pre: bool) -> Value {
        json!({ "tag_name": tag, "draft": false, "prerelease": pre,
                "assets": [{ "browser_download_url": format!("{DOWNLOADS}{tag}/lumbak_x64-setup.exe") }] })
    }

    #[test]
    fn picks_the_newest_on_the_channel() {
        let list = json!([rel("v0.2.70", true), rel("v0.2.65", false), rel("v0.2.9", false), rel("v0.2.71", true)]);
        assert_eq!(newest(&list, "0.2.60", true).unwrap().version, "0.2.71");
        assert!(newest(&list, "0.2.60", true).unwrap().nightly);
        let stable = newest(&list, "0.2.60", false).unwrap();
        assert_eq!((stable.version.as_str(), stable.nightly), ("0.2.65", false)); // 65 > 9: numeric, not text
        assert_eq!(newest(&list, "0.2.71", true), None);
        assert_eq!(newest(&list, "0.2.65", false), None);
        let no_asset = json!([{ "tag_name": "v9.0.0", "prerelease": false, "assets": [] }]);
        assert_eq!(newest(&no_asset, "0.2.0", true), None);
    }

    #[test]
    fn reinstalls_its_own_version() {
        let list = json!([rel("v0.2.71", true), rel("v0.2.65", false)]);
        assert_eq!(same(&list, "0.2.65").as_deref(), Some(format!("{DOWNLOADS}v0.2.65/lumbak_x64-setup.exe").as_str()));
        assert_eq!(same(&list, "0.2.60"), None);
    }
}
