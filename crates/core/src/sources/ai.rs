//! AI usage for the dock widget: Claude (the account's usage API, with the token Claude Code
//! keeps), local token counts from Claude Code's logs, Codex (its usage API with the sign-in
//! Codex keeps, else the rate limits its CLI writes into its session logs), Cursor and
//! Antigravity (the sign-in each app keeps, read the way CodexBar does) and the Anthropic /
//! OpenAI admin cost APIs.
use crate::secrets::{cred_read, secret_get};
use base64::Engine;
use serde_json::json;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const H: f64 = 3_600_000.0;
const DAY: f64 = 24.0 * H;

#[derive(Serialize, Clone)]
pub struct Meter {
    pub id: String,
    pub label: String,
    /// 0-100, only when the source reports a real limit.
    pub percent: Option<f64>,
    pub value: Option<f64>,
    pub unit: Option<&'static str>,
    /// Unix ms.
    pub resets: Option<f64>,
}

#[derive(Serialize, Clone)]
pub struct Provider {
    pub source: String,
    pub name: &'static str,
    pub meters: Vec<Meter>,
    pub error: Option<String>,
}

fn pct(id: &str, label: &str, percent: f64, resets: Option<f64>) -> Meter {
    Meter { id: id.into(), label: label.into(), percent: Some(percent), value: None, unit: None, resets }
}

fn amount(id: &str, label: &str, value: f64, unit: &'static str, resets: Option<f64>) -> Meter {
    Meter { id: id.into(), label: label.into(), percent: None, value: Some(value), unit: Some(unit), resets }
}

/// API-backed sources are asked at most once a minute, however many docks poll.
static CACHE: Mutex<Option<HashMap<String, (Instant, Provider)>>> = Mutex::new(None);

/// A key was saved or removed: ask that source again on the next poll.
pub fn forget(source: &str) {
    if let Some(c) = CACHE.lock().unwrap().as_mut() {
        c.remove(source);
    }
}

/// Blocks on the network: call it from a worker thread.
pub fn ai_usage(sources: Vec<String>) -> Vec<Provider> {
    sources.iter().map(|s| one(s)).collect()
}

fn provider(source: &str, r: Result<Vec<Meter>, String>) -> Provider {
    let name = match source {
        "claude_cli" | "claude_local" => "Claude",
        "codex_local" => "Codex",
        "anthropic_admin" => "Anthropic API",
        "openai_admin" => "OpenAI API",
        "cursor" => "Cursor",
        "antigravity" => "Antigravity",
        _ => "Unknown",
    };
    let (meters, error) = match r {
        Ok(m) => (m, None),
        Err(e) => (vec![], Some(e)),
    };
    Provider { source: source.into(), name, meters, error }
}

fn one(source: &str) -> Provider {
    let cached = matches!(source, "claude_cli" | "codex_local" | "anthropic_admin" | "openai_admin" | "cursor" | "antigravity");
    if cached
        && let Some((at, p)) = CACHE.lock().unwrap().get_or_insert_default().get(source)
        // The Claude usage endpoint 429s fast; errors are cached too, so a 429 backs off as well.
        && at.elapsed() < Duration::from_secs(if source == "claude_cli" { 300 } else { 60 })
    {
        return p.clone();
    }
    let r = match source {
        "claude_cli" => claude_api(),
        "claude_local" => claude_local(),
        "codex_local" => codex(),
        "anthropic_admin" => anthropic_cost(),
        "openai_admin" => openai_cost(),
        "cursor" => cursor(),
        "antigravity" => antigravity(),
        _ => Err("Unknown source".into()),
    };
    let p = provider(source, r);
    if cached {
        CACHE.lock().unwrap().get_or_insert_default().insert(source.into(), (Instant::now(), p.clone()));
    }
    p
}

fn home() -> PathBuf {
    std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default()
}

fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0)
}

