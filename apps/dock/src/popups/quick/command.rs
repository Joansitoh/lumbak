//! Command in the quick editor (ui/quick/command.slint): its options into `CommandData`, its Widget and
//! Panel tabs. Everything goes through the editor's generic setters, checked against its
//! options.json (widgets/command.rs).
use super::Port;
use crate::ui::{CommandData, QuickSheet};
use crate::widgets::schema::Opts;
use serde_json::Value;
use std::any::Any;

pub(super) const PORT: Port = Port {
    kind: "command",
    schema: crate::widgets::schemas::command,
    migrate: super::as_is,
    state: super::stateless,
    fill,
    act: super::no_act,
    tick: super::idle,
    pop_empty: super::never,
    pop_opts: true,
};

fn fill(ui: &QuickSheet, o: &Opts, _raw: &Value, _es: bool, _st: &mut dyn Any) {
    ui.set_command(CommandData { text: o.str("text").into() });
}
