//! Asking the providers of AI how much is used: by the sign-in a program of theirs keeps on this PC, or by the key the
//! user gave. Which there are, where each keeps its sign-in and how it is asked is `lumbak_core::ai`'s table; here are the
//! files, the vault and the network.
//!
//! **Read only.** The sign-ins are other programs' and open the user's accounts: they are read, and never written, moved nor
//! renewed. What is read goes to the provider's own address for this and nowhere else, neither to a log: what fails is
//! said by its kind (`Fail`), with nothing of what was read. No program is run to ask, but Claude's (`crate::claude`) and, for the
//! accounts that are signed in to from here, Antigravity's (`crate::antigravity`).
//!
//! Everything here blocks: on a thread of its own.
use crate::claude::{Ended, Program, Stop};
use crate::{antigravity, claude, http, vault, vscdb};
use lumbak_core::ai::{self, Account, Ai, Call, Fail, Key, Net, Place, Sign, Usage};
use lumbak_core::json::Json;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{fs, io};

/// The answers are some hundreds of bytes.
const ANSWER: usize = 1 << 20;
const WITHIN: Duration = Duration::from_secs(20);
/// And the files, some thousands.
const FILE: u64 = 8 << 20;

/// The PC, as far as this looks at it. (The tests have one of their own.)
struct Pc<'a> {
    variable: &'a dyn Fn(&str) -> Option<OsString>,
    vault: &'a dyn Fn(&str) -> Option<(String, String)>,
}

const THIS: Pc = Pc { variable: &|name| std::env::var_os(name), vault: &vault::read };

impl Pc<'_> {
    fn folder(&self, variable: &str, or: &str) -> PathBuf {
        let of = |name: &str| (self.variable)(name).filter(|folder| !folder.is_empty()).map(PathBuf::from);
        of(variable).unwrap_or_else(|| of("USERPROFILE").unwrap_or_default().join(or))
    }

    /// What is kept there. None: nothing is, or not where it is looked for. Err: it can't be read now.
    fn read(&self, place: &Place) -> Result<Option<String>, Fail> {
        let roaming = || self.folder("APPDATA", "AppData/Roaming");
        match *place {
            Place::File(variable, or, file) => read(&self.folder(variable, or).join(file)),
            Place::Vscode(app, key) => Ok(vscdb::get(&roaming().join(app).join("User/globalStorage/state.vscdb"), key)),
            Place::Vault(name) => Ok((self.vault)(name).map(|(user, secret)| format!("{user} {secret}"))),
            Place::Newest(folders, file) => {
                let all = folders.iter().flat_map(|of| fs::read_dir(roaming().join(of))).flatten().flatten().map(|folder| folder.path().join(file));
                let newest = all.filter_map(|file| Some((file.metadata().ok()?.modified().ok()?, file))).max();
                newest.map_or(Ok(None), |(_, file)| read(&file))
            }
        }
    }

    /// Whose the sign-in is, and what the provider is asked with.
    fn sign_in(&self, ai: Ai, now: i64) -> (Account, Result<Key, Fail>) {
        match &ai.source().sign {
            Sign::App { places, read, .. } => match places.iter().map(|place| self.read(place)).collect::<Result<Vec<_>, _>>() {
                Ok(files) => read(&files, now),
                Err(fail) => (Account::default(), Err(fail)),
            },
            Sign::Key { kept, .. } => match self.key(ai, kept) {
                Some(token) => (Account { name: ai::tail(&token), plan: String::new() }, Ok(Key { token, of: None })),
                None => (Account::default(), Err(Fail::SignedOut)),
            },
        }
    }

    /// The key the user gave, or else the one a program of the provider's keeps.
    fn key(&self, ai: Ai, kept: &Option<(Place, [&str; 2])>) -> Option<String> {
        let own = (self.vault)(&vault::ours(&ai.id())).map(|c| c.1);
        own.or_else(|| {
            // (There is one there: it is the first account's.)
            let (place, path) = kept.as_ref().filter(|_| ai.number() == 1)?;
            Json::of(&self.read(place).ok()??)?.at(path)?.text()
        }).filter(|key| ai::pasted(key).is_some())
    }

    fn ask(&self, ai: Ai, net: &Net) -> Usage {
        let (account, key) = self.sign_in(ai, net.now);
        match key.and_then(|key| ai.ask(&key, net)) {
            Ok(limits) => Usage { account, limits, fail: None },
            Err(fail) => Usage::failed(account, fail),
        }
    }
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs() as i64)
}

