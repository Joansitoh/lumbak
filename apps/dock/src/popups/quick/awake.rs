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
    pop_empty: super::never,
    pop_opts: true,
};

fn fill(ui: &QuickSheet, o: &Opts, _raw: &Value, _es: bool, _st: &mut dyn Any) {
    ui.set_awake(AwakeData { text: o.str("text").into() });
}
