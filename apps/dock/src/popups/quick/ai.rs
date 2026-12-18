//! "AI usage" in the quick editor (ui/quick/ai.slint): its options into `AiData`, old saves brought
//! up to date (ai/index.ts `migrate`), and what is its own (Settings.svelte, PopSettings.svelte,
//! Emphasis.svelte): the providers list (pick, order, add, remove), which ones the widget and the
//! panel each show, "% used / % left" per provider, and an API's Admin key, which goes to Windows'
//! Credential Manager (lumbak_core `secrets`, as Settings' SecretField) and never into the options.
//! The rest goes through the editor's generic setters, checked against its options.json
//! (widgets/ai.rs).
use super::{Port, sync};
use crate::ui::{AiData, AiLook, AiProv, AiRow, QuickSheet};
use crate::widgets::schema::Opts;
use lumbak_core::secrets::{secret_has, secret_set};
use serde_json::{Map, Value, json};
use slint::{ModelRc, VecModel};
use std::any::Any;
use std::collections::HashMap;
use std::rc::Rc;

pub(super) const PORT: Port = Port {
    kind: "ai",
    schema: crate::widgets::schemas::ai,
    migrate,
    state,
    fill,
    act,
    tick: super::idle,
    pop_empty: super::never,
    pop_opts: true,
};

/// The providers Settings offers, in its order (Settings.svelte `SOURCES`, ai.slint `AiSources`).
const SOURCES: [&str; 7] = ["claude_cli", "claude_local", "codex_local", "cursor", "antigravity", "anthropic_admin", "openai_admin"];
/// The ones that read an API's spend with an Admin key (the secret is named after the provider).
const ADMIN: [&str; 2] = ["anthropic_admin", "openai_admin"];

/// What the AI widget keeps while its editor is open.
struct State {
    /// Whether each Admin key is saved, asked once (the key itself never comes back).
    saved: HashMap<String, bool>,
    /// The lists' rows, updated in place (a key being typed stays as the rest changes).
    rows: Rc<VecModel<AiRow>>,
    card_emph: Rc<VecModel<AiProv>>,
    provs: Rc<VecModel<AiProv>>,
    pop_emph: Rc<VecModel<AiProv>>,
}

fn state() -> Box<dyn Any> {
    Box::new(State {
        saved: HashMap::new(),
        rows: Rc::new(VecModel::default()),
        card_emph: Rc::new(VecModel::default()),
        provs: Rc::new(VecModel::default()),
        pop_emph: Rc::new(VecModel::default()),
    })
}

/// A provider's index in [`SOURCES`] (-1: none of them).
fn pick(src: &str) -> i32 {
    SOURCES.iter().position(|s| *s == src).map_or(-1, |i| i as i32)
}

/// `v` without repeats, in its order.
fn unique<'a>(v: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    let mut out: Vec<&str> = Vec::new();
    for s in v {
        if !out.contains(&s) {
            out.push(s);
        }
    }
    out
}

/// This provider shows what is left (index.ts `isLeft`).
fn is_left(l: &Opts, src: &str) -> bool {
    (l.str("emphasis") == "remaining") != l.strings("flip").contains(&src)
}

/// Whose "% used / % left" a look decides (Emphasis.svelte's `sources`): the configured providers
/// it shows, once each.
fn emph_of<'a>(sources: &[&'a str], hide: &[&str]) -> Vec<&'a str> {
    unique(sources.iter().copied().filter(|s| !hide.contains(s)))
}

/// A look's options; `emph`: its "Show for" rows.
fn look(l: &Opts, emph: ModelRc<AiProv>) -> AiLook {
    AiLook {
        emphasis: l.pick("emphasis") as i32,
        emph,
        show_logo: l.flag("showLogo"),
        show_names: l.flag("showNames"),
        show_pct: l.flag("showPct"),
        show_reset: l.flag("showReset"),
        reset_style: l.pick("resetStyle") as i32,
        meters: l.pick("meters") as i32,
        color: l.pick("color") as i32,
        warn_at: l.num("warnAt"),
        crit_at: l.num("critAt"),
    }
}

/// Emphasis.svelte's rows: one per provider when there are several, else none (one "Show" row).
fn emph_rows(l: &Opts, all: &[&str]) -> Vec<AiProv> {
    if all.len() < 2 {
        return Vec::new();
    }
    all.iter().map(|s| AiProv { src: (*s).into(), pick: pick(s), on: is_left(l, s) }).collect()
}

