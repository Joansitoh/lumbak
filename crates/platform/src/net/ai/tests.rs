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
