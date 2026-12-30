use super::*;
use std::cell::RefCell;

/// 2026-11-27, half past two in the world's time.
const NOW: i64 = 1_795_789_800;
const H5: &str = "300";
const W: &str = "10080";
const M: &str = "43800";

/// What `reader` makes of `answer`: each limit by its name, its model or how long it is, and how much.
fn read(reader: Reader, answer: &str) -> Vec<(String, f64)> {
    brief(reader(At::of(answer).unwrap(), NOW))
}

fn brief(got: Got) -> Vec<(String, f64)> {
    let name = |l: &Limit| l.model.clone().or(l.name.map(|n| n.0.into())).unwrap_or_else(|| l.long.unwrap_or(0).to_string());
    got.unwrap().iter().map(|l| (name(l), (l.used * 100.0).round() / 100.0)).collect()
}

fn is(got: Vec<(String, f64)>, want: &[(&str, f64)]) {
    assert_eq!(got, want.iter().map(|(name, much)| (name.to_string(), *much)).collect::<Vec<_>>());
}

fn fails(reader: Reader, answer: &str) -> Option<Fail> {
    reader(At::of(answer).unwrap(), NOW).err()
}

fn base64(text: &str) -> String {
    const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    text.as_bytes().chunks(3).flat_map(|three| {
        let all = three.iter().chain([&0, &0]).take(3).fold(0u32, |all, b| all << 8 | u32::from(*b));
        (0..=three.len()).map(move |n| LETTERS[(all >> (18 - 6 * n) & 63) as usize] as char)
    }).collect()
}

fn token(claims: &str) -> String {
    format!("{}.{}.signature", base64("{}"), base64(claims))
}

fn files(all: &[&str]) -> Vec<Option<String>> {
    all.iter().map(|text| Some(text.to_string())).collect()
}

/// What is asked by the provider with that id, and what it makes of `answers`, given one to each question.
fn asked(id: &str, of: Option<&str>, answers: &[&str]) -> (Vec<String>, Got) {
    let said = RefCell::new(Vec::new());
    let ask = |call: Call| {
        let headers: Vec<String> = call.headers.iter().skip(1).map(|(name, value)| format!("{name}: {value}")).collect();
        said.borrow_mut().push(format!("{} {} | {} | {}", if call.body.is_some() { "POST" } else { "GET" }, call.url, headers.join(", "), call.body.unwrap_or("")));
        let at = said.borrow().len() - 1;
        answers.get(at).map(|a| a.to_string()).ok_or(Fail::Answer(500))
    };
    let got = Ai::of(id).unwrap().ask(&Key { token: "made-up".into(), of: of.map(str::to_string) }, &Net { now: NOW, ask: &ask });
    (said.into_inner(), got)
}

// ---- The sign-ins

#[test]
fn claude_code_says_which_it_is_and_an_old_one_is_not_asked() {
    let of = |said: &str| claude_version(said).map(|(version, asks)| format!("{version} {asks}"));
    assert_eq!([of("2.1.355 (Claude Code)\r\n"), of("2.1.169"), of("3.0.0-beta.1 x")], ["2.1.355 true", "2.1.169 true", "3.0.0 true"].map(|v| Some(v.to_string())));
    assert_eq!([of("2.1.168 (Claude Code)"), of("1.9.999")], ["2.1.168 false", "1.9.999 false"].map(|v| Some(v.to_string())));
    assert_eq!([of(""), of("2.1"), of("claude 2.1.355"), of("2.1.x"), of("2.1.99999999999")], [const { None }; 5]);
}

