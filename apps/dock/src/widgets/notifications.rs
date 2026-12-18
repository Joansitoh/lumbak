//! The notifications type (src/lib/widgets/notifications/): not a widget of its own but the tray's
//! notifications bell (widgets/mod.rs `HOSTED`; its options are `traySystem.notifications.opts`),
//! here so it can be taken out onto the bar like the other system icons. The bell itself, in the
//! tray or taken out, is the tray's drawing (sysicons.rs `bell_icon`, the number on it: tray.rs).
//! It has no panel (widgets/mod.rs `has_panel`: its hover is its tooltip), so this widget only answers [`look`].
use super::schema::Schema;
use super::{Widget, data};
use crate::ui::WData;
use lumbak_core::settings::{Settings, WidgetInstance};
use std::sync::LazyLock;

/// This type's options (Settings reads the same file).
static OPTS: LazyLock<Schema> = LazyLock::new(|| Schema::parse(include_str!("../../../settings/src/lib/widgets/notifications/options.json")));

/// This type's options.json (Settings' Tray page fills an icon's options in with it).
pub(crate) fn schema() -> &'static Schema {
    &OPTS
}

/// The bell's look (tray.rs draws it, in the tray and taken out).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct BellLook {
    /// How many notifications wait, written on the bell (option `count`).
    pub count: bool,
    /// Shown with no notifications and Do not disturb off too (option `always`), as Windows 11 does.
    pub always: bool,
}

impl Default for BellLook {
    fn default() -> Self {
        look(&serde_json::Value::Null)
    }
}

pub fn look(opts: &serde_json::Value) -> BellLook {
    let o = OPTS.read(opts);
    BellLook { count: o.flag("count"), always: o.flag("always") }
}

pub fn new(_inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    Some(Box::new(Bell))
}

struct Bell;

impl Widget for Bell {
    fn configure(&mut self, _inst: &WidgetInstance, _s: &Settings) {}

    /// No card of its own: the tray draws the bell.
    fn view(&self) -> WData {
        data(0.0, &[], &[])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        // As Windows 11 shows it out of the box: always there, with the number of notifications.
        assert_eq!(BellLook::default(), BellLook { count: true, always: true });
        assert!(!look(&serde_json::json!({ "always": false })).always);
    }
}
