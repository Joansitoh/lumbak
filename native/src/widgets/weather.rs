//! P5 weather widget: stub until its agent writes it (contract: NATIVE.md, "Cómo añadir un widget").
use super::Widget;
use lumbak_core::settings::WidgetInstance;

pub fn new(_inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    None
}
