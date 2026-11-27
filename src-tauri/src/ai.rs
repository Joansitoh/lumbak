//! AI usage for the dock widget: Claude (the account's usage API, with the token Claude Code
//! keeps), local token counts from Claude Code's logs, Codex (the rate limits its CLI writes
//! into its session logs) and the Anthropic / OpenAI admin cost APIs.
use crate::secrets::secret_get;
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
    id: String,
    label: String,
    /// 0-100, only when the source reports a real limit.
    percent: Option<f64>,
    value: Option<f64>,
    unit: Option<&'static str>,
    /// Unix ms.
    resets: Option<f64>,
}

#[derive(Serialize, Clone)]
pub struct Provider {
    source: String,
    name: &'static str,
    meters: Vec<Meter>,
    error: Option<String>,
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

#[tauri::command]
pub async fn ai_usage(sources: Vec<String>) -> Vec<Provider> {
    let mut out = Vec::with_capacity(sources.len());
    for s in sources {
        let s2 = s.clone();
        out.push(tauri::async_runtime::spawn_blocking(move || one(&s2)).await.unwrap_or_else(|_| provider(&s, Err("Internal error".into()))));
    }
    out
}

fn provider(source: &str, r: Result<Vec<Meter>, String>) -> Provider {
    let name = match source {
        "claude_cli" | "claude_local" => "Claude",
        "codex_local" => "Codex",
        "anthropic_admin" => "Anthropic API",
        "openai_admin" => "OpenAI API",
        _ => "Unknown",
    };
    let (meters, error) = match r {
        Ok(m) => (m, None),
        Err(e) => (vec![], Some(e)),
    };
    Provider { source: source.into(), name, meters, error }
}

fn one(source: &str) -> Provider {
    let cached = matches!(source, "claude_cli" | "anthropic_admin" | "openai_admin");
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
    let names = [("five_hour", "5h"), ("seven_day", "Weekly"), ("seven_day_opus", "Weekly Opus"), ("seven_day_sonnet", "Weekly Sonnet")];
    Ok(names
        .iter()
        .filter_map(|(k, label)| {
            let w = &body[k];
            Some(pct(k, label, w["utilization"].as_f64()?, w["resets_at"].as_str().and_then(parse_time)))
        })
        .collect())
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

fn codex() -> Result<Vec<Meter>, String> {
    let root = std::env::var_os("CODEX_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".codex"));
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
            let label = match w["window_minutes"].as_f64().unwrap_or(0.0) as i64 {
                0 => "Limit".into(),
                m if m >= 10_000 => "Weekly".into(),
                m if m % 60 == 0 => format!("{}h", m / 60),
                m => format!("{m}min"),
            };
            let resets = w["resets_at"]
                .as_f64()
                .map(|s| s * 1000.0)
                .or_else(|| w["resets_in_seconds"].as_f64().map(|s| seen + s * 1000.0));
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
