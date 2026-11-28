//! P5 — widgets. A widget TYPE is a Rust module here (`widgets/<type>.rs`) plus its view in
//! `ui/widgets/<type>.slint`; the user adds INSTANCES of a type in Settings (`Settings::widgets`,
//! each with its own `opts` JSON, see src/lib/widgets/<type>/). The [`Registry`] keeps one
//! `Box<dyn Widget>` per instance, alive across settings changes (matched by id), and drops the
//! ones removed (unsubscribe in `Drop`: `system_unwatch`, `media_levels_unwatch`).
//!
//! Data flow: backend `Event`s → `on_event` (cheap: store, return true if the view changed) →
//! `apply` pushes the state into each dock's `DockUi` (a Slint global or model per type).
//! Timed refreshes (the clock's minute) use `next_wake`, folded into the loop's sleep: no timer
//! runs while nothing is due. Blocking calls (weather, ai, system_stats, media_now) go to a
//! worker thread and come back with `slint::invoke_from_event_loop` or as bus events.
//! Producers that must only run while seen (audio levels) are started / stopped by the widget.
use crate::ui::DockUi;
use lumbak_core::bus::Event;
use lumbak_core::settings::{Settings, WidgetInstance};
use std::time::Instant;

pub trait Widget {
    /// The instance's settings (also called right after `create`).
    fn configure(&mut self, inst: &WidgetInstance);
    /// A backend event. True: the view changed, `apply` it.
    fn on_event(&mut self, _ev: &Event) -> bool {
        false
    }
    /// When this widget next wants `on_wake` (None: never).
    fn next_wake(&self) -> Option<Instant> {
        None
    }
    /// Its `next_wake` came. True: the view changed.
    fn on_wake(&mut self) -> bool {
        false
    }
    /// Push the current state into one dock's UI (called for every dock).
    fn apply(&self, ui: &DockUi);
}

/// A new widget of `inst.kind`. P5: one arm per type ("clock", "media", "sound", "system",
/// "weather", "ai"), e.g. `"clock" => Some(Box::new(clock::Clock::new(inst)))`.
fn create(inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    match inst.kind.as_str() {
        _ => None,
    }
}

#[derive(Default)]
pub struct Registry {
    list: Vec<(String, Box<dyn Widget>)>,
}

impl Registry {
    /// Match the instances in the settings: keep existing ones (reconfigured), create new ones,
    /// drop removed ones.
    pub fn sync(&mut self, s: &Settings) {
        let mut old = std::mem::take(&mut self.list);
        for inst in &s.widgets {
            let kept = old.iter().position(|(id, _)| *id == inst.id).map(|i| old.swap_remove(i).1);
            if let Some(mut w) = kept.or_else(|| create(inst)) {
                w.configure(inst);
                self.list.push((inst.id.clone(), w));
            }
        }
    }

    pub fn on_event(&mut self, ev: &Event) -> bool {
        self.list.iter_mut().fold(false, |c, (_, w)| w.on_event(ev) | c)
    }

    pub fn next_wake(&self) -> Option<Instant> {
        self.list.iter().filter_map(|(_, w)| w.next_wake()).min()
    }

    /// Wake the widgets that are due. True if a view changed.
    pub fn wake_due(&mut self, now: Instant) -> bool {
        self.list.iter_mut().filter(|(_, w)| w.next_wake().is_some_and(|t| t <= now)).fold(false, |c, (_, w)| w.on_wake() | c)
    }

    pub fn apply(&self, ui: &DockUi) {
        for (_, w) in &self.list {
            w.apply(ui);
        }
    }
}
