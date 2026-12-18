//! The peripheral battery in the quick editor (ui/quick/peripherals.slint): its options into
//! `PeripheralsData`. Everything goes through the editor's generic setters, checked against its
//! options.json (widgets/peripherals.rs).
use super::Port;
use crate::ui::{PeripheralsData, QuickSheet};
use crate::widgets::schema::Opts;
use serde_json::Value;
use std::any::Any;

pub(super) const PORT: Port = Port {
    kind: "peripherals",
    schema: crate::widgets::schemas::peripherals,
    migrate: super::as_is,
    state: super::stateless,
    fill,
    act: super::no_act,
    tick: super::idle,
    pop_empty,
    pop_opts: true,
};

fn fill(ui: &QuickSheet, o: &Opts, _raw: &Value, _es: bool, _st: &mut dyn Any) {
    let h = o.obj("hover");
    ui.set_peripherals(PeripheralsData { show_value: o.flag("showValue"), only_low: o.flag("onlyLow"), devices: h.flag("devices"), link: h.flag("link") });
}

/// Both parts off: no panel (peripherals/index.ts `popEmpty`).
fn pop_empty(o: &Opts) -> bool {
    let h = o.obj("hover");
    !h.flag("devices") && !h.flag("link")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn empty_panel() {
        let schema = crate::widgets::schemas::peripherals();
        assert!(!pop_empty(&schema.read(&json!({}))));
        assert!(!pop_empty(&schema.read(&json!({ "hover": { "devices": false } }))));
        assert!(pop_empty(&schema.read(&json!({ "hover": { "devices": false, "link": false } }))));
    }
}
