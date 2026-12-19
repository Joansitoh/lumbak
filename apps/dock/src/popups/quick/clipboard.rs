//! Clipboard in the quick editor (ui/quick/clipboard.slint): its options into `ClipboardData`, its Widget and
//! Panel tabs. Everything goes through the editor's generic setters, checked against its
//! options.json (widgets/clipboard.rs).
use super::Port;
use crate::ui::{ClipboardData, QuickSheet};
use crate::widgets::schema::Opts;
use serde_json::Value;
use std::any::Any;

pub(super) const PORT: Port = Port {
    kind: "clipboard",
    schema: crate::widgets::schemas::clipboard,
    migrate: super::as_is,
    state: super::stateless,
    fill,
    act: super::no_act,
    tick: super::idle,
    pop_empty: super::never,
    pop_opts: true,
};

fn fill(ui: &QuickSheet, o: &Opts, _raw: &Value, _es: bool, _st: &mut dyn Any) {
    ui.set_clipboard(ClipboardData { text: o.str("text").into() });
}