/// RFC 3339 → unix ms (the reset times; no date crate for one parse).
fn parse_time(s: &str) -> Option<f64> {
    let n = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
    let (y, mo, d, h, mi, se) = (n(0, 4)?, n(5, 7)?, n(8, 10)?, n(11, 13)?, n(14, 16)?, n(17, 19)?);
    // Days from civil (Howard Hinnant).
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * (mo + if mo > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    let mut ms = ((days * 86400 + h * 3600 + mi * 60 + se) * 1000) as f64;
    // Offset: "Z" or ±hh:mm after optional fractional seconds.
    let rest = s.get(19..).unwrap_or("");
    let rest = rest.trim_start_matches(|c: char| c == '.' || c.is_ascii_digit());
    if let (Some(sign), Some(oh), Some(om)) = (
        rest.chars().next().filter(|c| *c == '+' || *c == '-'),
        rest.get(1..3).and_then(|v| v.parse::<i64>().ok()),
        rest.get(4..6).and_then(|v| v.parse::<i64>().ok()),
    ) {
        let off = ((oh * 60 + om) * 60_000) as f64;
        ms += if sign == '+' { -off } else { off };
    }
    Some(ms)
}

/// Unix ms → (year, month, day) in UTC (civil from days, Howard Hinnant).
fn civil(ms: f64) -> (i64, i64, i64) {
    let z = (ms / DAY).floor() as i64 + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1)
}

/// Unix ms → RFC 3339 UTC.
fn rfc3339(ms: f64) -> String {
    let (y, m, d) = civil(ms);
    let r = ((ms / 1000.0) as i64).rem_euclid(86400);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", r / 3600, r % 3600 / 60, r % 60)
}

/// First instant of the current UTC month, as unix ms.
fn month_start(now: f64) -> f64 {
    let (y, m, _) = civil(now);
    parse_time(&format!("{y:04}-{m:02}-01T00:00:00Z")).unwrap_or(0.0)
}

/// The official meter. Only works while the token Claude Code (the CLI) keeps on disk is fresh:
/// the Claude desktop app keeps its own session encrypted, out of reach.
fn claude_api() -> Result<Vec<Meter>, String> {
    let expired = || "Sign-in expired: run `claude` in a terminal once to refresh it".to_string();
    let no_login = || "Claude Code CLI isn't signed in on this PC".to_string();
    let text = std::fs::read_to_string(home().join(".claude/.credentials.json")).map_err(|_| no_login())?;
    let creds: Value = serde_json::from_str(&text).map_err(|_| no_login())?;
    let oauth = &creds["claudeAiOauth"];
    let token = oauth["accessToken"].as_str().ok_or_else(no_login)?;
    // Never refresh the token ourselves: refresh tokens rotate, and doing it behind Claude
    // Code's back would log it out. An expired one just waits for Claude Code to renew it.
    if oauth["expiresAt"].as_f64().is_some_and(|t| t < now_ms()) {
        return Err(expired());
    }
    let body: Value = ureq::get("https://api.anthropic.com/api/oauth/usage")
        .header("Authorization", &format!("Bearer {token}"))
        .header("anthropic-beta", "oauth-2025-04-20")
        .header("User-Agent", "lumbak")
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(401) => expired(),
            ureq::Error::StatusCode(c) => format!("Claude usage API error ({c})"),
            _ => "Couldn't reach the Claude usage API".into(),
        })?
        .body_mut()
        .read_json()
        .map_err(|_| "Unexpected Claude usage response".to_string())?;
    Ok(claude_meters(&body))
}

/// 5h and week first, then each per-model weekly limit the plan reports, Fable first: cards
/// show a provider's first three meters. Those come two ways: old `seven_day_<model>` keys
/// (null when the plan has no such limit, skipped) and the `limits` list, where a
/// `weekly_scoped` entry names its model (`scope.model.display_name`: how Fable comes).
fn claude_meters(body: &serde_json::Value) -> Vec<Meter> {
    let mut out: Vec<Meter> = ["five_hour", "seven_day"]
        .iter()
        .filter_map(|&k| {
            let w = &body[k];
            Some(pct(k, if k == "five_hour" { "5h" } else { "Weekly" }, w["utilization"].as_f64()?, w["resets_at"].as_str().and_then(parse_time)))
        })
        .collect();
    let mut models: Vec<Meter> = body
        .as_object()
        .map(|o| {
            o.iter()
                .filter_map(|(k, w)| {
                    let m = k.strip_prefix("seven_day_")?;
                    let name = format!("{}{}", m.get(..1)?.to_uppercase(), &m[1..]);
                    Some(pct(k, &format!("Weekly {name}"), w["utilization"].as_f64()?, w["resets_at"].as_str().and_then(parse_time)))
                })
                .collect()
        })
        .unwrap_or_default();
    for l in body["limits"].as_array().into_iter().flatten().filter(|l| l["kind"] == "weekly_scoped") {
        let scope = &l["scope"];
        let Some(name) = [&scope["model"]["display_name"], &scope["surface"]["display_name"], &scope["surface"]]
            .into_iter()
            .find_map(|v| v.as_str().filter(|s| !s.is_empty()))
        else {
            continue;
        };
        let id = format!("seven_day_{}", name.to_lowercase().replace(' ', "_"));
        let Some(p) = l["percent_precise"].as_f64().or_else(|| l["percent"].as_f64()) else { continue };
        if !models.iter().any(|m| m.id == id) {
            models.push(pct(&id, &format!("Weekly {name}"), p, l["resets_at"].as_str().and_then(parse_time)));
        }
    }
    models.sort_by(|a, b| (!a.id.contains("fable"), &a.id).cmp(&(!b.id.contains("fable"), &b.id)));
    out.extend(models);
    out
}