#[test]
fn claude_code_says_who_is_signed_in() {
    let of = |said: &str| {
        let (account, fail) = claude_status(said);
        (account.name, account.plan, fail)
    };
    let who = |name: &str, plan: &str, fail| (name.to_string(), plan.to_string(), fail);
    assert_eq!(of(r#"{"loggedIn":true,"authMethod":"claude.ai","email":"someone@example.com","subscriptionType":"max","orgName":"x"}"#), who("someone@example.com", "Max", None));
    assert_eq!(of(r#"{"loggedIn":true,"authMethod":"api_key","email":null}"#), who("", "", Some(Fail::Empty)));
    assert_eq!(of(r#"{"loggedIn":false,"authMethod":"none"}"#), who("", "", Some(Fail::SignedOut)));
    for odd in ["", "{}", "[]", "Not logged in", r#"{"loggedIn":"yes"}"#, "{\"loggedIn\":tr"] {
        assert_eq!(of(odd), who("", "", Some(Fail::Unexpected)), "{odd}");
    }
    assert_eq!(of(&format!(r#"{{"loggedIn":true,"authMethod":"claude.ai","email":"{}"}}"#, "x\\n".repeat(500))).0, "x".repeat(40));
}

/// What it says, asked for the usage: its answer with that report, between other lines.
fn report(report: &str) -> String {
    format!("{{\"type\":\"system\",\"subtype\":\"init\"}}\n{{\"type\":\"assistant\",\"message\":{{}}{report}}}\n{{\"type\":\"result\",\"num_turns\":0}}\n")
}

#[test]
fn claudes_limits_are_the_session_the_week_and_the_week_of_what_has_its_own() {
    let said = report(r#","usage_report":{"rate_limits":{"limits":[
            {"kind":"session","group":"session","percent":14,"resets_at":"2026-11-27T15:30:00.123456+00:00","scope":null,"severity":"normal","is_active":true},
            {"kind":"weekly_all","group":"weekly","percent":54,"resets_at":null,"scope":null},
            {"kind":"weekly_scoped","group":"weekly","percent":47.9,"resets_at":"2026-12-06T00:00:00+01:00","scope":{"model":{"display_name":"Haiku"},"surface":null}},
            {"kind":"weekly_scoped","group":"weekly","percent":6,"scope":{"model":null,"surface":{"display_name":"cowork"}}},
            {"kind":"weekly_new_thing","group":"weekly","percent":7,"scope":null},
            {"kind":"yearly","group":"yearly","percent":8},{"kind":"session","group":"session"},1],
            "extra_usage":{"is_enabled":false}}}"#.replace('\n', "").as_str());
    let limits = claude_usage(&said, true).unwrap();
    assert_eq!((limits[0].resets, limits[1].resets, limits[2].resets), (Some(NOW + 3600), None, Some(1_796_511_600)));
    assert_eq!((limits[0].long, limits[2].long), (Some(SESSION), Some(WEEK)));
    is(brief(Ok(limits)), &[(H5, 14.0), (W, 54.0), ("Haiku", 47.9), ("Cowork", 6.0), ("New thing", 7.0)]);
}

#[test]
fn a_claude_code_that_says_no_limits_says_why() {
    let none = |of: &str, plan| claude_usage(&report(of), plan).err();
    assert_eq!([none("", true), none(r#","usage_report":null"#, true)], [Some(Fail::Old); 2]);
    assert_eq!([true, false].map(|plan| none(r#","usage_report":{"rate_limits":null}"#, plan)), [Some(Fail::Unexpected), Some(Fail::Empty)]);
    assert_eq!(none(r#","usage_report":{"rate_limits":{"limits":[]}}"#, true), Some(Fail::Empty));
    for odd in ["", "no", "<html>", "{\"type\":\"result\"}", "{\"type\":\"assistant\",\"usage_rep"] {
        assert_eq!(claude_usage(odd, true).err(), Some(Fail::Unexpected), "{odd}");
    }
    // More than anybody has.
    let one = r#"{"kind":"weekly_scoped","group":"weekly","percent":1,"scope":{"model":{"display_name":"x"}}},"#;
    assert!(claude_usage(&report(&format!(r#","usage_report":{{"rate_limits":{{"limits":[{}1]}}}}"#, one.repeat(50))), true).unwrap().len() < 10);
}

#[test]
fn claudes_desktop_app_says_the_last_it_saw_while_it_is_of_now() {
    let at = |ago: i64| format!(r#"{{"version":2,"samples":[{{"t":{},"org":"x","u":{{"fh":12,"sd":28}}}},{{"t":{},"u":{{"fh":99,"sd":99}}}}]}}"#, (NOW - ago) * 1000, (NOW - ago - 60) * 1000);
    let of = |ago| brief(claude_desktop(&at(ago), NOW));
    is(of(60), &[(H5, 12.0), (W, 28.0)]);
    is(of(5 * HOUR), &[(H5, 0.0), (W, 28.0)]);
    is(of(7 * DAY), &[(H5, 0.0), (W, 0.0)]);
    let fail = |said: &str| claude_desktop(said, NOW).err();
    assert_eq!([fail("{"), fail(r#"{"version":3,"samples":[]}"#), fail(r#"{"version":2,"samples":[]}"#), fail(r#"{"version":2,"samples":[{"t":1}]}"#)], [Some(Fail::Unexpected), Some(Fail::Unexpected), Some(Fail::Empty), Some(Fail::Empty)]);
}

#[test]
fn codex_says_who_in_its_own_tokens() {
    let (who, until) = (token(r#"{"email":"someone@example.com","https://api.openai.com/auth":{"chatgpt_plan_type":"plus"}}"#), token(&format!("{{\"exp\":{}}}", NOW + 60)));
    let keys = files(&[&format!(r#"{{"OPENAI_API_KEY":null,"tokens":{{"id_token":"{who}","access_token":"{until}","account_id":"made-up"}}}}"#)]);
    let (account, key) = codex(&keys, NOW);
    assert_eq!((account.name.as_str(), account.plan.as_str()), ("someone@example.com", "Plus"));
    assert!(key.is_ok_and(|key| key.token == until && key.of.as_deref() == Some("made-up")));
    assert_eq!(codex(&keys, NOW + 60).1.err(), Some(Fail::Expired));
}

#[test]
fn codex_without_a_plan_goes_by_a_key_or_is_signed_out() {
    let out = |keys: &str| codex(&files(&[keys]), NOW).1.err();
    assert_eq!([out("{}"), out(r#"{"OPENAI_API_KEY":null}"#), out(r#"{"OPENAI_API_KEY":"made-up"}"#), out("no")], [Some(Fail::SignedOut), Some(Fail::SignedOut), Some(Fail::Empty), Some(Fail::Unexpected)]);
    // A token that says nothing of itself is tried: the provider will tell.
    assert!(codex(&files(&[r#"{"tokens":{"access_token":"made-up"}}"#]), NOW).1.is_ok());
}

#[test]
fn cursor_is_asked_as_the_user_its_token_names() {
    let own = token(&format!(r#"{{"sub":"auth0|user_1","exp":{}}}"#, NOW + 60));
    let kept = files(&[&format!("\"{own}\""), "someone@example.com", "pro"]);
    let (account, key) = cursor(&kept, NOW);
    assert_eq!((account.name.as_str(), account.plan.as_str()), ("someone@example.com", "Pro"));
    assert!(key.is_ok_and(|key| key.token == own && key.of.as_deref() == Some("user_1")));
    assert_eq!((cursor(&kept, NOW + 60).1.err(), cursor(&[None, None, None], NOW).1.err()), (Some(Fail::Expired), Some(Fail::SignedOut)));
    // What would bring another cookie with it is nobody's name.
    assert_eq!(cursor(&files(&[&token(r#"{"sub":"a; b=c"}"#)]), NOW).1.err(), Some(Fail::SignedOut));
}

#[test]
fn copilots_sign_in_is_in_one_file_or_the_other() {
    let one = r#"{"github.com:Iv1.x":{"user":"someone","oauth_token":"made-up"}}"#;
    for kept in [vec![Some(one.to_string()), None], vec![None, Some(one.to_string())], files(&["{}", one])] {
        let (account, key) = copilot(&kept, NOW);
        assert!(account.name == "someone" && key.is_ok_and(|key| key.token == "made-up"));
    }
    assert_eq!(copilot(&[None, None], NOW).1.err(), Some(Fail::SignedOut));
}

#[test]
fn groks_account_goes_before_its_key() {
    let (account, key) = grok(&files(&[r#"{"api":{"key":"other"},"https://auth.x.ai::made-up":{"key":"made-up","email":"someone@example.com","expires_at":"2027-01-01T00:00:00Z"}}"#]), NOW);
    assert!(account.name == "someone@example.com" && key.is_ok_and(|key| key.token == "made-up"));
}

#[test]
fn a_sign_in_that_is_over_is_known_to_be() {
    assert_eq!(gemini(&files(&[&format!(r#"{{"access_token":"x","expiry_date":{}}}"#, NOW * 1000)]), NOW).1.err(), Some(Fail::Expired));
    assert_eq!(kiro(&files(&[r#"{"accessToken":"x","expiresAt":"2026-11-27T14:29:59.000Z"}"#]), NOW).1.err(), Some(Fail::Expired));
    assert_eq!(kept(&[None], NOW).1.err(), Some(Fail::SignedOut));
}

fn google(token: &str, until: &str) -> String {
    format!(r#"{{"token":{{"access_token":"{token}","token_type":"Bearer","refresh_token":"never-used","expiry":"{until}"}},"auth_method":"consumer","id_token_email":"{token}@example.com"}}"#)
}

#[test]
fn antigravitys_sign_in_is_the_one_that_still_goes() {
    let (over, before, good) = ("2026-11-27T14:30:30Z", "2026-11-27T09:00:00.1234567-04:00", "2026-11-27T16:00:00.1234567+01:00");
    let of = |file: Option<String>, vault: Option<String>| {
        let (account, key) = antigravity(&[file, vault.map(|kept| format!("antigravity {kept}"))], NOW);
        (account.name.replace("@example.com", ""), key.map(|key| key.token))
    };
    let (file, vault) = (|until| Some(google("file", until)), |until| Some(google("vault", until)));
    let goes = |who: &str| (who.to_string(), Ok(who.to_string()));
    assert_eq!([of(file(good), vault(good)), of(file(over), vault(good)), of(file(good), vault(over)), of(None, vault(good))], [goes("file"), goes("vault"), goes("file"), goes("vault")]);
    // Both over: the last that went, whose the numbers are.
    let gone = |who: &str| (who.to_string(), Err(Fail::Expired));
    assert_eq!([of(file(before), vault(over)), of(file(over), vault(before)), of(file(over), None)], [gone("vault"), gone("file"), gone("file")]);
    // One that can't be read doesn't hide the other.
    let broken = || Some("{\"token\":".to_string());
    assert_eq!([of(broken(), vault(good)), of(broken(), vault(over)), of(file(good), broken())], [goes("vault"), gone("vault"), goes("file")]);
    assert_eq!([of(broken(), None).1, of(None, Some("ñ".into())).1, of(Some("{}".into()), None).1, of(None, None).1], [Err(Fail::Unexpected), Err(Fail::Unexpected), Err(Fail::SignedOut), Err(Fail::SignedOut)]);
}

// ---- What each is asked

#[test]
fn most_are_asked_with_the_key_at_one_address() {
    assert_eq!(asked("poe", None, &[]).0, ["GET https://api.poe.com/usage/current_balance | Authorization: Bearer made-up | "]);
    assert_eq!(asked("codex_local", Some("which"), &[]).0, ["GET https://chatgpt.com/backend-api/wham/usage | Authorization: Bearer made-up, ChatGPT-Account-Id: which | "]);
    assert_eq!(asked("cursor", Some("user_1"), &[]).0, ["GET https://cursor.com/api/usage-summary | Cookie: WorkosCursorSessionToken=user_1%3A%3Amade-up | "]);
    assert_eq!(asked("elevenlabs", None, &[]).0, ["GET https://api.elevenlabs.io/v1/user/subscription | xi-api-key: made-up | "]);
}

#[test]
fn the_keys_go_nowhere_but_to_https() {
    for ai in Ai::all().filter(|ai| !["claude_cli", "jetbrains", "windsurf"].contains(&ai.source().id)) {
        let (said, got) = asked(ai.source().id, None, &[]);
        assert!(got == Err(Fail::Answer(500)) && said.len() == 1 && said[0].contains(" https://") && said[0].contains("made-up"), "{}", ai.source().id);
    }
    // Those keep the numbers themselves; and Claude is never asked by us, but by its own program.
    assert_eq!(asked("claude_cli", None, &[]), (Vec::new(), Err(Fail::SignedOut)));
    assert!(asked("windsurf", None, &[]).0.is_empty() && asked("jetbrains", None, &[]).0.is_empty());
}

#[test]
fn a_months_cost_is_asked_from_its_first_day() {
    let days = r#"{"data": [{"results": [{"amount": "120.5"}, {"amount": 10}]}, {"results": []}, {"results": [{"amount": "0.5"}]}]}"#;
    let (said, got) = asked("anthropic_admin", None, &[days]);
    assert_eq!(said, ["GET https://api.anthropic.com/v1/organizations/cost_report?starting_at=2026-11-01T00:00:00Z&ending_at=2026-11-27T14:30:00Z&limit=31 | x-api-key: made-up, anthropic-version: 2023-06-01 | "]);
    is(brief(got), &[("This month", 1.31)]);
    let (said, got) = asked("openai_admin", None, &[r#"{"data": [{"results": [{"amount": {"value": 1.25}}, {"amount": {"value": 2}}]}]}"#]);
    assert_eq!(said, ["GET https://api.openai.com/v1/organization/costs?start_time=1793491200&limit=31 | Authorization: Bearer made-up | "]);
    is(brief(got), &[("This month", 3.25)]);
}

#[test]
fn gemini_is_asked_for_its_project_first() {
    let bucket = |id: &str, left: f64| format!(r#"{{"modelId": "{id}", "remainingFraction": {left}, "resetTime": "2026-12-28T11:23:13Z"}}"#);
    let quota = format!(r#"{{"buckets": [{}, {}, {}]}}"#, bucket("pro", 0.35), bucket("flash", 0.1), bucket("flash-lite", 0.1));
    let (said, got) = asked("gemini", None, &[r#"{"cloudaicompanionProject": {"id": "a\"b"}}"#, &quota]);
    assert_eq!(said[1], r#"POST https://cloudcode-pa.googleapis.com/v1internal:retrieveUserQuota | Content-Type: application/json, Authorization: Bearer made-up | {"project":"a\"b"}"#);
    // Those that share a limit are one.
    is(brief(got), &[("flash", 90.0), ("pro", 65.0)]);
}

#[test]
fn antigravity_is_asked_for_its_project_first() {
    let quota = r#"{"groups": [{"displayName": "Gemini Models", "buckets": [{"window": "5h", "remainingFraction": 0.6}]}]}"#;
    let (said, got) = asked("antigravity", None, &[r#"{"cloudaicompanionProject": "made-up-project"}"#, quota]);
    let headers = "Content-Type: application/json, Authorization: Bearer made-up, User-Agent: antigravity/hub/2.9.1 windows/amd64";
    assert_eq!(said, [
        format!(r#"POST https://cloudcode-pa.googleapis.com/v1internal:loadCodeAssist | {headers} | {{"metadata":{{"ideType":"ANTIGRAVITY","platform":"PLATFORM_UNSPECIFIED","pluginType":"GEMINI"}}}}"#),
        format!(r#"POST https://daily-cloudcode-pa.googleapis.com/v1internal:retrieveUserQuotaSummary | {headers} | {{"project":"made-up-project"}}"#),
    ]);
    is(brief(got), &[("Gemini", 40.0)]);
    // With no project, it is asked without one.
    assert!(asked("antigravity", None, &["{}", quota]).0[1].ends_with(" | {}"));
}

#[test]
fn kiro_is_asked_where_its_account_is() {
    let (said, _) = asked("kiro", Some("arn:aws:codewhisperer:eu-central-1:1:profile/A"), &[]);
    assert_eq!(said, ["POST https://q.eu-central-1.amazonaws.com/ | Authorization: Bearer made-up, Content-Type: application/x-amz-json-1.0, X-Amz-Target: AmazonCodeWhispererService.GetUsageLimits | {\"profileArn\":\"arn:aws:codewhisperer:eu-central-1:1:profile/A\"}"]);
    assert!(asked("kiro", None, &[]).0[0].starts_with("POST https://codewhisperer.us-east-1.amazonaws.com/ "));
}

#[test]
fn deepgrams_first_project_has_the_balance() {
    let (said, got) = asked("deepgram", None, &[r#"{"projects": [{"project_id": "a-1"}]}"#, r#"{"balances": [{"amount": 150.5, "units": "usd"}, {"amount": 10, "units": "hour"}, {"amount": 49.5, "units": "usd"}]}"#]);
    assert_eq!(said[1], "GET https://api.deepgram.com/v1/projects/a-1/balances | Authorization: Token made-up | ");
    is(brief(got), &[("Balance", 200.0)]);
    // What isn't an id doesn't go in an address.
    assert!(asked("deepgram", None, &[r#"{"projects": [{"project_id": "../x"}]}"#]).0.len() == 1);
}

#[test]
fn openrouter_answers_a_key_that_may_not_ask_for_the_credits() {
    let key = r#"{"data": {"limit": 32, "limit_remaining": 20.8, "usage_monthly": 6.15}}"#;
    is(brief(asked("openrouter", None, &[key, r#"{"data": {"total_credits": 75, "total_usage": 28.4}}"#]).1), &[("Key limit", 35.0), ("Balance", 46.6), ("This month", 6.15)]);
    is(brief(asked("openrouter", None, &[key]).1), &[("Key limit", 35.0), ("This month", 6.15)]);
    is(brief(asked("openrouter", None, &[r#"{"data": {"limit": null, "usage_monthly": 1}}"#]).1), &[("This month", 1.0)]);
}

#[test]
fn warps_question_is_well_written() {
    let (said, got) = asked("warp", None, &[r#"{"data": {"user": {"user": {"requestLimitInfo": {"isUnlimited": false, "requestLimit": 900, "requestsUsedSinceLastRefresh": 387, "nextRefreshTime": "2027-01-19T07:45:00Z"}}}}}"#]);
    assert!(Json::of(said[0].rsplit(" | ").next().unwrap()).is_some());
    is(brief(got), &[("Credits", 43.0)]);
}

// ---- What each answers

#[test]
fn an_answer_with_no_limits_is_said_to_have_none() {
    for (id, answer) in [("codex_local", r#"{"rate_limit":null}"#), ("zai", "{}"), ("cline", "[]"), ("kilo", "[]"), ("kiro", r#"{"usageBreakdownList":[]}"#)] {
        assert_eq!(asked(id, None, &[answer]).1, Err(Fail::Empty), "{id}");
    }
    assert_eq!(asked("codex_local", None, &["<html>"]).1, Err(Fail::Unexpected));
}

/// No answer, however odd, is more than a failure.
#[test]
fn an_answer_that_is_another_thing_breaks_nobody() {
    for ai in Ai::all() {
        for odd in ["", "null", "[]", "1", "\"a\"", r#"{"data":[],"usage":1,"limits":{"a":[]},"error":"no"}"#, "[[[]]]"] {
            assert!(asked(ai.source().id, None, &[odd, odd]).1.is_err() || ai.source().id.ends_with("_admin"), "{} {odd}", ai.source().id);
        }
    }
}

#[test]
fn antigravitys_groups_have_their_hours_and_their_week() {
    // As Google said it in December 2026.
    let limits = antigravity_limits(At::of(r#"{"groups": [
            {"displayName": "Gemini Models", "buckets": [{"bucketId": "gemini-weekly", "displayName": "Weekly Limit Remaining", "window": "weekly", "resetTime": "2026-12-28T11:23:13Z", "remainingFraction": 0.25}]},
            {"displayName": "Claude and GPT models", "buckets": [
                {"bucketId": "3p-weekly", "window": "weekly", "remainingFraction": 1},
                {"bucketId": "3p-5h", "window": "5h", "resetTime": "2026-11-27T18:00:00Z"},
                {"bucketId": "off", "window": "5h", "disabled": true, "remainingFraction": 1}]}]}"#).unwrap(), NOW).unwrap();
    assert_eq!(limits.iter().map(|l| l.long).collect::<Vec<_>>(), [Some(WEEK), Some(SESSION), Some(WEEK)]);
    is(brief(Ok(limits)), &[("Gemini", 75.0), ("Claude/GPT", 100.0), ("Claude/GPT", 0.0)]);
}

#[test]
fn antigravitys_command_line_says_the_same_by_other_names() {
    let said = |groups: &str| antigravity_usage(&format!(r#"{{"command": {{"name": "usage", "data": {{"groups": {groups}}}}}}}"#));
    let limits = said(r#"[{"name": "Gemini Models", "buckets": [
            {"id": "gemini-weekly", "name": "Weekly Limit Remaining", "window": "weekly", "remaining_fraction": 0.9, "reset_time": "1970-01-01T00:00:00Z"},
            {"id": "gemini-5h", "window": "5h", "reset_time": "2026-11-27T18:00:00Z"}]}]"#).unwrap();
    assert_eq!(limits.iter().map(|l| (l.long, l.resets.is_some())).collect::<Vec<_>>(), [(Some(SESSION), true), (Some(WEEK), false)]);
    is(brief(Ok(limits)), &[("Gemini", 100.0), ("Gemini", 10.0)]);
    assert_eq!([said("[]"), antigravity_usage("{}"), antigravity_usage("Sign in first")], [Err(Fail::Empty), Err(Fail::Empty), Err(Fail::Unexpected)]);
}

#[test]
fn only_googles_own_page_is_opened_and_only_whole() {
    const PAGE: &str = "https://accounts.google.com/o/oauth2/auth?client_id=made-up&state=a%2Fb";
    let page = |said: &str| antigravity_page(said);
    for said in [format!("See https://example.com/help\n\u{1b}[94m{PAGE}\u{1b}[0m\nCode: "), format!("\u{1b}]8;;{PAGE}\u{1b}\\{PAGE}\u{1b}]8;;\u{1b}\\\r\n"), format!("\u{1b}]8;;x\u{7}{PAGE} ")] {
        assert_eq!(page(&said).as_deref(), Some(PAGE));
    }
    // Still being printed; and what only looks like it.
    assert_eq!(page(PAGE), None);
    for odd in ["https://accounts.google.com.evil.example/a", "https://accounts.google.com@evil.example/a", r"https://accounts.google.com\@evil.example/a", "https://accounts.google.com:8080/a", "https://me@accounts.google.com/a", "http://accounts.google.com/a", "https://ACCOUNTS.evil.example/a", "https://evil.example/https:/accounts.google.com/a"] {
        assert_eq!(page(&format!("{odd}\n")), None, "{odd}");
    }
}

#[test]
fn antigravitys_zeros_are_left_out_or_mean_not_begun() {
    let of = |bucket: &str| antigravity_limits(At::of(&format!(r#"{{"groups": [{{"displayName": "Gemini Models", "buckets": [{bucket}]}}]}}"#)).unwrap(), NOW);
    let begun = of(r#"{"window": "weekly", "remainingFraction": 1, "resetTime": "1970-01-01T00:00:00Z"}"#).unwrap();
    assert_eq!((begun[0].used, begun[0].resets), (0.0, None));
    is(brief(of(r#"{"window": "5h", "remaining": {"case": "remainingFraction", "value": 0.62}}"#)), &[("Gemini", 38.0)]);
    is(brief(of(r#"{"window": "monthly", "displayName": "Images", "remainingFraction": 0.5}"#)), &[("Gemini Images", 50.0)]);
    // With neither how much nor an end, nothing is known of it.
    for none in [r#"{"window": "5h"}"#, r#"{"window": "5h", "resetTime": "1970-01-01T00:00:00Z"}"#, r#"{"window": "5h", "remainingFraction": "much"}"#, r#"{"window": "5h", "disabled": true, "remainingFraction": 1}"#, "7", ""] {
        assert_eq!(of(none), Err(Fail::Empty), "{none}");
    }
}

#[test]
fn codexs_limits_say_how_long_they_are() {
    let limits = codex_limits(At::of(r#"{"rate_limit": {
            "primary_window": {"used_percent": 0, "limit_window_seconds": 18000, "reset_after_seconds": 18000, "reset_at": 1795800000},
            "secondary_window": {"used_percent": 130, "limit_window_seconds": 604800, "reset_after_seconds": 100}}}"#).unwrap(), NOW).unwrap();
    assert_eq!((limits[0].resets, limits[1].resets), (Some(1_795_800_000), Some(NOW + 100)));
    is(brief(Ok(limits)), &[(H5, 0.0), (W, 100.0)]);
}

#[test]
fn the_programs_answers_are_read() {
    is(read(cursor_limits, r#"{"billingCycleEnd": "2027-01-14T10:40:00.000Z", "individualUsage": {"plan": {"used": 693, "limit": 2100, "autoPercentUsed": 7.25}}}"#), &[("Plan", 33.0), ("Auto", 7.25)]);
    is(read(copilot_limits, r#"{"quota_reset_date": "2027-01-01", "quota_snapshots": {"chat": {"percent_remaining": 100.0, "unlimited": true}, "premium_interactions": {"percent_remaining": 58.5, "unlimited": false}}}"#), &[("Premium", 41.5)]);
    let grok = |end: &str| read(grok_limits, &format!(r#"{{"config": {{"creditUsagePercent": 37, "currentPeriod": {{"start": "2026-12-01T00:00:00Z", "end": "{end}"}}, "prepaidBalance": {{"val": 815}}}}}}"#));
    is(grok("2026-12-08T00:00:00Z"), &[(W, 37.0), ("Balance", 8.15)]);
    is(grok("2027-01-01T00:00:00Z"), &[(M, 37.0), ("Balance", 8.15)]);
    is(read(windsurf, r#"{"quotaUsage": {"dailyRemainingPercent": 68, "weeklyRemainingPercent": 45, "dailyResetAtUnix": 1797638729}}"#), &[("1440", 32.0), (W, 55.0)]);
    is(read(windsurf, r#"{"usage": {"messages": 350, "usedMessages": 63}}"#), &[("Messages", 18.0)]);
    is(read(zed_limits, r#"{"plan": {"usage": {"edit_predictions": {"used": 630, "limit": {"limited": 1800}}}}}"#), &[("Edits", 35.0)]);
    assert_eq!(fails(zed_limits, r#"{"plan": {"usage": {"edit_predictions": {"used": 630, "limit": "unlimited"}}}}"#), Some(Fail::Empty));
    is(read(kiro_limits, r#"{"nextDateReset": 1.7671392e9, "usageBreakdownList": [{"resourceType": "VIBE"}, {"resourceType": "CREDIT", "usageLimitWithPrecision": 1000.0, "currentUsageWithPrecision": 125.5}]}"#), &[("Credits", 12.55)]);
}

#[test]
fn jetbrains_json_is_inside_xml() {
    let xml = r#"<component name="AIAssistantQuotaManager2">
          <option name="nextRefill" value="{&#10;  &quot;next&quot;: &quot;2027-02-11T08:15:00Z&quot;&#10;}" />
          <option name="quotaInfo" value="{&#10;  &quot;current&quot;: &quot;137.4&quot;,&#10;  &quot;maximum&quot;: &quot;600&quot;&#10;}" />
        </component>"#;
    assert!(jetbrains(xml).unwrap()[0].resets.is_some());
    is(brief(jetbrains(xml)), &[("Credits", 22.9)]);
    assert_eq!(jetbrains("<component/>"), Err(Fail::Unexpected));
}

#[test]
fn the_plans_windows_are_read() {
    is(read(opencode, r#"{"usage": {"rolling": {"usagePercent": 0.7, "resetInSec": 90}, "weekly": {"usagePercent": 46}, "monthly": {"used": 9, "limit": 25}}}"#), &[(H5, 0.7), (W, 46.0), (M, 36.0)]);
    assert_eq!(opencode(At::of(r#"{"usage": {"rolling": {"percent": 1, "resetInSec": 90}}}"#).unwrap(), NOW).unwrap()[0].resets, Some(NOW + 90));
    is(read(kimi, r#"{"usages": {"limit_5h": {"used_ratio": 0.18, "reset_time": "2026-12-23T10:00:00Z"}, "limit_7d": {"used_ratio": 0.64}}}"#), &[(H5, 18.0), (W, 64.0)]);
    is(read(kimi, r#"{"usage": {"limit": "100", "remaining": "70"}, "limits": [{"window": {"duration": 300}, "detail": {"limit": "40", "used": "14"}}]}"#), &[(H5, 35.0), (W, 30.0)]);
    is(read(factory, r#"{"limits": {"standard": {"fiveHour": {"usedPercent": 12.5, "secondsRemaining": 60}, "weekly": {"usedPercent": 34, "windowEnd": "2026-12-28T00:00:00Z"}}}}"#), &[(H5, 12.5), (W, 34.0)]);
    is(read(cline, r#"{"data": {"limits": [{"type": "weekly", "percentUsed": 26, "resetsAt": "2026-12-28T00:00:00Z"}, {"type": "five_hour", "percentUsed": 5}]}}"#), &[(H5, 5.0), (W, 26.0)]);
    is(read(chutes, r#"{"monthly": {"used": 336, "limit": 800, "resets_at": "2027-01-09T06:30:00Z"}, "rolling_window": {"requests": 27, "limit": 90}}"#), &[("240", 30.0), (M, 42.0)]);
    is(read(zenmux, r#"{"data": {"quota_5_hour": {"usage_percentage": 0.085, "resets_at": "2026-12-23T10:00:00Z"}, "quota_7_day": {"usage_percentage": 0.4}}}"#), &[(H5, 8.5), (W, 40.0)]);
    is(read(synthetic, r#"{"rollingFiveHourLimit": {"percentRemaining": 0.62}, "weeklyTokenLimit": {"percentRemaining": 91}, "search": {"hourly": {"limit": 160, "requests": 12}}}"#), &[(H5, 38.0), (W, 9.0), ("Searches", 7.5)]);
}

#[test]
fn zais_windows_go_the_shortest_first() {
    is(read(zai, r#"{"success": true, "code": 200, "data": {"limits": [
            {"type": "TIME_LIMIT", "unit": 5, "number": 1, "percentage": 3},
            {"type": "TOKENS_LIMIT", "unit": 6, "number": 1, "percentage": 23, "nextResetTime": 1797638729000},
            {"type": "TOKENS_LIMIT", "unit": 3, "number": 5, "percentage": 44}]}}"#), &[(H5, 44.0), (W, 23.0), ("Web tools", 3.0)]);
}

#[test]
fn a_key_turned_down_in_a_good_answer_is_turned_down() {
    assert_eq!(fails(zai, r#"{"success": false, "code": 1001}"#), Some(Fail::Rejected));
    assert_eq!(fails(minimax, r#"{"base_resp": {"status_code": 1004}}"#), Some(Fail::Rejected));
}

#[test]
fn minimaxs_count_of_use_is_what_is_left() {
    is(read(minimax, r#"{"base_resp": {"status_code": 0}, "model_remains": [
            {"model_name": "a", "current_interval_total_count": 640, "current_interval_usage_count": 416, "end_time": 1797638729000, "current_weekly_remaining_percent": 71},
            {"model_name": "b", "current_interval_total_count": 75, "current_interval_usage_count": 75}]}"#), &[(H5, 35.0), (W, 29.0)]);
}

#[test]
fn the_plans_credits_are_read() {
    is(brief(amp_limits("Amp Sample Tier: agent usage $7 of $8 remaining, orb usage 36h of 48h remaining\nIndividual credits: $2,304.60 remaining")), &[("Agent", 12.5), ("Orbs", 25.0), ("Balance", 2304.6)]);
    is(read(kilo, r#"[{"result": {"data": {"creditBlocks": [], "totalBalance_mUsd": 43250000}}},
            {"result": {"data": {"json": {"subscription": {"currentPeriodUsageUsd": 3.3, "currentPeriodBaseCreditsUsd": 11.0, "currentPeriodBonusCreditsUsd": 4.0, "nextBillingAt": "2027-01-17T09:20:00.000Z"}}}}}]"#), &[(M, 22.0), ("Balance", 43.25)]);
    is(read(commandcode, r#"{"credits": {"monthlyCredits": 17.35}, "windowLimits": {"fiveHour": {"used": 3, "cap": 8, "resetAt": 0}}}"#), &[(H5, 37.5), ("Credits", 17.35)]);
    is(read(devpass, r#"{"data": {"devPlan": "pro", "devPlanCreditsUsed": "25.5", "devPlanCreditsLimit": "100", "devPlanPremiumCreditsUsed": "1", "devPlanPremiumWeeklyLimit": "10"}}"#), &[(M, 25.5), (W, 10.0)]);
    is(read(devpass, r#"{"data": {"devPlan": "none", "usage": "3.2"}}"#), &[("Spent", 3.2)]);
    is(read(neuralwatt, r#"{"balance": {"credits_remaining_usd": 23.4}, "subscription": {"kwh_included": 16, "kwh_used": 6}}"#), &[("Energy", 37.5), ("Balance", 23.4)]);
}

#[test]
fn the_apis_answers_are_read() {
    let limits = deepseek(At::of(r#"{"balance_infos": [{"currency": "CNY", "total_balance": "0.00"}, {"currency": "USD", "total_balance": "7.35"}]}"#).unwrap(), NOW).unwrap();
    assert!(limits.len() == 1 && limits[0].unit == Some(Unit::Usd) && limits[0].used == 7.35);
    is(read(huggingface_limits, r#"{"usage": {"inferenceProviders": {"usedNanoUsd": 90000000, "includedNanoUsd": 750000000}}}"#), &[("Included", 12.0), ("This month", 0.09)]);
    is(read(vercel, r#"{"balance": "61.15", "total_used": "8.85"}"#), &[("Balance", 61.15)]);
    is(read(vercel, r#"{"balance": "0", "token_pass": {"window": {"limit": "80", "used": "52"}}}"#), &[("Plan", 65.0), ("Balance", 0.0)]);
    is(read(deepinfra, r#"{"stripe_balance": -20.0, "recent": 5.0, "limit": 50}"#), &[("Limit", 10.0), ("Balance", 15.0)]);
    is(read(venice, r#"{"balances": {"diem": 7.5, "usd": 18.4}, "diemEpochAllocation": 10}"#), &[("DIEM", 25.0), ("Balance", 18.4)]);
    is(read(tavily, r#"{"key": {"usage": 5, "limit": 50}, "account": {"plan_usage": 250, "plan_limit": 1000}}"#), &[("Credits", 25.0)]);
    is(read(tavily, r#"{"key": {"usage": 5, "limit": 50}, "account": {"plan_limit": null}}"#), &[("Credits", 10.0)]);
    is(brief(asked("elevenlabs", None, &[r#"{"character_count": 250, "character_limit": 1000}"#]).1), &[("Characters", 25.0)]);
    is(brief(asked("fal", None, &[r#"{"credits": {"current_balance": 3.5}}"#]).1), &[("Balance", 3.5)]);
    is(brief(asked("moonshot_cn", None, &[r#"{"data": {"available_balance": 49.5}}"#]).1), &[("Balance", 49.5)]);
    is(brief(asked("atlascloud", None, &[r#"{"available": {"value": "4"}}"#]).1), &[("Balance", 4.0)]);
    is(brief(asked("linkup", None, &[r#"{"balance": 5}"#]).1), &[("Balance", 5.0)]);
    is(brief(asked("poe", None, &[r#"{"current_point_balance": 290000}"#]).1), &[("Points", 290000.0)]);
}

#[test]
fn a_moment_is_read_however_it_is_written() {
    let read = |json: &str| moment(Json::of(json).unwrap());
    assert_eq!([read("\"1970-01-01T00:00:00Z\""), read("\"2026-11-27T15:30:00.123456+01:00\""), read("\"2026-11-27T09:00:00-05:30\"")], [Some(0), Some(NOW), Some(NOW)]);
    assert_eq!([read("1795789800"), read("1795789800000"), read("\"1795789800000\""), read("\"1970-01-02\"")], [Some(NOW), Some(NOW), Some(NOW), Some(DAY)]);
    assert_eq!([read("0"), read("null"), read("\"soon\""), read("\"2026-13-01T00:00:00Z\"")], [None; 4]);
    assert_eq!([written(NOW), written(month_start(NOW))], ["2026-11-27T14:30:00Z", "2026-11-01T00:00:00Z"]);
}
