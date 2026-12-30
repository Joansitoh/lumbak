//! What each program's sign-in and each provider's answer say. The cases, and where each is asked, are v1's.
//!
//! What a provider asks for is one function for the ones that are asked in their own way (`ask_`), and one that reads the
//! answer for all of them. An answer comes from outside: what isn't there, or is another thing, is nothing.
use crate::line_up::LineUp;
use super::*;
use crate::json::Json;
use crate::month;
use crate::store::quote;

/// What reads an answer that came at that moment.
pub type Reader = fn(At, i64) -> Got;

/// A place in an answer, that may not be there.
#[derive(Clone, Copy)]
pub struct At<'a>(Option<Json<'a>>);

impl<'a> At<'a> {
    pub fn of(text: &'a str) -> Result<At<'a>, Fail> {
        Json::of(text).map(|json| At(Some(json))).ok_or(Fail::Unexpected)
    }

    fn get(self, name: &str) -> At<'a> {
        At(self.0.and_then(|json| json.get(name)))
    }

    fn at(self, path: &[&str]) -> At<'a> {
        At(self.0.and_then(|json| json.at(path)))
    }

    /// The first of these that is there.
    fn any(self, names: &[&str]) -> At<'a> {
        names.iter().map(|name| self.get(name)).find(|at| at.there()).unwrap_or(At(None))
    }

    fn there(self) -> bool {
        self.0.is_some_and(|json| !json.is_null())
    }

    fn items(self) -> impl Iterator<Item = At<'a>> {
        self.0.into_iter().flat_map(Json::items).map(|json| At(Some(json)))
    }

    fn text(self) -> Option<String> {
        self.0?.text().filter(|t| !t.is_empty())
    }

    fn is(self, text: &str) -> bool {
        self.text().is_some_and(|t| t == text)
    }

    /// (`true` or `false`, and nothing of the kind.)
    fn says(self, yes: bool) -> bool {
        self.0.and_then(Json::flag) == Some(yes)
    }

    /// Many write their numbers as text.
    fn number(self) -> Option<f64> {
        let json = self.0?;
        json.number().or_else(|| json.text()?.trim().parse().ok().filter(|n: &f64| n.is_finite()))
    }

    fn moment(self) -> Option<i64> {
        self.0.and_then(moment)
    }
}

// ---- The limits there are

const FIVE_HOURS: u32 = SESSION;
/// Thirty days and ten hours: a twelfth of a year.
const HOURS_4: u32 = 4 * 60;
const HOURS_24: u32 = 24 * 60;

type Window = Option<(f64, Option<i64>)>;

/// A window as long as that, if it was said.
fn window(long: u32, of: Window) -> Option<Limit> {
    of.map(|(used, resets)| Limit::new(long, used, resets))
}

/// One that isn't told by how long it is.
fn named(name: Name, long: Option<u32>, of: Window) -> Option<Limit> {
    of.map(|(used, resets)| Limit { long, name: Some(name), ..Limit::new(0, used, resets) })
}

fn sum(name: Name, much: Option<f64>, unit: Unit) -> Option<Limit> {
    much.map(|much| Limit { long: None, name: Some(name), model: None, used: much, unit: Some(unit), resets: None })
}

/// Money left.
fn balance(much: Option<f64>, unit: Unit) -> Option<Limit> {
    sum(("Balance", "Saldo"), much, unit)
}

/// Money spent since the month began.
fn spent(much: Option<f64>) -> Option<Limit> {
    sum(("This month", "Este mes"), much, Unit::Usd)
}

/// `used` of `of`, in 100. None without a limit.
fn share(used: Option<f64>, of: Option<f64>) -> Option<f64> {
    let of = of.filter(|of| *of > 0.0)?;
    Some(used? / of * 100.0)
}

const CREDITS: Name = ("Credits", "Créditos");
const PLAN: Name = ("Plan", "Plan");

/// Those that were said, or that there are none.
fn some(limits: impl IntoIterator<Item = Option<Limit>>) -> Got {
    let limits: Vec<Limit> = limits.into_iter().flatten().collect();
    if limits.is_empty() { Err(Fail::Empty) } else { Ok(limits) }
}

fn most_used_first(limits: &mut [Limit]) {
    limits.line_up_by(|a, b| b.used.total_cmp(&a.used));
}

// ---- Signed in, in a program of theirs

fn first(files: &[Option<String>], at: usize) -> Option<&str> {
    files.get(at)?.as_deref()
}

/// "max" is told as "Max".
fn capital(name: String) -> String {
    let mut letters = name.chars();
    letters.next().map_or(String::new(), |c| c.to_uppercase().chain(letters).collect())
}

fn nobody(fail: Fail) -> (Account, Result<Key, Fail>) {
    (Account::default(), Err(fail))
}

/// The JSON of the first file. Err: what to say without it.
fn sign_in(files: &[Option<String>]) -> Result<At<'_>, Fail> {
    At::of(first(files, 0).ok_or(Fail::SignedOut)?)
}

/// `token`, unless it is over or isn't there.
fn lasting(token: Option<String>, until: Option<i64>, now: i64) -> Result<Key, Fail> {
    match token {
        None => Err(Fail::SignedOut),
        Some(_) if until.is_some_and(|until| until <= now) => Err(Fail::Expired),
        Some(token) => Ok(Key { token, of: None }),
    }
}

/// What a program keeps is all there is to read, or all that is sent.
pub fn kept(files: &[Option<String>], _now: i64) -> (Account, Result<Key, Fail>) {
    (Account::default(), first(files, 0).map(|all| Key { token: all.to_string(), of: None }).ok_or(Fail::SignedOut))
}

/// What a token of this kind (a JWT) says of itself: the second of its parts. It isn't verified: it is the user's own, read
/// only to say whose it is and until when.
pub(crate) fn claims(token: &str) -> Option<String> {
    let part = token.split('.').nth(1)?.trim_end_matches('=');
    // (A mail's letters, but for two; and any other is no token.)
    let letters: Option<Vec<u8>> = part.bytes().map(|b| match b { b'-' => Some(b'+'), b'_' => Some(b'/'), b if b.is_ascii_alphanumeric() => Some(b), _ => None }).collect();
    String::from_utf8(crate::mail::header::base64(&letters?)).ok()
}

/// The user's address, as their token says it.
fn address(token: Option<String>) -> String {
    let claims = token.and_then(|t| claims(&t));
    claims.as_deref().and_then(|c| At::of(c).ok()?.get("email").text()).unwrap_or_default()
}

// ---- Claude, by what its own program says