/// Where lumbak keeps the sign-ins that are made from here: before anything else, once.
pub fn keeps_in(data: &Path) {
    claude::keeps_in(data);
    antigravity::keeps_in(data);
}

/// The program that is run for that provider's accounts, on this PC.
pub fn program(ai: Ai) -> Program {
    match ai.is_claude() {
        true => claude::program(),
        // (It isn't asked which it is: for that alone it isn't run.)
        false if antigravity::there() => Program::Ready(String::new()),
        false => Program::Missing,
    }
}

/// Sign in to that account of lumbak's in the user's browser. `opened`: its page gives a code, which is waited for ([`Stop::give`]).
pub fn sign_in(ai: Ai, stop: &Stop, opened: &dyn Fn()) -> Result<Account, Ended> {
    match ai.is_claude() {
        true => claude::sign_in(ai.number(), stop),
        // (Whose it is only the program knows.)
        false => antigravity::sign_in(ai.number(), stop, opened).map(|()| Account::default()),
    }
}

/// That account of lumbak's is signed out, and its folder is gone. False if something of it is left.
pub fn sign_out(ai: Ai) -> bool {
    if ai.is_claude() { claude::sign_out(ai.number()) } else { antigravity::sign_out(ai.number()) }
}

/// Which of the user's accounts Lumbi goes by, where it can only be one of lumbak's.
pub fn lumbis(chosen: &[Ai]) {
    antigravity::lumbis(chosen.iter().find(|ai| ai.ours() && !ai.is_claude()).map(|ai| ai.number()));
}

/// Whose the sign-in on this PC is, or why there is none to ask with. Nobody is asked.
pub fn signed(ai: Ai) -> (Account, Option<Fail>) {
    if ai.is_claude() {
        return claude::signed(ai.number());
    }
    if ai.ours() {
        return (Account::default(), antigravity::signed(ai.number()));
    }
    let (account, key) = THIS.sign_in(ai, now());
    (account, key.err())
}

/// Ask how much of that is used: the PC, and the provider if there is something to ask it with.
pub fn ask(ai: Ai) -> Usage {
    if ai.is_claude() {
        return claude::ask(ai.number());
    }
    if ai.ours() {
        return antigravity::ask(ai.number());
    }
    THIS.ask(ai, &Net { now: now(), ask: &|call: Call| answered(http::ask(call.url, call.headers, call.body, ANSWER, WITHIN)) })
}

