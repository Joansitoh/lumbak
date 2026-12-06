//! Updates from GitHub Releases. Every push to main publishes a nightly: a pre-release tagged
//! `v<major.minor.commits>` (.github/workflows/build.yml). An official release is a nightly the
//! maintainer un-marks as pre-release, so both channels share one version line.
//! ponytail: the installer isn't signed; we trust GitHub's HTTPS and only download from this
//! repo's release URLs. Sign it (tauri-plugin-updater) if that stops being enough.
use serde::Serialize;
use serde_json::Value;
use std::{fs, io};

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

/// Download `url`'s installer and start it: passive (a progress bar, no questions), as an update
/// (keeps shortcuts; the same version goes over itself, a repair), and `/R` starts lumbak again
/// when done (the Settings exe with no args starts the dock). The installer closes the dock and Settings itself; the caller should exit anyway.
pub fn install(url: &str) -> Result<(), String> {
    // The URL comes from the page: only run this repo's release assets.
    if !url.starts_with(DOWNLOADS) || !url.ends_with("-setup.exe") {
        return Err("Not a lumbak release".into());
    }
    let path = std::env::temp_dir().join("lumbak-update-setup.exe");
    let mut res = ureq::get(url).header("User-Agent", "lumbak").call().map_err(|e| format!("Download failed ({e})"))?;
    let mut file = fs::File::create(&path).map_err(|e| e.to_string())?;
    io::copy(&mut res.body_mut().as_reader(), &mut file).map_err(|e| format!("Download failed ({e})"))?;
    drop(file);
    std::process::Command::new(&path).args(["/P", "/UPDATE", "/R"]).spawn().map_err(|e| e.to_string())?;
    Ok(())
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