#[cfg(test)]
mod claude_meters_tests {
    #[test]
    fn fable_weekly_comes_third() {
        let body = serde_json::json!({
            "five_hour": {"utilization": 70.0, "resets_at": null},
            "seven_day": {"utilization": 63.0, "resets_at": null},
            "seven_day_opus": null,
            "seven_day_sonnet": {"utilization": 5.0, "resets_at": null},
            "seven_day_fable": {"utilization": 40.0, "resets_at": null},
            "seven_day_x": {"utilization": 1.0},
        });
        let ids: Vec<String> = super::claude_meters(&body).into_iter().map(|m| m.id).collect();
        assert_eq!(ids, ["five_hour", "seven_day", "seven_day_fable", "seven_day_sonnet", "seven_day_x"]);
    }

    #[test]
    fn scoped_weekly_limits_come_from_the_limits_list() {
        let body = serde_json::json!({
            "five_hour": {"utilization": 14.0, "resets_at": null},
            "seven_day": {"utilization": 54.0, "resets_at": null},
            "seven_day_opus": null,
            "seven_day_sonnet": {"utilization": 5.0, "resets_at": null},
            "limits": [
                {"kind": "session", "percent": 14, "scope": null},
                {"kind": "weekly_all", "percent": 54, "scope": null},
                {"kind": "weekly_scoped", "percent": 48, "percent_precise": 47.9,
                 "resets_at": "2026-12-06T00:00:00+01:00",
                 "scope": {"model": {"id": null, "display_name": "Fable"}, "surface": null}},
                {"kind": "weekly_scoped", "percent": 6,
                 "scope": {"model": {"display_name": "Sonnet"}, "surface": null}},
            ],
        });
        let m = super::claude_meters(&body);
        let ids: Vec<&str> = m.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["five_hour", "seven_day", "seven_day_fable", "seven_day_sonnet"]);
        assert_eq!((m[2].percent, m[2].label.as_str(), m[2].resets.is_some()), (Some(47.9), "Weekly Fable", true));
    }
}

fn newest_jsonl(dir: &Path, best: &mut Option<(SystemTime, PathBuf)>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            newest_jsonl(&p, best);
        } else if p.extension().is_some_and(|x| x == "jsonl")
            && let Ok(t) = e.metadata().and_then(|m| m.modified())
            && best.as_ref().is_none_or(|(b, _)| t > *b)
        {
            *best = Some((t, p));
        }
    }
}

