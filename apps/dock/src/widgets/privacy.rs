//! The privacy widget (its options: widgets/options/privacy.json): shows a text. The smallest
//! possible widget and the reference to copy from. Its view is ui/widgets/privacy.slint.
use super::schema::Schema;
use super::{Widget, data, scale, text_w};
use crate::ui::WData;
use lumbak_core::settings::{Settings, WidgetInstance};
use std::sync::LazyLock;

/// This type's options (Settings' editors check against the same file).
static OPTS: LazyLock<Schema> = LazyLock::new(|| Schema::parse(include_str!("options/privacy.json")));

/// This type's icon (SVG path commands, 24×24): its menu, Settings' gallery and the editors.
pub const ICON: &str = "M12 3a3 3 0 0 1 3 3v5a3 3 0 0 1-6 0V6a3 3 0 0 1 3-3z M5.5 11a6.5 6.5 0 0 0 13 0 M12 17.5V21";

/// This type's options.json (the quick editor checks its edits against it).
pub(crate) fn schema() -> &'static Schema {
    &OPTS
}

/// Called by the registry for every instance of this type (None: can't be created).
pub fn new(_inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    Some(Box::new(Privacy { view: data(0.0, &[], &[]) }))
}

/// Settings' previews (widgets/mod.rs `Sample`): the same widget on sample data. It only gets
/// `configure`, `view` and `pop`; a type with live data fills invented samples here and starts no
/// thread, timer or query (this one has none: its text is its option).
pub fn demo(inst: &WidgetInstance) -> Box<dyn Widget> {
    new(inst).expect("the privacy widget is always made")
}

struct Privacy {
    view: WData,
}

impl Widget for Privacy {
    /// Runs after `new` and on every settings change: read the options, build the view.
    fn configure(&mut self, inst: &WidgetInstance, s: &Settings) {
        // Every key of options.json, valid (a missing or wrong value gives its default).
        let o = OPTS.read(&inst.opts);
        let text = o.str("text");
        let px = (scale(s) * 0.42).round();
        // data(width the card needs, strings, numbers): the .slint reads them as d.s / d.n.
        self.view = data(text_w(text, px, 500) + 8.0, &[text], &[px]);
    }

    /// What the card shows now (asked after `configure` and whenever a method returns true).
    fn view(&self) -> WData {
        self.view.clone()
    }

    // Optional (see the trait in widgets/mod.rs; the defaults do nothing):
    //   on_event(&mut self, ev: &Event) -> bool    a backend event; true: the view changed
    //   next_wake() / on_wake()                    timed refresh (no timer runs while None);
    //                                              slow work goes to a thread + `Inbox<T>`
    //   input(&mut self, ev: WIn) -> bool          pointer on the card
    //   pop() / pop_action(id, v) / pop_input()    hover popover (None: no popover); its
    //                                              .slint calls `action("id", value)`
    //   seen(&mut self, on: bool)                  start / stop producers while docks are hidden
}