fn fill(ui: &QuickSheet, o: &Opts, _raw: &Value, _es: bool, st: &mut dyn Any) {
    let Some(st) = st.downcast_mut::<State>() else { return };
    let h = o.obj("hover");
    let sources = o.strings("sources");
    let hide = o.strings("hide");
    let pop_hide = h.strings("hide");
    let last = sources.len().checked_sub(1);
    let mut rows = Vec::with_capacity(sources.len());
    for (i, s) in sources.iter().enumerate() {
        let admin = ADMIN.contains(s);
        let saved = admin && *st.saved.entry((*s).to_owned()).or_insert_with(|| secret_has((*s).to_owned()));
        rows.push(AiRow { src: (*s).into(), pick: pick(s), shown: !hide.contains(s), first: i == 0, last: Some(i) == last, admin, saved });
    }
    sync(&st.rows, rows);
    let all = unique(sources.iter().copied());
    sync(&st.card_emph, emph_rows(o, &emph_of(&sources, &hide)));
    sync(&st.provs, all.iter().map(|s| AiProv { src: (*s).into(), pick: pick(s), on: !pop_hide.contains(s) }).collect());
    sync(&st.pop_emph, emph_rows(&h, &emph_of(&sources, &pop_hide)));
    ui.set_ai(AiData {
        rows: ModelRc::from(st.rows.clone()),
        format: o.pick("format") as i32,
        card: look(o, ModelRc::from(st.card_emph.clone())),
        provs: ModelRc::from(st.provs.clone()),
        pop: look(&h, ModelRc::from(st.pop_emph.clone())),
        bars: h.flag("bars"),
        mark: h.flag("mark"),
        pace: h.flag("pace"),
        errors: h.flag("errors"),
        updated: h.flag("updated"),
        compact: h.flag("compact"),
        width: h.num("width"),
    });
}

/// A string list option, owned.
fn owned(l: &Opts, k: &str) -> Vec<String> {
    l.strings(k).into_iter().map(str::to_owned).collect()
}

/// Shows `src` used or left; when every provider agrees, `emphasis` says it and `flip` empties
/// (index.ts `setLeft`). Writes `<prefix>emphasis` and `<prefix>flip`.
fn set_left(opts: &mut Value, l: &Opts, prefix: &str, all: &[&str], src: &str, left: bool) {
    let want: Vec<bool> = all.iter().map(|s| if *s == src { left } else { is_left(l, s) }).collect();
    let mut remaining = l.str("emphasis") == "remaining";
    if let Some(&first) = want.first()
        && want.iter().all(|w| *w == first)
    {
        remaining = first;
    }
    let flip: Vec<&str> = all.iter().zip(&want).filter(|(_, w)| **w != remaining).map(|(s, _)| *s).collect();
    super::set_path(opts, &format!("{prefix}emphasis"), json!(if remaining { "remaining" } else { "used" }));
    super::set_path(opts, &format!("{prefix}flip"), json!(flip));
}