fn codex_home() -> PathBuf {
    std::env::var_os("CODEX_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".codex"))
}

/// "5h", "Weekly"... for a window of `minutes`.
fn window_label(minutes: i64) -> String {
    match minutes {
        0 => "Limit".into(),
        m if m >= 10_000 => "Weekly".into(),
        m if m % 60 == 0 => format!("{}h", m / 60),
        m => format!("{m}min"),
    }
}

/// Live, as Codex's own usage panel: the account's usage API with the sign-in Codex keeps in
/// auth.json. The session logs are only a fallback: the Codex app writes none, so they go stale.
fn codex() -> Result<Vec<Meter>, String> {
    codex_api().or_else(|_| codex_log())
}

fn codex_api() -> Result<Vec<Meter>, String> {
    let text = std::fs::read_to_string(codex_home().join("auth.json")).map_err(|e| e.to_string())?;
    let auth: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let token = auth["tokens"]["access_token"].as_str().ok_or("Codex isn't signed in")?;
    // Never refreshed here (Codex owns the sign-in): an expired one falls back to the logs.
    let mut req = ureq::get("https://chatgpt.com/backend-api/wham/usage").header("Authorization", &format!("Bearer {token}"));
    if let Some(id) = auth["tokens"]["account_id"].as_str() {
        req = req.header("ChatGPT-Account-Id", id);
    }
    let meters = codex_meters(&get_json(req)?, now_ms());
    if meters.is_empty() { Err("No rate limits in the Codex usage response".into()) } else { Ok(meters) }
}

/// `rate_limit.primary_window` (5 h) and `secondary_window` (the week).
fn codex_meters(body: &Value, now: f64) -> Vec<Meter> {
    [("primary", "primary_window"), ("secondary", "secondary_window")]
        .iter()
        .filter_map(|&(id, k)| {
            let w = &body["rate_limit"][k];
            let used = w["used_percent"].as_f64()?;
            let label = window_label(w["limit_window_seconds"].as_f64().unwrap_or(0.0) as i64 / 60);
            let resets = w["reset_at"].as_f64().map(|s| s * 1000.0).or_else(|| w["reset_after_seconds"].as_f64().map(|s| now + s * 1000.0));
            Some(pct(id, &label, used, resets))
        })
        .collect()
}

#[test]
fn codex_usage_api() {
    let body = serde_json::json!({"rate_limit": {
        "primary_window": {"used_percent": 0, "limit_window_seconds": 18000, "reset_after_seconds": 18000, "reset_at": 1797638729},
        "secondary_window": {"used_percent": 100, "limit_window_seconds": 604800, "reset_after_seconds": 108256}
    }});
    let m = codex_meters(&body, 1000.0);
    assert_eq!((m[0].label.as_str(), m[0].percent, m[0].resets), ("5h", Some(0.0), Some(1797638729000.0)));
    assert_eq!((m[1].label.as_str(), m[1].percent, m[1].resets), ("Weekly", Some(100.0), Some(1000.0 + 108256000.0)));
}

fn codex_log() -> Result<Vec<Meter>, String> {
    let root = codex_home();
    let mut best = None;
    newest_jsonl(&root.join("sessions"), &mut best);
    let none = || "No Codex CLI sessions found on this PC".to_string();
    let text = std::fs::read_to_string(best.ok_or_else(none)?.1).map_err(|_| none())?;
    // The last token_count event carries the latest rate limits.
    let (rec, rl) = text
        .lines()
        .rev()
        .find_map(|l| {
            if !l.contains("rate_limits") {
                return None;
            }
            let v: Value = serde_json::from_str(l).ok()?;
            let rl = v["payload"]["rate_limits"].clone();
            rl.is_object().then_some((v, rl))
        })
        .ok_or_else(|| "No rate limits in the latest Codex session".to_string())?;
    let seen = rec["timestamp"].as_str().and_then(parse_time).unwrap_or_else(now_ms);
    let meters = ["primary", "secondary"]
        .iter()
        .filter_map(|k| {
            let w = &rl[k];
            let used = w["used_percent"].as_f64()?;
            let label = window_label(w["window_minutes"].as_f64().unwrap_or(0.0) as i64);
            let resets = w["resets_at"]
                .as_f64()
                .map(|s| s * 1000.0)
                .or_else(|| w["resets_in_seconds"].as_f64().map(|s| seen + s * 1000.0));
            // The log is older than the window: it has renewed since, unused (the next reset is unknown).
            if resets.is_some_and(|r| r <= now_ms()) {
                return Some(pct(k, &label, 0.0, None));
            }
            Some(pct(k, &label, used, resets))
        })
        .collect::<Vec<_>>();
    if meters.is_empty() { Err("No rate limits in the latest Codex session".into()) } else { Ok(meters) }
}

// ---- Token counts from Claude Code's own session logs (CLI and the desktop app's Code tab). ----

/// Parsed usage per log file, re-read only when the file changes: (modified, size, entries).
type Parsed = (SystemTime, u64, Vec<(f64, f64)>);
static LOGS: Mutex<Option<HashMap<PathBuf, Parsed>>> = Mutex::new(None);

/// input + output + cache creation (cache reads aren't counted).
fn tokens(m: &Value) -> Option<f64> {
    let u = &m["usage"];
    let n = |k: &str| u[k].as_f64().unwrap_or(0.0);
    let t = n("input_tokens") + n("output_tokens") + n("cache_creation_input_tokens");
    (t > 0.0).then_some(t)
}

// ponytail: dedupes per file only; a resumed session copied into a new file counts twice.
fn parse_log(path: &Path) -> Vec<(f64, f64)> {
    let Ok(text) = std::fs::read_to_string(path) else { return vec![] };
    let mut seen = std::collections::HashSet::new();
    text.lines()
        .filter(|l| l.contains("\"usage\""))
        .filter_map(|l| {
            let v: Value = serde_json::from_str(l).ok()?;
            let m = &v["message"];
            // A streamed message is logged several times with the same id.
            if !seen.insert(m["id"].as_str()?.to_string()) {
                return None;
            }
            Some((parse_time(v["timestamp"].as_str()?)?, tokens(m)?))
        })
        .collect()
}

/// Tokens in the current 5-hour block and when it ends. A block opens on the hour of its first
/// message and lasts five hours. `all` is sorted by time.
fn current_block(all: &[(f64, f64)], now: f64) -> (f64, Option<f64>) {
    let mut blocks: Vec<(f64, f64)> = vec![]; // (start, total)
    for &(t, w) in all {
        match blocks.last_mut() {
            Some((start, total)) if t < *start + 5.0 * H => *total += w,
            _ => blocks.push(((t / H).floor() * H, w)),
        }
    }
    match blocks.last() {
        Some(&(start, total)) if now < start + 5.0 * H => (total, Some(start + 5.0 * H)),
        _ => (0.0, None),
    }
}

fn claude_local() -> Result<Vec<Meter>, String> {
    let now = now_ms();
    let cutoff = SystemTime::now() - Duration::from_secs(8 * 86400);
    let mut logs = LOGS.lock().unwrap();
    let logs = logs.get_or_insert_default();
    let mut files = vec![];
    let mut stack = vec![home().join(".claude/projects")];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = e.path();
            let Ok(meta) = e.metadata() else { continue };
            if meta.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "jsonl")
                && let Ok(t) = meta.modified()
                && t > cutoff
            {
                files.push((p, t, meta.len()));
            }
        }
    }
    logs.retain(|p, _| files.iter().any(|(f, ..)| f == p));
    for (p, t, len) in files {
        if !logs.get(&p).is_some_and(|(pt, pl, _)| *pt == t && *pl == len) {
            let entries = parse_log(&p);
            logs.insert(p, (t, len, entries));
        }
    }
    let mut all: Vec<(f64, f64)> = logs.values().flat_map(|(_, _, e)| e.iter().copied()).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (t5, resets) = current_block(&all, now);
    let t7 = all.iter().filter(|(t, _)| *t > now - 7.0 * DAY && *t <= now).map(|e| e.1).sum();
    Ok(vec![amount("tokens_5h", "5h", t5, "tokens", resets), amount("tokens_7d", "7 days", t7, "tokens", None)])
}