/// A file of another program's, whole.
fn read(file: &Path) -> Result<Option<String>, Fail> {
    match fs::metadata(file).and_then(|of| if of.len() > FILE { Err(io::ErrorKind::FileTooLarge.into()) } else { fs::read_to_string(file) }) {
        Ok(text) => Ok(Some(text)),
        Err(e) if matches!(e.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => Ok(None),
        Err(_) => Err(Fail::Unexpected),
    }
}

fn answered(came: Result<Vec<u8>, http::Fail>) -> Result<String, Fail> {
    let body = came.map_err(|fail| match fail {
        http::Fail::Answer(401 | 403) => Fail::Rejected,
        http::Fail::Answer(429) => Fail::Busy,
        http::Fail::Answer(status) => Fail::Answer(status),
        http::Fail::Unreachable => Fail::Offline,
        http::Fail::Wrong | http::Fail::TooBig => Fail::Unexpected,
    })?;
    String::from_utf8(body).map_err(|_| Fail::Unexpected)
}

/// (All made up, in folders of the tests' own. None asks anything of the network, nor looks at the user's files or vault.)
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    const NOW: i64 = 1_795_789_800;
    const LIMITS: &str = r#"{"config":{"creditUsagePercent":14.0}}"#;

    /// A user's folder that goes with the test, and what their vault has.
    struct Temp(PathBuf, Vec<(&'static str, &'static str, &'static str)>);

    impl Temp {
        fn new(name: &str) -> Temp {
            let user = std::env::temp_dir().join(format!("lumbak2-ai-{}-{name}", std::process::id()));
            _ = fs::remove_dir_all(&user);
            fs::create_dir_all(&user).unwrap();
            Temp(user, Vec::new())
        }

        fn with(self, file: &str, text: &str) -> Temp {
            let file = self.0.join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
            self
        }

        fn keeping(mut self, name: &'static str, user: &'static str, secret: &'static str) -> Temp {
            self.1.push((name, user, secret));
            self
        }

        /// The provider with that id is asked, and `came` is each answer. What was asked, and what is told.
        fn ask(&self, id: &str, now: i64, came: &[Result<&str, http::Fail>]) -> (Vec<String>, Usage) {
            let asked = RefCell::new(Vec::new());
            let net = |call: Call| {
                let key = call.headers.iter().find(|h| h.0 == "Authorization").map_or("", |h| h.1);
                asked.borrow_mut().push(format!("{} {key}", call.url));
                answered(came[asked.borrow().len() - 1].map(|text| text.into()))
            };
            let variable = |name: &str| (name == "USERPROFILE").then(|| self.0.clone().into_os_string());
            let vault = |name: &str| self.1.iter().find(|c| c.0 == name).map(|c| (c.1.to_string(), c.2.to_string()));
            let usage = Pc { variable: &variable, vault: &vault }.ask(Ai::of(id).unwrap(), &Net { now, ask: &net });
            (asked.into_inner(), usage)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            _ = fs::remove_dir_all(&self.0);
        }
    }

    fn signed(name: &str, until: i64) -> Temp {
        Temp::new(name).with(".grok/auth.json", &format!(r#"{{"https://auth.x.ai::x":{{"key":"made-up","email":"someone@example.com","expires_at":{until}}}}}"#))
    }

    #[test]
    fn a_program_is_asked_for_by_the_sign_in_it_keeps() {
        let (asked, usage) = signed("asked", NOW + 60).ask("grok", NOW, &[Ok(LIMITS)]);
        assert_eq!(asked, ["https://cli-chat-proxy.grok.com/v1/billing?format=credits Bearer made-up"]);
        assert!(usage.fail.is_none() && usage.limits.len() == 1 && usage.account.name == "someone@example.com");
    }

    #[test]
    fn a_folder_the_user_chose_goes_before_the_usual_one() {
        let temp = Temp::new("chosen").with("elsewhere/a", "1").with(".codex/a", "2");
        let place = Place::File("CODEX_HOME", ".codex", "a");
        let read = |chosen: bool| {
            let variable = |name: &str| match name {
                "USERPROFILE" => Some(temp.0.clone().into_os_string()),
                _ => chosen.then(|| temp.0.join("elsewhere").into_os_string()),
            };
            Pc { variable: &variable, vault: &|_| None }.read(&place)
        };
        assert_eq!((read(true), read(false)), (Ok(Some("1".into())), Ok(Some("2".into()))));
    }

    #[test]
    fn a_sign_in_that_is_over_is_not_sent_nor_touched() {
        let temp = signed("over", NOW);
        let file = temp.0.join(".grok/auth.json");
        let before = fs::read(&file).unwrap();
        let (asked, usage) = temp.ask("grok", NOW, &[]);
        assert!(asked.is_empty() && usage.fail == Some(Fail::Expired) && usage.account.name == "someone@example.com");
        assert!(fs::read(&file).unwrap() == before && fs::read_dir(temp.0.join(".grok")).unwrap().count() == 1);
    }

    #[test]
    fn with_nothing_kept_nobody_is_signed_in_and_nothing_is_asked() {
        let temp = Temp::new("none");
        for ai in Ai::all() {
            let (asked, usage) = temp.ask(ai.source().id, NOW, &[]);
            assert!(asked.is_empty() && usage.fail == Some(Fail::SignedOut), "{}", ai.source().id);
        }
    }

    #[test]
    fn a_key_is_told_by_its_end_and_goes_before_the_one_a_program_keeps() {
        let kept = r#"{"opencode-go":{"type":"api","key":"made-up-by-its-program"}}"#;
        let temp = Temp::new("key").with(".local/share/opencode/auth.json", kept);
        let answer = Ok(r#"{"usage":{"weekly":{"usagePercent":46}}}"#);
        let (asked, usage) = temp.ask("opencode_go", NOW, &[answer]);
        assert!(asked == ["https://opencode.ai/zen/go/v1/usage Bearer made-up-by-its-program"] && usage.account.name == "…gram" && usage.fail.is_none());
        let temp = temp.keeping("lumbak:opencode_go", "", "made-up-by-the-user");
        assert_eq!(temp.ask("opencode_go", NOW, &[answer]).0, ["https://opencode.ai/zen/go/v1/usage Bearer made-up-by-the-user"]);
        // Another account has its own, and never the program's nor the first's.
        let (asked, other) = temp.ask("opencode_go:2", NOW, &[]);
        assert!(asked.is_empty() && other.fail == Some(Fail::SignedOut));
        assert_eq!(temp.keeping("lumbak:opencode_go:2", "", "made-up-for-another").ask("opencode_go:2", NOW, &[answer]).0, ["https://opencode.ai/zen/go/v1/usage Bearer made-up-for-another"]);
    }

    #[test]
    fn zeds_sign_in_is_in_the_vault() {
        let (asked, usage) = Temp::new("zed").keeping("zed:url=https://zed.dev", "7", "made-up").ask("zed", NOW, &[Err(http::Fail::Answer(403))]);
        assert!(asked == ["https://cloud.zed.dev/client/users/me 7 made-up"] && usage.fail == Some(Fail::Rejected));
    }

    #[test]
    fn antigravitys_is_in_its_file_or_in_the_vault_and_only_one_that_lasts_is_sent() {
        const FILE: &str = ".gemini/antigravity-cli/antigravity-oauth-token";
        const OVER: &str = r#"{"token":{"access_token":"old","expiry":"2026-11-27T14:00:00Z"},"id_token_email":"someone@example.com"}"#;
        const GOOD: &str = r#"{"token":{"access_token":"made-up","expiry":"2026-11-27T15:00:00Z"},"id_token_email":"someone@example.com"}"#;
        let answers = [Ok("{}"), Ok(r#"{"groups":[{"displayName":"Gemini Models","buckets":[{"window":"5h","remainingFraction":0.6}]}]}"#)];
        let temp = Temp::new("antigravity").with(FILE, OVER);
        let (asked, over) = temp.ask("antigravity", NOW, &[]);
        assert!(asked.is_empty() && over.fail == Some(Fail::Expired) && fs::read_to_string(temp.0.join(FILE)).unwrap() == OVER);
        let temp = temp.keeping("gemini:antigravity", "antigravity", GOOD);
        let (asked, usage) = temp.ask("antigravity", NOW, &answers);
        assert_eq!(asked, ["https://cloudcode-pa.googleapis.com/v1internal:loadCodeAssist Bearer made-up", "https://daily-cloudcode-pa.googleapis.com/v1internal:retrieveUserQuotaSummary Bearer made-up"]);
        assert!(usage.fail.is_none() && usage.limits[0].used == 40.0 && usage.account.name == "someone@example.com");
        // An hour later that is over too: its numbers stay, until Antigravity renews it.
        let later = temp.ask("antigravity", NOW + 3600, &[]).1.after(Some(usage.clone())).unwrap();
        assert!(later.fail == Some(Fail::Expired) && later.limits == usage.limits);
        let renewed = temp.with(FILE, &GOOD.replace("15:00", "16:00")).ask("antigravity", NOW + 3600, &answers);
        assert!(renewed.0.len() == 2 && renewed.1.fail.is_none());
    }

    #[test]
    fn the_newest_of_jetbrains_programs_tells_and_nobody_is_asked() {
        let quota = |used: u32| format!(r#"<option name="quotaInfo" value="{{&quot;current&quot;: &quot;{used}&quot;, &quot;maximum&quot;: &quot;100&quot;}}" />"#);
        let temp = Temp::new("newest").with("AppData/Roaming/JetBrains/Old/options/AIAssistantQuotaManager2.xml", &quota(1)).with("AppData/Roaming/JetBrains/Empty/a", "");
        fs::File::options().write(true).open(temp.0.join("AppData/Roaming/JetBrains/Old/options/AIAssistantQuotaManager2.xml")).unwrap().set_modified(UNIX_EPOCH).unwrap();
        let temp = temp.with("AppData/Roaming/Google/New/options/AIAssistantQuotaManager2.xml", &quota(2));
        let (asked, usage) = temp.ask("jetbrains", NOW, &[]);
        assert!(asked.is_empty() && usage.limits[0].used == 2.0);
    }

    #[test]
    fn what_goes_wrong_is_said_by_its_kind() {
        let temp = signed("wrong", NOW + 60);
        let fail = |came: Result<&str, http::Fail>| temp.ask("grok", NOW, &[came]).1.fail;
        assert_eq!([fail(Err(http::Fail::Answer(401))), fail(Err(http::Fail::Answer(429))), fail(Err(http::Fail::Answer(302)))], [Some(Fail::Rejected), Some(Fail::Busy), Some(Fail::Answer(302))]);
        assert_eq!([fail(Err(http::Fail::Unreachable)), fail(Ok("<html>")), fail(Ok("{}"))], [Some(Fail::Offline), Some(Fail::Unexpected), Some(Fail::Empty)]);
    }
}