/// `Quick.act` (ai.slint):
/// - "src": provider `i` becomes `SOURCES[v]`; "move": provider `i` goes `v` (-1 up, 1 down);
///   "remove": provider `i` goes; "add": the first provider not there yet (Settings.svelte `add`);
/// - "shown": `text` shown (`i` 1) or not in the widget (`v` 0, `hide`) or the panel (`v` 1,
///   `hover.hide`);
/// - "emphasis": one "Show" for all (`i`: 0 used, 1 left) of the widget (`v` 0) or the panel (1);
///   "left": provider `text` shows what's left (`i` 1) or used, there;
/// - "key": provider `i`'s Admin key saved (`v` 1, the key in `text`) or removed (`v` 0): Windows'
///   Credential Manager, not the options (nothing to write).
fn act(opts: &mut Value, o: &Opts, name: &str, i: i32, v: i32, text: &str, st: &mut dyn Any) -> Option<bool> {
    let mut sources = owned(o, "sources");
    let at = usize::try_from(i).ok();
    match name {
        "src" => {
            let src = *SOURCES.get(usize::try_from(v).ok()?)?;
            *sources.get_mut(at?)? = src.to_owned();
        }
        "move" => {
            let at = at?;
            let to = at.checked_add_signed(v as isize)?;
            if at >= sources.len() || to >= sources.len() {
                return None;
            }
            sources.swap(at, to);
        }
        "remove" => {
            let at = at?;
            if at >= sources.len() {
                return None;
            }
            sources.remove(at);
        }
        "add" => {
            let next = SOURCES.into_iter().find(|s| !sources.iter().any(|x| x == s)).unwrap_or(SOURCES[0]);
            sources.push(next.to_owned());
        }
        "shown" => {
            let path = if v == 1 { "hover.hide" } else { "hide" };
            let mut hide = if v == 1 { owned(&o.obj("hover"), "hide") } else { owned(o, "hide") };
            match hide.iter().position(|x| x == text) {
                Some(k) if i == 1 => _ = hide.remove(k),
                None if i != 1 => hide.push(text.to_owned()),
                _ => return None,
            }
            super::set_path(opts, path, json!(hide));
            return Some(true);
        }
        "emphasis" => {
            let prefix = if v == 1 { "hover." } else { "" };
            super::set_path(opts, &format!("{prefix}emphasis"), json!(if i == 1 { "remaining" } else { "used" }));
            super::set_path(opts, &format!("{prefix}flip"), json!([]));
            return Some(true);
        }
        "left" => {
            let srcs = o.strings("sources");
            let h = o.obj("hover");
            let (prefix, l) = if v == 1 { ("hover.", &h) } else { ("", o) };
            let all = emph_of(&srcs, &l.strings("hide"));
            if !all.contains(&text) {
                return None;
            }
            set_left(opts, l, prefix, &all, text, i == 1);
            return Some(true);
        }
        "key" => {
            let src = sources.get(at?)?.clone();
            if !ADMIN.contains(&src.as_str()) {
                return None;
            }
            let key = (v == 1).then(|| text.trim().to_owned()).filter(|k| !k.is_empty());
            if v == 1 && key.is_none() {
                return None;
            }
            if let Err(e) = secret_set(src.clone(), key) {
                eprintln!("quick editor: the {src} key couldn't be saved: {e}");
            }
            if let Some(st) = st.downcast_mut::<State>() {
                st.saved.insert(src.clone(), secret_has(src));
            }
            return None;
        }
        _ => return None,
    }
    super::set_path(opts, "sources", json!(sources));
    Some(true)
}