// ---- Cursor and Antigravity: the sign-in each app keeps (CodexBar's approach). ----

/// The claims of a JWT (unverified: only to read `sub` / `exp` of the user's own token).
fn jwt_claims(token: &str) -> Option<Value> {
    let b = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(token.split('.').nth(1)?.trim_end_matches('=')).ok()?;
    serde_json::from_slice(&b).ok()
}

/// One value of a VS Code-style `ItemTable` (Cursor's state.vscdb), read-only, with the SQLite
/// that ships with Windows (winsqlite3.dll): no bundled database library for one query.
fn vscdb_get(db: &Path, key: &str) -> Option<String> {
    use std::ffi::{CString, c_char, c_int, c_void};
    #[link(name = "winsqlite3", kind = "raw-dylib")]
    unsafe extern "system" {
        fn sqlite3_open_v2(file: *const c_char, db: *mut *mut c_void, flags: c_int, vfs: *const c_char) -> c_int;
        fn sqlite3_prepare_v2(db: *mut c_void, sql: *const c_char, n: c_int, st: *mut *mut c_void, tail: *mut *const c_char) -> c_int;
        fn sqlite3_bind_text(st: *mut c_void, i: c_int, s: *const c_char, n: c_int, free: isize) -> c_int;
        fn sqlite3_step(st: *mut c_void) -> c_int;
        fn sqlite3_column_text(st: *mut c_void, i: c_int) -> *const u8;
        fn sqlite3_column_bytes(st: *mut c_void, i: c_int) -> c_int;
        fn sqlite3_finalize(st: *mut c_void) -> c_int;
        fn sqlite3_close(db: *mut c_void) -> c_int;
    }
    const READONLY: c_int = 1;
    const ROW: c_int = 100;
    const TRANSIENT: isize = -1;
    let file = CString::new(db.to_str()?).ok()?;
    let sql = CString::new("SELECT value FROM ItemTable WHERE key = ?1 LIMIT 1").ok()?;
    let k = CString::new(key).ok()?;
    unsafe {
        let mut h = std::ptr::null_mut();
        if sqlite3_open_v2(file.as_ptr(), &mut h, READONLY, std::ptr::null()) != 0 {
            sqlite3_close(h);
            return None;
        }
        let mut st = std::ptr::null_mut();
        let mut out = None;
        if sqlite3_prepare_v2(h, sql.as_ptr(), -1, &mut st, std::ptr::null_mut()) == 0 {
            sqlite3_bind_text(st, 1, k.as_ptr(), -1, TRANSIENT);
            if sqlite3_step(st) == ROW {
                let (p, n) = (sqlite3_column_text(st, 0), sqlite3_column_bytes(st, 0));
                if !p.is_null() {
                    out = String::from_utf8(std::slice::from_raw_parts(p, n as usize).to_vec()).ok();
                }
            }
            sqlite3_finalize(st);
        }
        sqlite3_close(h);
        out
    }
}