/// The first Claude Code that can be asked: the one that has `--safe-mode`. One of before may take what it is asked for something
/// to think about, and that is paid.
const ASKABLE: [u32; 3] = [2, 1, 169];

/// "2.1.355 (Claude Code)": which it is, and whether it can be asked. None: that is no version.
pub fn claude_version(said: &str) -> Option<(String, bool)> {
    let word = said.split_whitespace().next()?;
    let mut parts = word.split(['.', '-']).map(|part| part.parse::<u32>().ok());
    let version = [parts.next()??, parts.next()??, parts.next()??];
    Some((version.map(|n| n.to_string()).join("."), version >= ASKABLE))
}

/// `claude auth status`: whose the sign-in is, and why there are no limits to ask for, if there are none.
pub fn claude_status(said: &str) -> (Account, Option<Fail>) {
    let Ok(all) = At::of(said) else { return (Account::default(), Some(Fail::Unexpected)) };
    if !all.get("loggedIn").says(true) {
        return (Account::default(), Some(if all.get("loggedIn").says(false) { Fail::SignedOut } else { Fail::Unexpected }));
    }
    let of = |name| plain(&all.get(name).text().unwrap_or_default());
    let account = Account { name: of("email"), plan: capital(of("subscriptionType")) };
    // (It may go by a key of the provider's console, which has no plan.)
    let none = account.plan.is_empty() && !all.get("authMethod").is("claude.ai");
    (account, none.then_some(Fail::Empty))
}

/// `claude -p /usage`, a line of JSON for each thing it says: the report comes with its answer. `plan`: the account has one.
pub fn claude_usage(said: &str, plan: bool) -> Got {
    let mut lines = said.lines().filter_map(|line| At::of(line).ok()).peekable();
    lines.peek().ok_or(Fail::Unexpected)?;
    let line = lines.find(|line| line.get("type").is("assistant")).ok_or(Fail::Unexpected)?;
    let report = line.get("usage_report");
    if !report.there() {
        return Err(Fail::Old);
    }
    let limits = report.at(&["rate_limits", "limits"]);
    if !limits.there() {
        // (A plan has limits: they couldn't be had now, and those there were still go.)
        return Err(if plan { Fail::Unexpected } else { Fail::Empty });
    }
    let mut limits: Vec<Limit> = limits.items().filter_map(claude_limit).collect();
    bounded(&mut limits);
    some(limits.into_iter().map(Some))
}

/// The session's window, the week, or the week of what has its own.
fn claude_limit(of: At) -> Option<Limit> {
    let (kind, group) = (of.get("kind").text()?, of.get("group").text()?);
    let long = match &*group {
        "session" => FIVE_HOURS,
        "weekly" => WEEK,
        _ => return None,
    };
    let scope = of.get("scope");
    let named = ["model", "surface"].into_iter().find_map(|what| scope.at(&[what, "display_name"]).text());
    // (One of a kind that isn't known says of what it is by the kind's name: without it, it would pass for the whole.)
    let model = named.or_else(|| (kind != "session" && kind != "weekly_all").then(|| kind.trim_start_matches(&*group).replace('_', " ").trim().to_string()));
    Some(Limit { model: model.map(capital), ..Limit::new(long, of.get("percent").number()?, of.get("resets_at").moment()) })
}

/// What Claude's desktop app writes down of the same, for who has no Claude Code: the last reading of the five hours and of the
/// week. When they start anew isn't said; one older than its window is of another, with nothing used.
pub fn claude_desktop(said: &str, now: i64) -> Got {
    let all = At::of(said)?;
    if all.get("version").number() != Some(2.0) {
        return Err(Fail::Unexpected);
    }
    let last = all.get("samples").items().filter_map(|of| Some((of.get("t").moment()?, of.get("u")))).max_by_key(|of| of.0);
    let (at, used) = last.ok_or(Fail::Empty)?;
    some([("fh", FIVE_HOURS), ("sd", WEEK)].map(|(name, long)| {
        let used = used.get(name).number()?;
        Some(Limit::new(long, if now - at >= i64::from(long) * 60 { 0.0 } else { used }, None))
    }))
}

// ---- Codex, by its own sign-in

/// Who it is comes inside the tokens, which say it themselves.
pub fn codex(files: &[Option<String>], now: i64) -> (Account, Result<Key, Fail>) {
    let keys = match sign_in(files) {
        Ok(keys) => keys,
        Err(fail) => return nobody(fail),
    };
    let tokens = keys.get("tokens");
    let claims = |name| tokens.get(name).text().and_then(|token| claims(&token));
    let who = claims("id_token");
    let who = At(who.as_deref().and_then(Json::of));
    let account = Account { name: who.get("email").text().unwrap_or_default(), plan: who.at(&["https://api.openai.com/auth", "chatgpt_plan_type"]).text().map(capital).unwrap_or_default() };
    let until = claims("access_token").and_then(|c| At::of(&c).ok()?.get("exp").moment());
    let key = match lasting(tokens.get("access_token").text(), until, now) {
        Ok(key) => Ok(Key { of: tokens.get("account_id").text(), ..key }),
        // Signed in with a key, which has no plan.
        Err(Fail::SignedOut) if keys.any(&["OPENAI_API_KEY", "personal_access_token", "agent_identity"]).there() => Err(Fail::Empty),
        Err(fail) => Err(fail),
    };
    (account, key)
}

pub fn ask_codex(key: &Key, net: &Net) -> Got {
    let bearer = bearer(&key.token);
    let mut headers = vec![("Authorization", &*bearer)];
    headers.extend(key.of.as_deref().map(|of| ("ChatGPT-Account-Id", of)));
    net.read(&net.get("https://chatgpt.com/backend-api/wham/usage", &headers)?, codex_limits)
}

/// A short window and a long one, each as long as it says.
fn codex_limits(all: At, now: i64) -> Got {
    some(["primary_window", "secondary_window"].map(|name| {
        let of = all.at(&["rate_limit", name]);
        let resets = of.get("reset_at").moment().or_else(|| Some(now + of.get("reset_after_seconds").number()? as i64));
        let long = of.get("limit_window_seconds").number().map(|s| (s / 60.0) as u32).filter(|minutes| *minutes > 0);
        Some(Limit { long, ..Limit::new(0, of.get("used_percent").number()?, resets) })
    }))
}

// ---- Cursor, by the token its app keeps

