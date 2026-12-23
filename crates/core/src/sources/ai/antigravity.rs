//! Antigravity's quota: the Google sign-in its command line (`agy`) keeps in a file, or the app in
//! Credential Manager, against the Cloud Code quota API. That token lasts an hour: later, `agy` (if
//! it's installed) renews its own and says the usage itself.
use super::*;

pub static SOURCE: Source = Source {
    id: "antigravity",
    name: "Antigravity",
    plan: true,
    color: 0x3186ff,
    colored: true,
    logo: "M21.751 22.607c1.34 1.005 3.35.335 1.508-1.508C17.73 15.74 18.904 1 12.037 1 5.17 1 6.342 15.74.815 21.1c-2.01 2.009.167 2.511 1.507 1.506 5.192-3.517 4.857-9.714 9.715-9.714 4.857 0 4.522 6.197 9.714 9.715z",
    auth: Auth::Cli(&CLI),
    every: 300,
    fetch,
    account,
};

static CLI: login::Cli = login::Cli {
    app: "Antigravity CLI",
    exe: "agy",
    winget: "Google.AntigravityCLI",
    login: &["acp", "--login"],
    logout: &["logout"],
    // It has no folder of its own to set: an account's is a whole home.
    home: ("USERPROFILE", ""),
    // As in a remote session: it prints a link whose page gives a code, instead of waiting for a
    // browser of its own, and keeps the sign-in in its file.
    env: &[("SSH_CONNECTION", "127.0.0.1 0 127.0.0.1 0"), ("AGY_CLI_DISABLE_AUTO_UPDATE", "true")],
    hosts: &["accounts.google.com"],
    opens: false,
    paste: true,
};

fn kept(id: &str) -> Option<Value> {
    let app = || serde_json::from_str(&cred_read("gemini:antigravity")?).ok();
    json_file(&CLI.home(id).join(".gemini/antigravity-cli/antigravity-oauth-token")).or_else(|| (!own(id)).then(app).flatten())
}

fn account(id: &str) -> Option<String> {
    who(kept(id)?["id_token_email"].as_str(), None)
}

fn fetch(id: &str) -> Got {
    let kept = kept(id);
    let over = if kept.is_some() { Fail::Expired } else { Fail::SignedOut };
    if let Some(c) = &kept
        && let Some(token) = c["token"]["access_token"].as_str()
        && when(&c["token"]["expiry"]).is_none_or(|t| t > now_ms() + 60_000.0)
    {
        return api(token);
    }
    if !CLI.installed() || (own(id) && kept.is_none()) {
        return Err(over);
    }
    let said = CLI.ask(id, &["usage", "--json"], Duration::from_secs(30)).ok_or(over)?;
    let said: Value = serde_json::from_str(&said).map_err(|_| Fail::Unexpected)?;
    meters(&said["command"]["data"]["groups"])
}

fn api(token: &str) -> Got {
    let auth = format!("Bearer {token}");
    let ask = |url: &str, body: Value| post(url, &[("Authorization", &auth), ("User-Agent", "antigravity/hub/2.9.1 windows/amd64")], &body);
    let body = project(&ask(LOAD, json!({ "metadata": { "ideType": "ANTIGRAVITY", "platform": "PLATFORM_UNSPECIFIED", "pluginType": "GEMINI" } }))?);
    meters(&ask("https://daily-cloudcode-pa.googleapis.com/v1internal:retrieveUserQuotaSummary", body)?["groups"])
}

// Gemini CLI's too (gemini.rs).
pub(super) const LOAD: &str = "https://cloudcode-pa.googleapis.com/v1internal:loadCodeAssist";

/// What the quota is asked with: the account's project, from [`LOAD`]'s answer.
pub(super) fn project(load: &Value) -> Value {
    let p = &load["cloudaicompanionProject"];
    p.as_str().or(p["id"].as_str()).map_or(json!({}), |id| json!({ "project": id }))
}

/// The limits each group of models shares ("Gemini Models", "Claude and GPT models"): its 5 h and
/// its week, from the API or, with other names, from `agy usage --json`.
fn meters(groups: &Value) -> Got {
    let mut out = vec![];
    for g in groups.as_array().into_iter().flatten() {
        let name = g["displayName"].as_str().or(g["name"].as_str()).unwrap_or("");
        let name = name.trim_end_matches(" Models").trim_end_matches(" models").replace(" and ", "/");
        let mut of: Vec<Meter> = g["buckets"].as_array().into_iter().flatten().filter_map(|b| bucket(b, &name)).collect();
        of.sort_by_key(|m| !m.id.starts_with("five_hour"));
        out.extend(of.into_iter().map(Some));
    }
    some(out)
}

fn bucket(b: &Value, group: &str) -> Option<Meter> {
    if b["disabled"] == true {
        return None;
    }
    // Its epoch 0: a window that hasn't started.
    let resets = when(&b["resetTime"]).or_else(|| when(&b["reset_time"])).filter(|t| *t > 0.0);
    let left = [&b["remainingFraction"], &b["remaining"]["remainingFraction"], &b["remaining_fraction"]].into_iter().find_map(num);
    // Google leaves zeros out: with a reset and nothing said, nothing is left.
    let used = 100.0 - left.or(resets.map(|_| 0.0))? * 100.0;
    let key = group.to_lowercase();
    Some(match b["window"].as_str() {
        Some("weekly") => pct(&format!("seven_day_{key}"), &format!("Weekly {group}"), used, resets),
        Some("5h") => pct(&format!("five_hour_{key}"), &format!("5h {group}"), used, resets),
        _ => {
            let what = b["displayName"].as_str().or(b["name"].as_str()).unwrap_or("");
            pct(b["bucketId"].as_str().or(b["id"].as_str()).unwrap_or(what), &format!("{group} · {what}"), used, resets)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::super::tests::is;
    use super::*;

    #[test]
    fn groups_from_the_api_and_from_agy() {
        // As the API says it (Dec 2026).
        let q = json!([
            {"displayName": "Gemini Models", "buckets": [{"bucketId": "gemini-weekly", "displayName": "Weekly Limit Remaining", "window": "weekly", "resetTime": "2026-12-28T11:23:13Z", "remainingFraction": 0.25}]},
            {"displayName": "Claude and GPT models", "buckets": [
                {"bucketId": "3p-weekly", "window": "weekly", "remainingFraction": 1},
                {"bucketId": "3p-5h", "window": "5h", "resetTime": "2026-12-23T18:00:00Z"},
                {"bucketId": "off", "window": "5h", "disabled": true, "remainingFraction": 1}]}]);
        is(meters(&q), &[("seven_day_gemini", 75.0), ("five_hour_claude/gpt", 100.0), ("seven_day_claude/gpt", 0.0)]);
        let labels: Vec<_> = meters(&q).unwrap().into_iter().map(|m| m.label).collect();
        assert_eq!(labels, ["Weekly Gemini", "5h Claude/GPT", "Weekly Claude/GPT"]);
        let v = json!([{"name": "Gemini Models", "buckets": [{"id": "gemini-weekly", "name": "Weekly Limit Remaining", "window": "weekly", "remaining_fraction": 0.9, "reset_time": "1970-01-01T00:00:00Z"}]}]);
        assert_eq!(meters(&v).unwrap()[0].resets, None);
        is(meters(&v), &[("seven_day_gemini", 10.0)]);
        assert_eq!(meters(&json!([])).err(), Some(Fail::Empty));
    }
}