/// A sign-in-backed JSON call: a 401/403 means the app has to renew its sign-in.
fn signed_json(r: Result<ureq::http::Response<ureq::Body>, ureq::Error>, app: &str) -> Result<Value, String> {
    r.map_err(|e| match e {
        ureq::Error::StatusCode(401 | 403) => format!("{app} sign-in expired: open {app} to refresh it"),
        ureq::Error::StatusCode(c) => format!("{app} usage API error ({c})"),
        _ => format!("Couldn't reach {app}'s usage API"),
    })?
    .body_mut()
    .read_json()
    .map_err(|_| format!("Unexpected {app} usage response"))
}

/// Cursor's plan: the token the Cursor app keeps in state.vscdb, sent as the session cookie
/// cursor.com's dashboard uses. Never refreshed here (Cursor renews it while it runs).
fn cursor() -> Result<Vec<Meter>, String> {
    let no = || "Cursor isn't signed in on this PC: sign in in the Cursor app".to_string();
    let db = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(r"Cursor\User\globalStorage\state.vscdb");
    let token = vscdb_get(&db, "cursorAuth/accessToken").ok_or_else(no)?;
    let token = token.trim_matches('"');
    let claims = jwt_claims(token).ok_or_else(no)?;
    if claims["exp"].as_f64().is_some_and(|e| e * 1000.0 < now_ms() + 60_000.0) {
        return Err("Cursor sign-in expired: open Cursor to refresh it".into());
    }
    // `sub` is "auth0|user_…": the cookie wants the last part.
    let user = claims["sub"].as_str().and_then(|s| s.rsplit('|').next()).ok_or_else(no)?;
    let cookie = format!("WorkosCursorSessionToken={user}%3A%3A{token}");
    let body = signed_json(ureq::get("https://cursor.com/api/usage-summary").header("Cookie", &cookie).header("Accept", "application/json").call(), "Cursor")?;
    let m = cursor_meters(&body);
    if m.is_empty() { Err("Cursor reported no plan usage".into()) } else { Ok(m) }
}

/// usage-summary → meters: the "Total" headline (`totalPercentUsed`, else used / limit in cents),
/// then Auto and API; all reset at the end of the billing cycle. Percent fields are already 0–100.
fn cursor_meters(body: &Value) -> Vec<Meter> {
    let resets = body["billingCycleEnd"].as_str().and_then(parse_time);
    let plan = &body["individualUsage"]["plan"];
    let ratio = || {
        let (u, l) = (plan["used"].as_f64()?, plan["limit"].as_f64()?);
        (l > 0.0).then(|| u / l * 100.0)
    };
    let all = [
        ("cursor_plan", "Plan", plan["totalPercentUsed"].as_f64().or_else(ratio)),
        ("cursor_auto", "Auto", plan["autoPercentUsed"].as_f64()),
        ("cursor_api", "API", plan["apiPercentUsed"].as_f64()),
    ];
    all.into_iter().filter_map(|(id, label, v)| Some(pct(id, label, v?.clamp(0.0, 100.0), resets))).collect()
}

