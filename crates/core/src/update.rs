//! What the updater decides: what a feed says, which version comes after which, and when to ask.
//! `docs/UPDATES.md` has the feed's format and how a release is signed.
use crate::json::Json;
use crate::settings::Channel;
use crate::store;
use std::fmt;
use std::time::Duration;

/// `1.2.3`, or `1.2.3-nightly.45`: the 45th build on the way to 1.2.3, which comes after all of them.
/// Ordered by its fields, so the release is the last build there can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    major: u32,
    minor: u32,
    patch: u32,
    build: u32,
}

const RELEASE: u32 = u32::MAX;

impl Version {
    /// For a build whose own makes no sense: every other one is newer.
    pub const LEAST: Version = Version { major: 0, minor: 0, patch: 0, build: 0 };

    /// Only as it would be written back: no `+1`, no `01`, no `v`.
    pub fn parse(text: &str) -> Option<Version> {
        let (numbers, build) = match text.split_once("-nightly.") {
            Some((numbers, build)) => (numbers, build.parse().ok().filter(|b| *b != RELEASE)?),
            None => (text, RELEASE),
        };
        let mut parts = numbers.split('.').map(|part| part.parse().ok());
        let version = Version { major: parts.next()??, minor: parts.next()??, patch: parts.next()??, build };
        (version.to_string() == text).then_some(version)
    }

    pub fn is_nightly(self) -> bool {
        self.build != RELEASE
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if self.is_nightly() { write!(f, "-nightly.{}", self.build) } else { Ok(()) }
    }
}

/// What a channel offers. Nothing in it is to be believed before the platform's `verify`.
#[derive(Clone, Debug, PartialEq)]
pub struct Feed {
    pub version: Version,
    /// Where the exe is. Always https.
    pub url: String,
    pub sha256: [u8; 32],
    /// ECDSA P-256 over `sha256`: r and s, one after the other.
    pub signature: [u8; 64],
}

impl Feed {
    /// None if anything is missing or isn't exactly what it should be.
    pub fn parse(text: &str) -> Option<Feed> {
        let table = store::parse(text);
        Some(Feed {
            version: Version::parse(table.text("version")?)?,
            url: table.text("url").filter(|url| url.starts_with("https://"))?.to_string(),
            sha256: bytes(table.text("sha256")?)?,
            signature: bytes(table.text("signature")?)?,
        })
    }
}

impl Feed {
    /// As `parse` reads it: what is kept beside a file that waits to be put in place.
    pub fn written(&self) -> String {
        let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
        format!("version = \"{}\"\nurl = \"{}\"\nsha256 = \"{}\"\nsignature = \"{}\"\n", self.version, self.url, hex(&self.sha256), hex(&self.signature))
    }
}

/// The newest that `channel` may have of what GitHub lists of a repository's releases (`json`), as a feed with no
/// signature: there, its word for a file is the SHA-256 it gives of it, over https. A draft is none, nor a release with
/// no file of ours: one whose address begins with `downloads` and ends in `-setup.exe`, with its hash told. The stable
/// channel has no pre-release. The outer None: that is no list.
pub fn listed(json: &str, downloads: &str, channel: Channel) -> Option<Option<Feed>> {
    let list = Json::of(json).filter(|_| json.trim_start_matches('\u{feff}').trim_start().starts_with('['))?;
    let one = |release: Json| {
        let version = Version::parse(release.get("tag_name")?.text()?.strip_prefix('v')?)?;
        let stable = !version.is_nightly() && release.get("prerelease")?.flag() == Some(false);
        if release.get("draft")?.flag() != Some(false) || (channel == Channel::Stable && !stable) {
            return None;
        }
        release.get("assets")?.items().find_map(|asset| {
            let url = asset.get("browser_download_url")?.text()?;
            let sha256 = bytes(asset.get("digest")?.text()?.strip_prefix("sha256:")?)?;
            // (Nothing in it that would end the line it is written down in.)
            let plain = url.bytes().all(|b| b.is_ascii_graphic() && b != b'"' && b != b'\\');
            (plain && url.starts_with(downloads) && url.ends_with("-setup.exe")).then_some(Feed { version, url, sha256, signature: [0; 64] })
        })
    };
    Some(list.items().filter_map(one).max_by_key(|feed| feed.version))
}

/// `N` bytes written in hexadecimal, and nothing else.
pub fn bytes<const N: usize>(hex: &str) -> Option<[u8; N]> {
    if hex.len() != 2 * N || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0; N];
    for (n, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * n..2 * n + 2], 16).ok()?;
    }
    Some(out)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// There is nothing newer for this channel.
    Stay,
    /// There is, but it was tried on this PC and did not run.
    Refuse,
    Take,
}

/// What to do about `feed`. `tried` is the last version that was put in place: offered again, it did not run here,
/// and it is taken only if the user asks (`by_hand`).
pub fn decide(mine: Version, feed: &Feed, channel: Channel, tried: &str, by_hand: bool) -> Step {
    // (A nightly in the stable feed is a mistake, or worse.)
    if feed.version <= mine || (channel == Channel::Stable && feed.version.is_nightly()) {
        return Step::Stay;
    }
    if feed.version.to_string() == tried && !by_hand { Step::Refuse } else { Step::Take }
}