/// ai/index.ts `migrate`: v1's switches (`claude`, `codex`, `text`) become `sources`, the panel's
/// old keys (`popBars`, `popReset`, `popMeters`) its own, and it gets its own `emphasis` (it
/// followed the widget's); the widget's old "main" meters are "all" (it draws up to 3).
fn migrate(v: &mut Value) {
    let truthy = |x: Option<&Value>| match x {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    };
    if !v.is_object() {
        *v = Value::Object(Map::new());
    }
    let Some(o) = v.as_object_mut() else { return };
    // v1: { claude: boolean, codex: boolean, text: boolean }.
    if !o.get("sources").is_some_and(Value::is_array) && (o.contains_key("claude") || o.contains_key("codex")) {
        let mut sources = Vec::new();
        if truthy(o.get("claude")) {
            sources.push("claude_cli");
        }
        if truthy(o.get("codex")) {
            sources.push("codex_local");
        }
        let names = o.get("text").filter(|t| !t.is_null()).cloned().unwrap_or(Value::Bool(true));
        *o = Map::new();
        o.insert("sources".into(), json!(sources));
        o.insert("showNames".into(), names);
    }
    if o.get("meters").and_then(Value::as_str) == Some("main") {
        o.insert("meters".into(), json!("all"));
    }
    // Before the split the panel had popBars / popReset / popMeters and followed the widget's
    // emphasis: they seed its own (what it saved itself wins).
    let mut hover = o.get("hover").and_then(Value::as_object).cloned().unwrap_or_default();
    for (old, new) in [("popBars", "bars"), ("popReset", "showReset"), ("popMeters", "meters")] {
        if let Some(x) = o.remove(old)
            && !hover.contains_key(new)
        {
            hover.insert(new.into(), x);
        }
    }
    // Written out (as Settings' normalize does), so a later change of the widget's doesn't follow.
    if !hover.contains_key("emphasis") {
        hover.insert("emphasis".into(), o.get("emphasis").cloned().unwrap_or_else(|| json!("used")));
    }
    o.insert("hover".into(), Value::Object(hover));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn migrated(mut v: Value) -> Value {
        migrate(&mut v);
        let once = v.clone();
        migrate(&mut v);
        assert_eq!(v, once, "a second pass changes nothing");
        v
    }

    fn read(v: &Value) -> Opts<'static> {
        crate::widgets::schemas::ai().read(v)
    }

    #[test]
    fn v1_switches() {
        let v = migrated(json!({"claude": true, "codex": 0, "text": false, "pop": false}));
        assert_eq!(v["sources"], json!(["claude_cli"]));
        assert_eq!(v["showNames"], json!(false));
        // As index.ts: v1's object is replaced whole.
        assert!(v.get("pop").is_none() && v.get("claude").is_none());
        assert_eq!(migrated(json!({"codex": true}))["showNames"], json!(true));
    }

    #[test]
    fn the_panel_gets_its_own_keys() {
        let v = migrated(json!({"sources": ["codex_local"], "emphasis": "remaining", "meters": "main", "popBars": false, "popMeters": "first", "hover": {"meters": "second"}}));
        let h = &v["hover"];
        assert_eq!((h["emphasis"].as_str(), h["bars"].as_bool(), h["meters"].as_str()), (Some("remaining"), Some(false), Some("second")));
        assert_eq!(v["meters"].as_str(), Some("all"));
        assert!(v.get("popBars").is_none() && v.get("popMeters").is_none());
        // Its emphasis stays its own when the widget's changes.
        let mut w = v.clone();
        w["emphasis"] = json!("used");
        migrate(&mut w);
        assert_eq!(w["hover"]["emphasis"], json!("remaining"));
    }

    #[test]
    fn nothing_saved_is_the_defaults() {
        let v = migrated(json!(null));
        let o = read(&v);
        assert_eq!(o.strings("sources"), ["claude_cli", "codex_local"]);
        assert_eq!(o.obj("hover").str("emphasis"), "used");
    }

    #[test]
    fn providers_are_edited_as_settings() {
        let mut v = json!({"sources": ["claude_cli", "codex_local"]});
        let run = |v: &mut Value, name: &str, i: i32, n: i32, text: &str| {
            let o = read(&v.clone());
            let mut st = state();
            act(v, &o, name, i, n, text, st.as_mut())
        };
        assert_eq!(run(&mut v, "add", 0, 0, ""), Some(true));
        assert_eq!(v["sources"], json!(["claude_cli", "codex_local", "claude_local"]));
        run(&mut v, "move", 2, -1, "");
        assert_eq!(v["sources"], json!(["claude_cli", "claude_local", "codex_local"]));
        assert_eq!(run(&mut v, "move", 0, -1, ""), None);
        run(&mut v, "src", 1, 3, "");
        assert_eq!(v["sources"], json!(["claude_cli", "cursor", "codex_local"]));
        run(&mut v, "remove", 0, 0, "");
        assert_eq!(v["sources"], json!(["cursor", "codex_local"]));
        run(&mut v, "shown", 0, 0, "cursor");
        run(&mut v, "shown", 0, 1, "codex_local");
        assert_eq!((&v["hide"], &v["hover"]["hide"]), (&json!(["cursor"]), &json!(["codex_local"])));
        run(&mut v, "shown", 1, 0, "cursor");
        assert_eq!(v["hide"], json!([]));
        // Not an API: it has no key.
        assert_eq!(run(&mut v, "key", 0, 1, "sk-test"), None);
    }

    #[test]
    fn used_or_left_per_provider() {
        let mut v = json!({"sources": ["claude_cli", "codex_local", "cursor"]});
        let run = |v: &mut Value, name: &str, i: i32, text: &str| {
            let o = read(&v.clone());
            act(v, &o, name, i, 0, text, state().as_mut())
        };
        run(&mut v, "left", 1, "codex_local");
        assert_eq!((&v["emphasis"], &v["flip"]), (&json!("used"), &json!(["codex_local"])));
        run(&mut v, "left", 1, "claude_cli");
        run(&mut v, "left", 1, "cursor");
        // All left: said once, no exceptions.
        assert_eq!((&v["emphasis"], &v["flip"]), (&json!("remaining"), &json!([])));
        run(&mut v, "emphasis", 0, "");
        assert_eq!((&v["emphasis"], &v["flip"]), (&json!("used"), &json!([])));
        // A provider the widget hides has no row.
        v["hide"] = json!(["cursor"]);
        assert_eq!(run(&mut v, "left", 1, "cursor"), None);
    }
}