/// Antigravity's quota: the Google sign-in it keeps in Credential Manager ("gemini:antigravity"),
/// against the Cloud Code quota API. Never refreshed here: Antigravity renews the token while it
/// runs, so this works while it's open (and for about an hour after).
fn antigravity() -> Result<Vec<Meter>, String> {
    let no = || "Antigravity isn't signed in on this PC".to_string();
    let c: Value = serde_json::from_str(&cred_read("gemini:antigravity").ok_or_else(no)?).map_err(|_| no())?;
    let token = c["token"]["access_token"].as_str().ok_or_else(no)?;
    if c["token"]["expiry"].as_str().and_then(parse_time).is_some_and(|t| t < now_ms() + 60_000.0) {
        return Err("Antigravity sign-in expired: open Antigravity to refresh it".into());
    }
    let auth = format!("Bearer {token}");
    let post = |url: &str, body: Value| signed_json(ureq::post(url).header("Authorization", &auth).header("User-Agent", "antigravity/hub/2.9.1 windows/amd64").send_json(body), "Antigravity");
    let meta = json!({ "ideType": "ANTIGRAVITY", "platform": "PLATFORM_UNSPECIFIED", "pluginType": "GEMINI" });
    let lc = post("https://cloudcode-pa.googleapis.com/v1internal:loadCodeAssist", json!({ "metadata": meta }))?;
    let p = &lc["cloudaicompanionProject"];
    let body = p.as_str().or(p["id"].as_str()).map_or(json!({}), |id| json!({ "project": id }));
    if let Ok(q) = post("https://daily-cloudcode-pa.googleapis.com/v1internal:retrieveUserQuotaSummary", body.clone()) {
        let m = antigravity_summary(&q);
        if !m.is_empty() {
            return Ok(m);
        }
    }
    let m = antigravity_buckets(&post("https://cloudcode-pa.googleapis.com/v1internal:retrieveUserQuota", body)?);
    if m.is_empty() { Err("Antigravity reported no limits".into()) } else { Ok(m) }
}

/// ISO-8601 or epoch seconds.
fn reset_of(v: &Value) -> Option<f64> {
    v.as_str().and_then(parse_time).or_else(|| v.as_f64().map(|s| s * 1000.0))
}

/// retrieveUserQuotaSummary: groups ("Gemini Models", "Claude and GPT models") of buckets
/// (5 h, weekly), each with `remaining.remainingFraction`.
fn antigravity_summary(q: &Value) -> Vec<Meter> {
    let mut m = Vec::new();
    for g in q["groups"].as_array().into_iter().flatten() {
        for b in g["buckets"].as_array().into_iter().flatten() {
            let Some(f) = b["remaining"]["remainingFraction"].as_f64().filter(|_| b["disabled"].as_bool() != Some(true)) else { continue };
            let what = b["displayName"].as_str().or(b["window"].as_str()).unwrap_or("");
            let label = [g["displayName"].as_str().unwrap_or(""), what].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
            let id = b["bucketId"].as_str().unwrap_or(&label).to_owned();
            m.push(pct(&id, &label, (100.0 - f * 100.0).clamp(0.0, 100.0), reset_of(&b["resetTime"])));
        }
    }
    m
}

/// retrieveUserQuota: one bucket per model; the four most used.
fn antigravity_buckets(q: &Value) -> Vec<Meter> {
    let mut m: Vec<Meter> = q["buckets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|b| {
            let id = b["modelId"].as_str()?;
            Some(pct(id, id, (100.0 - b["remainingFraction"].as_f64()? * 100.0).clamp(0.0, 100.0), reset_of(&b["resetTime"])))
        })
        .collect();
    m.sort_by(|a, b| b.percent.partial_cmp(&a.percent).unwrap_or(std::cmp::Ordering::Equal));
    m.dedup_by(|a, b| a.id == b.id);
    m.truncate(4);
    m
}

// ---- Admin cost APIs. ----

fn get_json(req: ureq::RequestBuilder<ureq::typestate::WithoutBody>) -> Result<Value, String> {
    req.header("User-Agent", "lumbak")
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(401 | 403) => "The API key was rejected".into(),
            ureq::Error::StatusCode(c) => format!("API error ({c})"),
            _ => "Couldn't reach the API".to_string(),
        })?
        .body_mut()
        .read_json()
        .map_err(|_| "Unexpected API response".to_string())
}

/// Sum of `results[].<field>` over all `data[]` buckets; a JSON number or numeric string.
fn sum_results(body: &Value, field: impl Fn(&Value) -> &Value) -> f64 {
    let num = |v: &Value| v.as_f64().or_else(|| v.as_str()?.parse().ok());
    body["data"].as_array().into_iter().flatten().flat_map(|d| d["results"].as_array().into_iter().flatten()).filter_map(|r| num(field(r))).sum()
}