const MINUTE: i64 = 60;
/// From an answer to the next question, while it runs.
const OFTEN: i64 = 6 * 60 * MINUTE;
/// From a question with no answer to the next: at sign-in, or just awake, the network may not be there yet.
const AGAIN: i64 = 15 * MINUTE;
/// One that has just started asks whenever the last answer was, but not if any asked so little ago: started again and again, it would
/// use up the 60 questions an hour GitHub takes from an address.
const JUST: i64 = 10 * MINUTE;

/// Whether it is time to ask by itself, in seconds of the clock. `answered` is when there last was an answer and `sought` when it was
/// last asked, by this run or another (0: never); `first`: this run hasn't looked yet. A time that is still to come is of a clock that was wrong.
pub fn due(now: i64, answered: i64, sought: i64, first: bool) -> bool {
    let passed = |since: i64, wait: i64| !(0..wait).contains(&now.saturating_sub(since));
    if first { passed(sought, JUST) } else { passed(answered, OFTEN) && passed(sought, AGAIN) }
}

/// Whether a new version that `ended` so long after it was started, with that code, is kept. One that ends at once is
/// not, whatever it says; later, only one that ended well: the user quit it. (None: it is still running.)
pub fn kept(ended: Option<(Duration, i32)>) -> bool {
    ended.is_none_or(|(after, code)| after > Duration::from_secs(5) && code == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    fn feed(of: &str) -> Feed {
        Feed { version: version(of), url: "https://a/b".into(), sha256: [0; 32], signature: [0; 64] }
    }

    fn text(version: &str, url: &str, sha256: &str, signature: &str) -> String {
        format!("version = \"{version}\"\nurl = \"{url}\"\nsha256 = \"{sha256}\"\nsignature = \"{signature}\"\n")
    }

    #[test]
    fn versions_go_up_and_a_release_comes_after_its_nightlies() {
        let all = ["0.4.9", "0.4.10", "0.5.0-nightly.9", "0.5.0-nightly.356", "0.5.0", "0.5.1-nightly.1", "1.0.0"];
        assert!(all.windows(2).all(|pair| version(pair[0]) < version(pair[1])));
        assert!(all.iter().all(|text| version(text).to_string() == *text));
    }

    #[test]
    fn only_a_version_is_a_version() {
        for bad in ["", "1", "1.2", "1.2.3.4", "v1.2.3", "+1.2.3", "01.2.3", "1.2.3 ", "1.2.-3", "1.2.3-beta.1", "1.2.3-nightly", "1.2.3-nightly.", "1.2.3-nightly.x", "1.2.3-nightly.4294967295", "1.2.4294967296"] {
            assert_eq!(Version::parse(bad), None, "{bad:?}");
        }
    }

    /// GitHub's list, as much of it as is looked at.
    fn release(tag: &str, pre: bool, draft: bool, url: &str, digest: &str) -> String {
        format!(r#"{{"tag_name": "{tag}", "draft": {draft}, "prerelease": {pre}, "body": "notes [x]", "assets": [{{"name": "a.zip", "browser_download_url": "https://d/a.zip"}}, {{"browser_download_url": "{url}", "digest": "{digest}"}}]}}"#)
    }

    #[test]
    fn the_newest_release_of_the_channel_is_taken_from_the_list() {
        let hash = format!("sha256:{}", "ab".repeat(32));
        let ours = |tag: &str, pre: bool| release(tag, pre, false, &format!("https://d/{tag}/lumbak-setup.exe"), &hash);
        let list = format!("[{}, {}, {}, {}]", ours("v2.0.0-nightly.7", true), ours("v2.0.1-nightly.9", true), ours("v2.0.0", false), ours("v1.9.0", false));
        let newest = |channel| listed(&list, "https://d/", channel).unwrap().map(|feed| (feed.version.to_string(), feed.url));
        assert_eq!(newest(Channel::Stable), Some(("2.0.0".into(), "https://d/v2.0.0/lumbak-setup.exe".into())));
        assert_eq!(newest(Channel::Nightly).unwrap().0, "2.0.1-nightly.9");
        // What it is written down as is read back the same.
        let feed = listed(&list, "https://d/", Channel::Stable).unwrap().unwrap();
        assert_eq!(Feed::parse(&feed.written()), Some(feed));
    }

    #[test]
    fn a_release_that_is_not_wholly_ours_is_none() {
        let hash = format!("sha256:{}", "ab".repeat(32));
        let none = |one: String| assert_eq!(listed(&format!("[{one}]"), "https://d/", Channel::Nightly), Some(None), "{one}");
        none(release("v2.0.0", false, true, "https://d/lumbak-setup.exe", &hash)); // a draft
        none(release("2.0.0", false, false, "https://d/lumbak-setup.exe", &hash)); // no version
        none(release("v2.0.0", false, false, "https://elsewhere/lumbak-setup.exe", &hash));
        none(release("v2.0.0", false, false, "https://d/lumbak.exe", &hash));
        none(release("v2.0.0", false, false, "https://d/lumbak-setup.exe", "md5:00")); // no hash told
        none(release("v2.0.0", false, false, "https://d/x\\\"y-setup.exe", &hash));
        // A pre-release is not for the stable channel, whatever its version says.
        assert_eq!(listed(&format!("[{}]", release("v2.0.0", true, false, "https://d/lumbak-setup.exe", &hash)), "https://d/", Channel::Stable), Some(None));
        // What is no list is told apart from a list with nothing.
        assert_eq!((listed("[]", "https://d/", Channel::Nightly), listed("{\"message\": \"no\"}", "https://d/", Channel::Nightly), listed("[", "https://d/", Channel::Nightly)), (Some(None), None, None));
    }

    #[test]
    fn a_feed_is_read() {

        let read = Feed::parse(&text("1.2.3", "https://a/b.exe", &"aB".repeat(32), &"01".repeat(64))).unwrap();
        assert_eq!(read, Feed { version: version("1.2.3"), url: "https://a/b.exe".into(), sha256: [0xAB; 32], signature: [1; 64] });
    }

    #[test]
    fn a_feed_with_anything_wrong_is_none() {
        let (sha, sig) = ("ab".repeat(32), "01".repeat(64));
        for bad in [
            String::new(),
            "<html>404</html>".into(),
            text("1.2", "https://a", &sha, &sig),
            text("1.2.3", "http://a", &sha, &sig),
            text("1.2.3", "file:///a", &sha, &sig),
            text("1.2.3", "https://a", &sha[2..], &sig),
            text("1.2.3", "https://a", &sha.replace('a', "g"), &sig),
            text("1.2.3", "https://a", &"ñ".repeat(32), &sig),
            text("1.2.3", "https://a", &sha, ""),
            text("1.2.3", "https://a", &sha, &sig).replace("signature", "sig"),
        ] {
            assert_eq!(Feed::parse(&bad), None, "{bad}");
        }
    }

    #[test]
    fn never_the_same_version_nor_one_before() {
        for old in ["1.2.3", "1.2.2", "1.2.3-nightly.99"] {
            assert_eq!(decide(version("1.2.3"), &feed(old), Channel::Nightly, "", true), Step::Stay, "{old}");
        }
    }

    #[test]
    fn a_nightly_is_only_for_who_asked_for_them() {
        let step = |channel| decide(version("1.2.3"), &feed("1.2.4-nightly.1"), channel, "", true);
        assert_eq!((step(Channel::Stable), step(Channel::Nightly)), (Step::Stay, Step::Take));
    }

    #[test]
    fn from_a_nightly_to_its_release() {
        assert_eq!(decide(version("1.2.4-nightly.7"), &feed("1.2.4"), Channel::Stable, "", false), Step::Take);
    }

    #[test]
    fn one_that_did_not_run_is_tried_again_only_by_hand() {
        let step = |by_hand| decide(version("1.0.0"), &feed("1.1.0"), Channel::Stable, "1.1.0", by_hand);
        assert_eq!((step(false), step(true)), (Step::Refuse, Step::Take));
        assert_eq!(decide(version("1.0.0"), &feed("1.1.1"), Channel::Stable, "1.1.0", false), Step::Take);
    }

    const NOW: i64 = 1_800_000_000;

    #[test]
    fn each_start_asks_but_not_one_after_another() {
        assert!(due(NOW, 0, 0, true));
        assert!(due(NOW, NOW - JUST, NOW - JUST, true));
        assert!(!due(NOW, NOW - JUST + 1, NOW - JUST + 1, true));
        // (Nor when there was no answer: it may have been GitHub that had enough.)
        assert!(!due(NOW, 0, NOW - JUST + 1, true));
    }

    #[test]
    fn while_it_runs_it_asks_every_six_hours() {
        assert!(!due(NOW, NOW - OFTEN + 1, NOW - OFTEN + 1, false));
        assert!(due(NOW, NOW - OFTEN, NOW - OFTEN, false));
    }

    #[test]
    fn with_no_answer_it_waits_a_quarter_of_an_hour() {
        assert!(!due(NOW, 0, NOW - AGAIN + 1, false));
        assert!(due(NOW, 0, NOW - AGAIN, false));
    }

    #[test]
    fn a_time_to_come_does_not_stop_it() {
        assert!([true, false].iter().all(|first| due(NOW, NOW + 100, NOW + 100, *first)));
    }

    #[test]
    fn a_new_version_is_kept_if_it_runs() {
        let ended = |secs, code| Some((Duration::from_secs(secs), code));
        assert!(kept(None) && kept(ended(12, 0)));
        assert!(!kept(ended(1, 0)) && !kept(ended(1, 101)) && !kept(ended(12, 101)));
    }
}