pub fn cursor(files: &[Option<String>], now: i64) -> (Account, Result<Key, Fail>) {
    let kept = |at| first(files, at).map(|t| t.trim_matches('"').to_string()).filter(|t| !t.is_empty());
    let Some(token) = kept(0) else { return nobody(Fail::SignedOut) };
    let account = Account { name: kept(1).unwrap_or_default(), plan: kept(2).map(capital).unwrap_or_default() };
    let claims = claims(&token);
    let claims = At(claims.as_deref().and_then(Json::of));
    // "auth0|user_…": the address wants the last part, and nothing but a name goes in a cookie.
    let user = claims.get("sub").text().and_then(|sub| Some(sub.rsplit('|').next()?.to_string())).filter(|user| is_id(user));
    let key = lasting(Some(token), claims.get("exp").moment(), now).and_then(|key| if user.is_some() { Ok(Key { of: user, ..key }) } else { Err(Fail::SignedOut) });
    (account, key)
}

fn is_id(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub fn ask_cursor(key: &Key, net: &Net) -> Got {
    let cookie = format!("WorkosCursorSessionToken={}%3A%3A{}", key.of.as_deref().unwrap_or_default(), key.token);
    net.read(&net.get("https://cursor.com/api/usage-summary", &[("Cookie", &cookie)])?, cursor_limits)
}

/// The whole plan (in 100, or used of a limit in cents), then what goes to each half.
fn cursor_limits(all: At, _now: i64) -> Got {
    let (resets, plan) = (all.get("billingCycleEnd").moment(), all.at(&["individualUsage", "plan"]));
    let used = plan.get("totalPercentUsed").number().or_else(|| share(plan.get("used").number(), plan.get("limit").number()));
    let all = [(PLAN, used), (("Auto", "Auto"), plan.get("autoPercentUsed").number()), (("API", "API"), plan.get("apiPercentUsed").number())];
    some(all.map(|(name, used)| named(name, None, Some((used?, resets)))))
}

// ---- Copilot, by the sign-in of its plugins for JetBrains, Vim...

/// {"github.com:<app>": {"user": …, "oauth_token": …}}, in one file or the other.
pub fn copilot(files: &[Option<String>], _now: i64) -> (Account, Result<Key, Fail>) {
    let entry = files.iter().flatten().filter_map(|file| Json::of(file)?.entries().find(|(name, _)| name.starts_with("github.com"))).map(|(_, of)| At(Some(of)));
    let found = entry.filter_map(|of| Some((of.get("oauth_token").text()?, of.get("user").text().unwrap_or_default()))).next();
    let Some((token, name)) = found else { return nobody(Fail::SignedOut) };
    (Account { name, plan: String::new() }, Ok(Key { token, of: None }))
}

/// It only answers its own plugins, so it is told what they tell.
pub fn ask_copilot(key: &Key, net: &Net) -> Got {
    let token = format!("token {}", key.token);
    let headers = [
        ("Authorization", &*token),
        ("Editor-Version", "vscode/1.96.2"),
        ("Editor-Plugin-Version", "copilot-chat/0.26.7"),
        ("User-Agent", "GitHubCopilotChat/0.26.7"),
        ("X-Github-Api-Version", "2025-04-01"),
    ];
    net.read(&net.get("https://api.github.com/copilot_internal/user", &headers)?, copilot_limits)
}

/// Each allowance that has a limit, a month long.
fn copilot_limits(all: At, _now: i64) -> Got {
    let resets = all.get("quota_reset_date").moment();
    let kinds = [("premium_interactions", ("Premium", "Premium")), ("chat", ("Chat", "Chat")), ("completions", ("Completions", "Autocompletado"))];
    some(kinds.map(|(kind, name)| {
        let of = all.at(&["quota_snapshots", kind]);
        let left = of.get("percent_remaining").number().filter(|_| !of.get("unlimited").says(true))?;
        named(name, Some(MONTH), Some((100.0 - left, resets)))
    }))
}

// ---- Gemini, by Gemini CLI's sign-in. (Google only answers there for Workspace, education and Code Assist accounts since
// June 2026.)

pub fn gemini(files: &[Option<String>], now: i64) -> (Account, Result<Key, Fail>) {
    match sign_in(files) {
        Ok(keys) => (Account { name: address(keys.get("id_token").text()), plan: String::new() }, lasting(keys.get("access_token").text(), keys.get("expiry_date").moment(), now)),
        Err(fail) => nobody(fail),
    }
}

/// First what project the account goes by, then what is left of it.
pub fn ask_gemini(key: &Key, net: &Net) -> Got {
    let ask = |url: &str, body: &str| net.post(url, &[("Authorization", &bearer(&key.token))], body);
    let load = ask(LOAD, r#"{"metadata":{"ideType":"IDE_UNSPECIFIED","platform":"PLATFORM_UNSPECIFIED","pluginType":"GEMINI"}}"#)?;
    net.read(&ask("https://cloudcode-pa.googleapis.com/v1internal:retrieveUserQuota", &project(&load)?)?, gemini_limits)
}

/// Where Google says what project an account goes by; and from its answer, what the quota is asked with.
const LOAD: &str = "https://cloudcode-pa.googleapis.com/v1internal:loadCodeAssist";

fn project(load: &str) -> Result<String, Fail> {
    let project = At::of(load)?.get("cloudaicompanionProject");
    let id = project.text().or_else(|| project.get("id").text());
    Ok(id.map_or("{}".to_string(), |id| format!("{{\"project\":{}}}", quote(&id))))
}

/// One for each model: the four most used, and once those that share one.
fn gemini_limits(all: At, _now: i64) -> Got {
    let read = |of: At| {
        let resets = of.get("resetTime").moment();
        let left = of.get("remainingFraction").number().or(resets.map(|_| 0.0))?;
        Some(Limit { long: None, model: Some(of.get("modelId").text()?), ..Limit::new(0, 100.0 - left * 100.0, resets) })
    };
    let mut limits: Vec<Limit> = all.get("buckets").items().filter_map(read).collect();
    most_used_first(&mut limits);
    limits.dedup_by(|a, b| a.model == b.model || (a.used == b.used && a.resets == b.resets));
    limits.truncate(4);
    some(limits.into_iter().map(Some))
}

// ---- Antigravity, by the sign-in of its command line or of its app. (It lasts an hour, and only they renew it.)

/// The first that still goes; with none, the one that went last: the numbers there are, are of its account.
pub fn antigravity(files: &[Option<String>], now: i64) -> (Account, Result<Key, Fail>) {
    let read = |text: &String| {
        // (The vault's has its user's name before it.)
        let Ok(keys) = At::of(text.find('{').map_or("", |from| &text[from..])) else { return (None, nobody(Fail::Unexpected)) };
        let (token, until) = (keys.get("token"), keys.at(&["token", "expiry"]).moment());
        let account = Account { name: keys.get("id_token_email").text().unwrap_or_default(), plan: String::new() };
        // (Two things are asked with it: one with less than a minute left is over.)
        (until, (account, lasting(token.get("access_token").text(), until, now + 60)))
    };
    let best = files.iter().flatten().map(read).min_by_key(|(until, (_, key))| match key {
        Ok(_) => (0, 0),
        Err(Fail::Expired) => (1, -until.unwrap_or(0)),
        Err(_) => (2, 0),
    });
    best.map_or_else(|| nobody(Fail::SignedOut), |(_, found)| found)
}

/// First what project the account goes by, then what is left of it. Google tells of the models that version of its program
/// has: of an older one, not of the newest Gemini.
pub fn ask_antigravity(key: &Key, net: &Net) -> Got {
    let ask = |url: &str, body: &str| net.post(url, &[("Authorization", &bearer(&key.token)), ("User-Agent", "antigravity/hub/2.9.1 windows/amd64")], body);
    let load = ask(LOAD, r#"{"metadata":{"ideType":"ANTIGRAVITY","platform":"PLATFORM_UNSPECIFIED","pluginType":"GEMINI"}}"#)?;
    net.read(&ask("https://daily-cloudcode-pa.googleapis.com/v1internal:retrieveUserQuotaSummary", &project(&load)?)?, antigravity_limits)
}

/// What its command line says of an account of lumbak's (`usage --json`): the same, by other names.
pub fn antigravity_usage(said: &str) -> Got {
    let mut limits = antigravity_limits(At::of(said)?.at(&["command", "data"]), 0)?;
    bounded(&mut limits);
    Ok(limits)
}

/// The page where one signs in, in what its command line has said so far: whole, over https and at Google's own address, or none.
/// (It is opened in the person's browser, and what a program prints isn't trusted to be only that.)
pub fn antigravity_page(said: &str) -> Option<String> {
    let said = plain_text(said);
    said.match_indices("https://").find_map(|(from, before)| {
        let rest = &said[from..];
        // (Whole: something comes after it.)
        let link = &rest[..rest.find(|c: char| !c.is_ascii_graphic() || matches!(c, '"' | '<' | '>' | '`'))?];
        // (With a backslash before its path, which a browser takes for a slash, it is none.)
        let host = link[before.len()..].split(['/', '?', '#']).next()?;
        (host == "accounts.google.com" && link.len() < 8 << 10).then(|| link.to_string())
    })
}

/// Without what a terminal takes for its colours and its links.
fn plain_text(said: &str) -> String {
    let (mut out, mut rest) = (String::with_capacity(said.len()), said.chars().peekable());
    while let Some(c) = rest.next() {
        match c {
            '\u{1b}' if rest.next_if_eq(&']').is_some() => while let Some(c) = rest.next() {
                if c == '\u{7}' || c == '\u{1b}' && rest.next_if_eq(&'\\').is_some() { break }
            },
            '\u{1b}' => _ = rest.find(char::is_ascii_alphabetic),
            c => out.push(c),
        }
    }
    out
}

/// The five hours and the week that each group of models shares: "Gemini Models", "Claude and GPT models".
fn antigravity_limits(all: At, _now: i64) -> Got {
    let mut limits = Vec::new();
    for group in all.get("groups").items() {
        let name = group.any(&["displayName", "name"]).text().unwrap_or_default();
        let name = name.trim_end_matches(" Models").trim_end_matches(" models").replace(" and ", "/");
        let read = |of: At| {
            // (Its zero is a window that hasn't begun.)
            let resets = of.any(&["resetTime", "reset_time"]).moment().filter(|at| *at > 0);
            let left = of.any(&["remainingFraction", "remaining_fraction"]).number().or_else(|| {
                let left = of.get("remaining");
                left.any(&["remainingFraction", "value"]).number()
            });
            // Google leaves its zeros out: with an end and nothing said, nothing is left.
            let used = 100.0 - left.or(resets.map(|_| 0.0))? * 100.0;
            let (long, model) = match of.get("window").text().as_deref() {
                Some("5h") => (Some(FIVE_HOURS), name.clone()),
                Some("weekly") => (Some(WEEK), name.clone()),
                _ => (None, [name.clone(), of.any(&["displayName", "name"]).text().unwrap_or_default()].join(" ").trim().to_string()),
            };
            Some(Limit { long, model: Some(model).filter(|model| !model.is_empty()), ..Limit::new(0, used, resets) })
        };
        let mut of: Vec<Limit> = group.get("buckets").items().filter(|of| !of.get("disabled").says(true)).filter_map(read).collect();
        crate::order::few(&mut of, |limit| limit.long != Some(FIVE_HOURS));
        limits.extend(of.into_iter().map(Some));
    }
    some(limits)
}

// ---- Grok, by Grok Build's sign-in

/// One entry for each way to sign in: the account's before a key's.
pub fn grok(files: &[Option<String>], now: i64) -> (Account, Result<Key, Fail>) {
    let all = match sign_in(files) {
        Ok(all) => all,
        Err(fail) => return nobody(fail),
    };
    let entries = || all.0.into_iter().flat_map(Json::entries);
    let of = At(entries().find(|(name, _)| name.starts_with("https://auth.x.ai::")).or_else(|| entries().next()).map(|e| e.1));
    (Account { name: of.get("email").text().unwrap_or_default(), plan: String::new() }, lasting(of.get("key").text(), of.get("expires_at").moment(), now))
}

pub fn ask_grok(key: &Key, net: &Net) -> Got {
    net.read(&net.get("https://cli-chat-proxy.grok.com/v1/billing?format=credits", &[("Authorization", &bearer(&key.token)), ("x-xai-token-auth", "xai-grok-cli")])?, grok_limits)
}

/// The plan's week or month, and what was paid besides, in cents.
fn grok_limits(all: At, _now: i64) -> Got {
    let of = all.get("config");
    let period = |end| of.at(&["currentPeriod", end]).moment();
    let (from, to) = (period("start"), period("end").or_else(|| of.get("billingPeriodEnd").moment()));
    let long = if from.zip(to).is_some_and(|(from, to)| to - from <= 8 * DAY) { WEEK } else { MONTH };
    some([
        window(long, of.get("creditUsagePercent").number().map(|used| (used, to))),
        balance(of.at(&["prepaidBalance", "val"]).number().filter(|cents| *cents > 0.0).map(|cents| cents / 100.0), Unit::Usd),
    ])
}

// ---- Those whose program keeps the numbers themselves, or little else

/// Windsurf's app keeps them: nobody is asked.
pub fn windsurf(all: At, _now: i64) -> Got {
    let quota = all.get("quotaUsage");
    let left = |name: &str, at: &str| Some((100.0 - quota.get(name).number()?, quota.get(at).moment()));
    let windows = some([window(HOURS_24, left("dailyRemainingPercent", "dailyResetAtUnix")), window(WEEK, left("weeklyRemainingPercent", "weeklyResetAtUnix"))]);
    // Plans of before count messages.
    windows.or_else(|_| {
        let (usage, resets) = (all.get("usage"), all.get("endTimestamp").moment());
        let used = |used: &str, of: &str| Some((share(usage.get(used).number(), usage.get(of).number())?, resets));
        some([named(("Messages", "Mensajes"), Some(MONTH), used("usedMessages", "messages")), named(("Flow", "Flow"), Some(MONTH), used("usedFlowActions", "flowActions"))])
    })
}

/// Zed's sign-in is sent as it is kept: the user and the token.
pub fn ask_zed(key: &Key, net: &Net) -> Got {
    net.read(&net.get("https://cloud.zed.dev/client/users/me", &[("Authorization", &key.token)])?, zed_limits)
}

fn zed_limits(all: At, _now: i64) -> Got {
    let (plan, resets) = (all.get("plan"), all.at(&["plan", "subscription_period", "ended_at"]).moment());
    let of = plan.at(&["usage", "edit_predictions"]);
    // {"limited": n}, a number, or "unlimited", which is none.
    let limit = of.get("limit").number().or_else(|| of.at(&["limit", "limited"]).number());
    some([named(("Edits", "Ediciones"), Some(MONTH), share(of.get("used").number(), limit).map(|used| (used, resets)))])
}

/// JetBrains' programs keep them in a file: nobody is asked.
pub fn jetbrains(xml: &str) -> Got {
    // <option name="…" value="{&quot;…" />: the JSON in it.
    let option = |name: &str| {
        let after = &xml[xml.find(&format!("name=\"{name}\""))?..];
        let value = after.split_once("value=\"")?.1.split_once('"')?.0;
        Some(value.replace("&#10;", "\n").replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&"))
    };
    let (quota, refill) = (option("quotaInfo").ok_or(Fail::Unexpected)?, option("nextRefill"));
    let quota = At::of(&quota)?;
    let of = if quota.get("tariffQuota").there() { quota.get("tariffQuota") } else { quota };
    let resets = refill.as_deref().and_then(|r| At::of(r).ok()?.get("next").moment());
    some([named(CREDITS, Some(MONTH), share(of.get("current").number(), of.get("maximum").number()).map(|used| (used, resets)))])
}

pub fn kiro(files: &[Option<String>], now: i64) -> (Account, Result<Key, Fail>) {
    match sign_in(files) {
        Ok(keys) => (Account::default(), lasting(keys.get("accessToken").text(), keys.get("expiresAt").moment(), now).map(|key| Key { of: keys.get("profileArn").text(), ..key })),
        Err(fail) => nobody(fail),
    }
}

pub fn ask_kiro(key: &Key, net: &Net) -> Got {
    // arn:aws:codewhisperer:<region>:…
    let europe = key.of.as_ref().is_some_and(|of| of.contains(":eu-central-1:"));
    let url = if europe { "https://q.eu-central-1.amazonaws.com/" } else { "https://codewhisperer.us-east-1.amazonaws.com/" };
    let bearer = bearer(&key.token);
    let headers = [("Authorization", &*bearer), ("Content-Type", "application/x-amz-json-1.0"), ("X-Amz-Target", "AmazonCodeWhispererService.GetUsageLimits")];
    let body = key.of.as_ref().map_or("{}".to_string(), |of| format!("{{\"profileArn\":{}}}", quote(of)));
    net.read(&net.post(url, &headers, &body)?, kiro_limits)
}

fn kiro_limits(all: At, _now: i64) -> Got {
    let list = || all.get("usageBreakdownList").items();
    let of = list().find(|of| of.get("resourceType").is("CREDIT")).or_else(|| list().next()).ok_or(Fail::Empty)?;
    let resets = of.get("nextDateReset").moment().or_else(|| all.get("nextDateReset").moment());
    let used = share(of.any(&["currentUsageWithPrecision", "currentUsage"]).number(), of.any(&["usageLimitWithPrecision", "usageLimit"]).number());
    some([named(CREDITS, Some(MONTH), used.map(|used| (used, resets)))])
}

// ---- Plans, by a key

/// Windows that come by name, each with what it says of itself.
fn windows<'a>(all: At<'a>, names: [&str; 3], read: impl Fn(At<'a>) -> Window) -> Got {
    let mut longs = [FIVE_HOURS, WEEK, MONTH].into_iter();
    some(names.map(|name| window(longs.next()?, read(all.get(name)))))
}

pub fn opencode(all: At, now: i64) -> Got {
    windows(all.get("usage"), ["rolling", "weekly", "monthly"], |of| {
        let used = of.any(&["usagePercent", "percent"]).number().or_else(|| share(of.get("used").number(), of.get("limit").number()))?;
        Some((used, of.any(&["resetAt", "resetsAt"]).moment().or_else(|| Some(now + of.get("resetInSec").number()? as i64))))
    })
}

/// A key it turns down comes as a good answer too, that says it isn't.
pub fn zai(all: At, _now: i64) -> Got {
    if all.get("success").says(false) {
        return Err(Fail::Rejected);
    }
    let read = |of: At| {
        let one = Some((of.get("percentage").number()?, of.get("nextResetTime").moment()));
        // So many (`number`) of `unit`: 1 days, 3 hours, 5 minutes, 6 weeks. The shortest goes first, the tools' month last.
        let (unit, many) = (of.get("unit").number()? as i64, of.get("number").number()? as i64);
        Some(match (unit, many) {
            _ if of.get("type").is("TIME_LIMIT") => (9, named(("Web tools", "Webs"), Some(MONTH), one)?),
            (3, 5) => (0, window(FIVE_HOURS, one)?),
            (1, 1) => (1, window(HOURS_24, one)?),
            (6, _) | (1, 7) => (2, window(WEEK, one)?),
            (1, 28..) => (3, window(MONTH, one)?),
            _ => (4, named(PLAN, None, one)?),
        })
    };
    let mut limits: Vec<(u8, Limit)> = all.at(&["data", "limits"]).items().filter_map(read).collect();
    crate::order::few(&mut limits, |l| l.0);
    some(limits.into_iter().map(|l| Some(l.1)))
}

/// Its answers of now, and of before: the week in `usage`, the five hours in `limits`.
pub fn kimi(all: At, _now: i64) -> Got {
    let new = |name| {
        let of = all.at(&["usages", name]);
        Some((of.get("used_ratio").number()? * 100.0, of.get("reset_time").moment()))
    };
    let old = |of: At| {
        let limit = of.get("limit").number();
        let used = of.get("used").number().or_else(|| Some(limit? - of.get("remaining").number()?));
        Some((share(used, limit)?, of.get("resetTime").moment()))
    };
    let hours = new("limit_5h").or_else(|| old(all.get("limits").items().next()?.get("detail")));
    some([window(FIVE_HOURS, hours), window(WEEK, new("limit_7d").or_else(|| old(all.get("usage")))), window(MONTH, new("limit_month_total"))])
}

/// One entry for each model, all of the same plan: the windows of the most used. A key it turns down comes as a good answer
/// too, with its reason.
pub fn minimax(all: At, _now: i64) -> Got {
    match all.at(&["base_resp", "status_code"]).number().map(|n| n as i64) {
        None | Some(0) => {}
        Some(1004 | 2049) => return Err(Fail::Rejected),
        Some(_) => return Err(Fail::Empty),
    }
    let of = if all.get("data").there() { all.get("data") } else { all };
    let top = |kind: &str, end: &str| {
        // (What it calls the count of use is what is left.)
        let read = |model: At| {
            let number = |what: &str| model.get(&format!("current_{kind}_{what}")).number();
            let left = number("remaining_percent").or_else(|| share(number("usage_count"), number("total_count")))?;
            Some((100.0 - left, model.get(end).moment()))
        };
        of.get("model_remains").items().filter_map(read).max_by(|a, b| a.0.total_cmp(&b.0))
    };
    some([window(FIVE_HOURS, top("interval", "end_time")), window(WEEK, top("weekly", "weekly_end_time"))])
}

/// Its answer is the sentence its own command shows.
pub fn ask_amp(key: &Key, net: &Net) -> Got {
    let body = r#"{"method":"userDisplayBalanceInfo","params":{}}"#;
    let answer = net.post("https://ampcode.com/api/internal?userDisplayBalanceInfo", &[("Authorization", &bearer(&key.token))], body)?;
    amp_limits(&At::of(&answer)?.at(&["result", "displayText"]).text().ok_or(Fail::Unexpected)?)
}

/// "… agent usage $7 of $8 remaining …, orb usage 36h of 48h … Individual credits: $5 remaining"
fn amp_limits(said: &str) -> Got {
    let number = |text: &str| -> Option<f64> {
        let text = text.trim_start_matches([' ', '$']);
        let end = text.find(|c: char| !c.is_ascii_digit() && c != '.' && c != ',').unwrap_or(text.len());
        text[..end].trim_end_matches(['.', ',']).replace(',', "").parse().ok()
    };
    let used = |what: &str| {
        let (left, rest) = said.split_once(what)?.1.split_once(" of ")?;
        Some((100.0 - share(number(left), number(rest))?, None))
    };
    some([
        named(("Agent", "Agente"), Some(MONTH), used("agent usage ")),
        named(("Orbs", "Orbs"), Some(MONTH), used("orb usage ")),
        balance(said.split_once("Individual credits:").and_then(|s| number(s.1)), Unit::Usd),
    ])
}

pub fn factory(all: At, now: i64) -> Got {
    windows(all.get("limits").any(&["standard", "core"]), ["fiveHour", "weekly", "monthly"], |of| {
        Some((of.get("usedPercent").number()?, of.get("windowEnd").moment().or_else(|| Some(now + of.get("secondsRemaining").number()? as i64))))
    })
}

/// The month of its pass, and the credits left. (Two answers in one, each in `json` or as it is.)
pub fn kilo(all: At, _now: i64) -> Got {
    let data = |at: usize| {
        let of = all.items().nth(at).unwrap_or(At(None)).at(&["result", "data"]);
        if of.get("json").there() { of.get("json") } else { of }
    };
    let pass = data(1).get("subscription");
    let included = pass.get("currentPeriodBaseCreditsUsd").number().map(|base| base + pass.get("currentPeriodBonusCreditsUsd").number().unwrap_or(0.0));
    some([
        window(MONTH, share(pass.get("currentPeriodUsageUsd").number(), included).map(|used| (used, pass.get("nextBillingAt").moment()))),
        balance(data(0).get("totalBalance_mUsd").number().map(|much| much / 1e6), Unit::Usd),
    ])
}

pub fn cline(all: At, _now: i64) -> Got {
    let of = |kind: &str| {
        let of = all.at(&["data", "limits"]).items().find(|of| of.get("type").is(kind))?;
        Some((of.get("percentUsed").number()?, of.get("resetsAt").moment()))
    };
    some([window(FIVE_HOURS, of("five_hour")), window(WEEK, of("weekly")), window(MONTH, of("monthly"))])
}

/// It only answers its own app.
pub fn ask_warp(key: &Key, net: &Net) -> Got {
    const ASK: &str = r#"{"operationName":"GetRequestLimitInfo","query":"query GetRequestLimitInfo($requestContext: RequestContext!) { user(requestContext: $requestContext) { __typename ... on UserOutput { user { requestLimitInfo { isUnlimited nextRefreshTime requestLimit requestsUsedSinceLastRefresh } } } } }","variables":{"requestContext":{"clientContext":{},"osContext":{"category":"Windows","name":"Windows","version":"11"}}}}"#;
    let bearer = bearer(&key.token);
    let headers = [("Authorization", &*bearer), ("User-Agent", "Warp/1.0"), ("x-warp-client-id", "warp-app"), ("x-warp-os-category", "Windows"), ("x-warp-os-name", "Windows"), ("x-warp-os-version", "11")];
    net.read(&net.post("https://app.warp.dev/graphql/v2?op=GetRequestLimitInfo", &headers, ASK)?, warp_limits)
}

fn warp_limits(all: At, _now: i64) -> Got {
    let of = all.at(&["data", "user", "user", "requestLimitInfo"]);
    let used = share(of.get("requestsUsedSinceLastRefresh").number(), of.get("requestLimit").number()).filter(|_| !of.get("isUnlimited").says(true));
    some([named(CREDITS, Some(MONTH), used.map(|used| (used, of.get("nextRefreshTime").moment())))])
}

pub fn synthetic(all: At, _now: i64) -> Got {
    // Of 1 in some answers, of 100 in others.
    let of = |name: &str| {
        let left = all.get(name).get("percentRemaining").number()?;
        Some((100.0 - if left <= 1.0 { left * 100.0 } else { left }, all.get(name).get("nextRegenAt").moment()))
    };
    let counted = |of: At| Some((share(of.get("requests").number(), of.get("limit").number())?, of.get("renewsAt").moment()));
    some([
        window(FIVE_HOURS, of("rollingFiveHourLimit").or_else(|| counted(all.get("subscription")))),
        window(WEEK, of("weeklyTokenLimit").or_else(|| of("planWeeklyLimit"))),
        named(("Searches", "Búsquedas"), None, counted(all.at(&["search", "hourly"]))),
    ])
}

/// What it says goes by several names.
pub fn chutes(all: At, _now: i64) -> Got {
    let read = |names: &[&str]| {
        let of = all.any(names);
        let limit = of.any(&["limit", "cap", "quota"]).number();
        let used = of.any(&["used", "usage", "requests"]).number().or_else(|| Some(limit? - of.get("remaining").number()?));
        Some((share(used, limit)?, of.any(&["resets_at", "reset_at"]).moment()))
    };
    some([window(HOURS_4, read(&["rolling_window", "four_hour", "rolling"])), window(MONTH, read(&["monthly", "month", "billing_period"]))])
}

pub fn commandcode(all: At, _now: i64) -> Got {
    let credits = all.get("credits");
    let limits = if all.get("windowLimits").there() { all.get("windowLimits") } else { credits.get("windowLimits") };
    let read = |name: &str| {
        let of = limits.get(name);
        Some((share(of.get("used").number(), of.get("cap").number())?, of.get("resetAt").moment()))
    };
    let left = credits.get("monthlyCredits").number();
    let month = share(left, credits.get("monthlyCreditsGranted").number()).map(|left| (100.0 - left, None));
    some([window(FIVE_HOURS, read("fiveHour")), window(WEEK, read("weekly")), window(MONTH, month).or_else(|| sum(CREDITS, left, Unit::Credits))])
}

/// The plan's credits and its week of the best models; without a plan, what the key has spent.
pub fn devpass(all: At, _now: i64) -> Got {
    let of = all.get("data");
    if of.get("devPlan").is("none") {
        return some([sum(("Spent", "Gastado"), of.get("usage").number(), Unit::Usd)]);
    }
    let used = |used: &str, limit: &str| share(of.get(used).number(), of.get(limit).number());
    some([
        window(MONTH, used("devPlanCreditsUsed", "devPlanCreditsLimit").map(|used| (used, None))),
        window(WEEK, used("devPlanPremiumCreditsUsed", "devPlanPremiumWeeklyLimit").map(|used| (used, of.get("devPlanPremiumWeekResetsAt").moment()))),
    ])
}

pub fn zenmux(all: At, _now: i64) -> Got {
    let of = |name: &str| {
        let of = all.at(&["data", name]);
        Some((of.get("usage_percentage").number()? * 100.0, of.get("resets_at").moment()))
    };
    some([window(FIVE_HOURS, of("quota_5_hour")), window(WEEK, of("quota_7_day"))])
}

/// The energy the plan has, and the credits left.
pub fn neuralwatt(all: At, _now: i64) -> Got {
    let of = all.get("subscription");
    some([
        named(("Energy", "Energía"), Some(MONTH), share(of.get("kwh_used").number(), of.get("kwh_included").number()).map(|used| (used, of.get("current_period_end").moment()))),
        balance(all.at(&["balance", "credits_remaining_usd"]).number(), Unit::Usd),
    ])
}

// ---- APIs, by a key

/// What `amount` says of each result of each day, added up.
fn days(all: At, amount: impl Fn(At) -> Option<f64>) -> f64 {
    all.get("data").items().flat_map(|day| day.get("results").items()).filter_map(amount).sum()
}

/// The organization's spend this month, with a key of its administrators'.
pub fn ask_anthropic(key: &Key, net: &Net) -> Got {
    let url = format!("https://api.anthropic.com/v1/organizations/cost_report?starting_at={}&ending_at={}&limit=31", written(month_start(net.now)), written(net.now));
    // (In cents.)
    net.read(&net.get(&url, &[("x-api-key", &key.token), ("anthropic-version", "2023-06-01")])?, |all, _| some([spent(Some(days(all, |of| of.get("amount").number()) / 100.0))]))
}

pub fn ask_openai(key: &Key, net: &Net) -> Got {
    let url = format!("https://api.openai.com/v1/organization/costs?start_time={}&limit=31", month_start(net.now));
    net.read(&net.bearer(&url, &key.token)?, |all, _| some([spent(Some(days(all, |of| of.at(&["amount", "value"]).number())))]))
}

/// The key's limit, if it has one, the credits left (not every key may ask) and the month's spend.
pub fn ask_openrouter(key: &Key, net: &Net) -> Got {
    let own = net.bearer("https://openrouter.ai/api/v1/key", &key.token)?;
    let account = net.bearer("https://openrouter.ai/api/v1/credits", &key.token).unwrap_or_default();
    openrouter_limits(At::of(&own)?.get("data"), At(Json::of(&account)).get("data"))
}

fn openrouter_limits(key: At, account: At) -> Got {
    let limit = key.get("limit").number();
    let used = limit.zip(key.get("limit_remaining").number()).map(|(limit, left)| limit - left);
    some([
        named(KEY_LIMIT, None, share(used, limit).map(|used| (used, None))),
        balance(account.get("total_credits").number().zip(account.get("total_usage").number()).map(|(all, used)| all - used), Unit::Usd),
        spent(key.get("usage_monthly").number()),
    ])
}

const KEY_LIMIT: Name = ("Key limit", "De la clave");

/// One balance for each currency: those with money, or the first.
pub fn deepseek(all: At, _now: i64) -> Got {
    let read = |of: At| balance(of.get("total_balance").number(), if of.get("currency").is("CNY") { Unit::Cny } else { Unit::Usd });
    let mut limits: Vec<Limit> = all.get("balance_infos").items().filter_map(read).collect();
    most_used_first(&mut limits);
    let full = limits.iter().filter(|l| l.used > 0.0).count();
    limits.truncate(full.max(1));
    some(limits.into_iter().map(Some))
}

pub fn moonshot(all: At, unit: Unit) -> Got {
    some([balance(all.at(&["data", "available_balance"]).number(), unit)])
}

/// What its providers have spent this month, and how much of it the account has included.
pub fn ask_huggingface(key: &Key, net: &Net) -> Got {
    let url = format!("https://huggingface.co/api/settings/billing/usage-v2?startDate={}&endDate={}", month_start(net.now), net.now);
    net.read(&net.bearer(&url, &key.token)?, huggingface_limits)
}

fn huggingface_limits(all: At, _now: i64) -> Got {
    let of = all.at(&["usage", "inferenceProviders"]);
    let used = of.get("usedNanoUsd").number();
    some([
        named(("Included", "Incluido"), Some(MONTH), share(used, of.get("includedNanoUsd").number()).map(|used| (used, None))),
        spent(used.map(|much| much / 1e9)),
    ])
}

/// The window of its pass, and the balance.
pub fn vercel(all: At, _now: i64) -> Got {
    let of = all.at(&["token_pass", "window"]);
    some([named(PLAN, None, share(of.get("used").number(), of.get("limit").number()).map(|used| (used, of.get("resets_at").moment()))), balance(all.get("balance").number(), Unit::Usd)])
}

pub fn ask_elevenlabs(key: &Key, net: &Net) -> Got {
    net.read(&net.get("https://api.elevenlabs.io/v1/user/subscription", &[("xi-api-key", &key.token)])?, |all, _| {
        let used = share(all.get("character_count").number(), all.get("character_limit").number());
        some([named(("Characters", "Caracteres"), Some(MONTH), used.map(|used| (used, all.get("next_character_count_reset_unix").moment())))])
    })
}

/// The balance of the key's first project.
pub fn ask_deepgram(key: &Key, net: &Net) -> Got {
    let token = format!("Token {}", key.token);
    let ask = |url: &str| net.get(url, &[("Authorization", &token)]);
    let projects = ask("https://api.deepgram.com/v1/projects")?;
    // (It goes in an address: nothing but an id does.)
    let id = At::of(&projects)?.get("projects").items().next().and_then(|of| of.get("project_id").text()).filter(|id| is_id(id)).ok_or(Fail::Empty)?;
    net.read(&ask(&format!("https://api.deepgram.com/v1/projects/{id}/balances"))?, deepgram_limits)
}

/// Several grants, in dollars. (Those in hours don't add up with them.)
fn deepgram_limits(all: At, _now: i64) -> Got {
    let usd: Vec<f64> = all.get("balances").items().filter(|of| of.get("units").is("usd")).filter_map(|of| of.get("amount").number()).collect();
    some([balance((!usd.is_empty()).then(|| usd.iter().sum()), Unit::Usd)])
}

pub fn ask_fal(key: &Key, net: &Net) -> Got {
    let answer = net.get("https://api.fal.ai/v1/account/billing?expand=credits", &[("Authorization", &format!("Key {}", key.token))])?;
    net.read(&answer, |all, _| some([balance(all.at(&["credits", "current_balance"]).number(), Unit::Usd)]))
}

/// How much of the spending limit is used, and the balance. (Its own is what is owed: below zero, money left.)
pub fn deepinfra(all: At, _now: i64) -> Got {
    let recent = all.get("recent").number().unwrap_or(0.0).max(0.0);
    some([
        named(("Limit", "Límite"), None, share(Some(recent), all.get("limit").number()).map(|used| (used, None))),
        balance(all.get("stripe_balance").number().map(|owed| -(owed + recent)), Unit::Usd),
    ])
}

/// The day's DIEM, and the balance.
pub fn venice(all: At, _now: i64) -> Got {
    let left = all.get("balances");
    some([
        named(("DIEM", "DIEM"), Some(HOURS_24), share(left.get("diem").number(), all.get("diemEpochAllocation").number()).map(|left| (100.0 - left, None))),
        balance(left.get("usd").number(), Unit::Usd),
    ])
}

pub fn poe(all: At, _now: i64) -> Got {
    some([sum(("Points", "Puntos"), all.get("current_point_balance").number(), Unit::Credits)])
}

/// The plan's credits, or the key's.
pub fn tavily(all: At, _now: i64) -> Got {
    let (plan, key) = (all.get("account"), all.get("key"));
    let used = share(plan.get("plan_usage").number(), plan.get("plan_limit").number()).or_else(|| share(key.get("usage").number(), key.get("limit").number()));
    some([named(CREDITS, Some(MONTH), used.map(|used| (used, None)))])
}

pub fn linkup(all: At, _now: i64) -> Got {
    some([balance(all.get("balance").number(), Unit::Usd)])
}

pub fn atlascloud(all: At, _now: i64) -> Got {
    some([balance(all.at(&["available", "value"]).number(), Unit::Usd)])
}

// ---- Time

/// A moment, in seconds since 1970: written as a date, or a number of seconds or of thousandths, which may be text too. 0 is
/// none.
fn moment(json: Json) -> Option<i64> {
    let text = json.text();
    if let Some(at) = text.as_deref().and_then(date) {
        return Some(at);
    }
    let number = json.number().or_else(|| text?.parse().ok().filter(|n: &f64| n.is_finite()));
    number.filter(|n| *n > 0.0).map(|n| (if n < 1e11 { n } else { n / 1000.0 }) as i64)
}

/// "2026-11-27T15:30:00.123+01:00", in seconds since 1970. A day alone is where it begins.
fn date(text: &str) -> Option<i64> {
    let number = |from: usize, to: usize| text.get(from..to).filter(|t| t.bytes().all(|b| b.is_ascii_digit()))?.parse::<i64>().ok();
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let day = month::days(Date { year: year as i32, month: month as u8, day: day as u8 });
    if text.len() == 10 {
        return Some(day * DAY);
    }
    let time = number(11, 13)? * HOUR + number(14, 16)? * 60 + number(17, 19)?;
    // How far from the world's time that is: "Z", or hours and minutes after the parts of a second.
    let zone = text.get(19..)?.trim_start_matches(|c: char| c == '.' || c.is_ascii_digit());
    let far = zone.get(1..3).zip(zone.get(4..6)).and_then(|(h, m)| Some(h.parse::<i64>().ok()? * HOUR + m.parse::<i64>().ok()? * 60)).unwrap_or(0);
    Some(day * DAY + time - if zone.starts_with('-') { -far } else { far })
}

/// When the month of that moment began, in the world's time.
fn month_start(now: i64) -> i64 {
    let date = month::date(now.div_euclid(DAY));
    (now.div_euclid(DAY) - i64::from(date.day) + 1) * DAY
}

/// A moment as dates are written.
fn written(at: i64) -> String {
    let (date, time) = (month::date(at.div_euclid(DAY)), at.rem_euclid(DAY));
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", date.year, date.month, date.day, time / HOUR, time % HOUR / 60, time % 60)
}

#[cfg(test)]
mod tests;