/// Month-to-date spend from the Admin cost report.
/// Assumption (per the docs): `data[]` are daily buckets, each with `results[]` whose `amount`
/// is a decimal string in cents of `currency` (USD), so the sum is divided by 100.
fn anthropic_cost() -> Result<Vec<Meter>, String> {
    let key = secret_get("anthropic_admin").ok_or("Add an Admin API key")?;
    let now = now_ms();
    let url = format!(
        "https://api.anthropic.com/v1/organizations/cost_report?starting_at={}&ending_at={}&limit=31",
        rfc3339(month_start(now)),
        rfc3339(now)
    );
    let body = get_json(ureq::get(&url).header("x-api-key", &key).header("anthropic-version", "2023-06-01"))?;
    let cents = sum_results(&body, |r| &r["amount"]);
    Ok(vec![amount("cost_month", "This month", cents / 100.0, "usd", None)])
}

/// Month-to-date spend from the OpenAI organization costs API (`amount.value`, USD).
fn openai_cost() -> Result<Vec<Meter>, String> {
    let key = secret_get("openai_admin").ok_or("Add an Admin API key")?;
    let url = format!("https://api.openai.com/v1/organization/costs?start_time={}&limit=31", (month_start(now_ms()) / 1000.0) as i64);
    let body = get_json(ureq::get(&url).header("Authorization", &format!("Bearer {key}")))?;
    Ok(vec![amount("cost_month", "This month", sum_results(&body, |r| &r["amount"]["value"]), "usd", None)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_and_antigravity() {
        let c = cursor_meters(&json!({"billingCycleEnd": "2026-12-01T00:00:00.000Z", "individualUsage": {"plan": {"used": 500, "limit": 2000, "autoPercentUsed": 12.5}}}));
        assert_eq!(c.iter().map(|m| (m.id.as_str(), m.percent.unwrap())).collect::<Vec<_>>(), [("cursor_plan", 25.0), ("cursor_auto", 12.5)]);
        assert!(c[0].resets.is_some());
        let q = json!({"groups": [{"displayName": "Gemini Models", "buckets": [
            {"bucketId": "g5", "displayName": "5 hours", "remaining": {"remainingFraction": 0.25}, "resetTime": "2026-11-28T18:00:00Z"},
            {"bucketId": "off", "disabled": true, "remaining": {"remainingFraction": 1.0}}]}]});
        let s = antigravity_summary(&q);
        assert_eq!((s.len(), s[0].label.as_str(), s[0].percent), (1, "Gemini Models · 5 hours", Some(75.0)));
        let jwt = format!("x.{}.y", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(r#"{"sub":"auth0|user_1","exp":1}"#));
        assert_eq!(jwt_claims(&jwt).unwrap()["sub"], "auth0|user_1");
        // Windows' own SQLite answers (no such file: None, not a crash).
        assert_eq!(vscdb_get(Path::new(r"C:\no\such.vscdb"), "k"), None);
    }

    #[test]
    fn parse_time() {
        assert_eq!(super::parse_time("1970-01-01T00:00:00Z"), Some(0.0));
        assert_eq!(super::parse_time("2026-11-27T15:30:00.123456+01:00"), Some(1795789800000.0));
    }

    #[test]
    fn month() {
        let now = super::parse_time("2026-11-27T15:30:00Z").unwrap();
        assert_eq!(super::rfc3339(super::month_start(now)), "2026-11-01T00:00:00Z");
        assert_eq!(super::rfc3339(now), "2026-11-27T15:30:00Z");
    }

    #[test]
    fn block() {
        let h = super::H;
        // 10:20 and 12:00 share the 10:00-15:00 block; 16:10 opens a new one.
        let all = [(10.0 * h + 20.0 * 60_000.0, 5.0), (12.0 * h, 7.0), (16.0 * h + 10.0 * 60_000.0, 3.0)];
        assert_eq!(super::current_block(&all[..2], 13.0 * h), (12.0, Some(15.0 * h)));
        assert_eq!(super::current_block(&all[..2], 15.0 * h), (0.0, None));
        assert_eq!(super::current_block(&all, 17.0 * h), (3.0, Some(21.0 * h)));
        assert_eq!(super::current_block(&[], 17.0 * h), (0.0, None));
    }
}
