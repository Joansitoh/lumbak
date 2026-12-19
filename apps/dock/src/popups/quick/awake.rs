//! Keep awake in the quick editor (ui/quick/awake.slint): its options into `AwakeData`, its Widget and
//! Panel tabs. Everything goes through the editor's generic setters, checked against its
//! options.json (widgets/awake.rs).
use super::Port;
use crate::ui::{AwakeData, QuickSheet};
use crate::widgets::schema::Opts;
use serde_json::Value;
use std::any::Any;

pub(super) const PORT: Port = Port {
    kind: "awake",
    schema: crate::widgets::schemas::awake,
    migrate: super::as_is,
    state: super::stateless,
    fill,
    act: super::no_act,
    tick: super::idle,
    pop_empty,
    pop_opts: true,
};

fn fill(ui: &QuickSheet, o: &Opts, raw: &Value, _es: bool, _st: &mut dyn Any) {
    let h = o.obj("hover");
    ui.set_awake(AwakeData {
        time: o.pick("time") as i32,
        click: o.pick("click") as i32,
        pop_click: raw.get("popClick").and_then(Value::as_bool) == Some(true),
        status: h.flag("status"),
        durations: h.flag("durations"),
        until: h.flag("until"),
        screen: h.flag("screen"),
        link: h.flag("link"),
    });
}

/// Every part off: no panel.
fn pop_empty(o: &Opts) -> bool {
    let h = o.obj("hover");
    !["status", "durations", "until", "screen", "link"].iter().any(|k| h.flag(k))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn empty_panel() {
        let schema = crate::widgets::schemas::awake();
        assert!(!pop_empty(&schema.read(&json!({}))));
        assert!(!pop_empty(&schema.read(&json!({ "hover": { "status": false, "durations": false, "until": false, "screen": false } }))));
        assert!(pop_empty(&schema.read(&json!({ "hover": { "status": false, "durations": false, "until": false, "screen": false, "link": false } }))));
    }
}
