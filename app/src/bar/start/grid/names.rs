//! What each block is called, its sign, and what each ready-made arrangement is.
use super::*;

/// What a block is called.
pub(in crate::bar::start) fn named(kind: Kind) -> &'static str {
    let say = crate::say::<&'static str>;
    match kind {
        Kind::Pins => say("Pinned", "Ancladas"),
        Kind::Apps => say("All apps", "Todas las aplicaciones"),
        Kind::Used => say("Most used", "Más usadas"),
        Kind::Places => say("Folders", "Carpetas"),
        Kind::Files => say("Recent files", "Archivos recientes"),
        Kind::Date => say("Date and time", "Fecha y hora"),
        Kind::Calendar => say("Calendar", "Calendario"),
        Kind::Playing => say("Music", "Música"),
        Kind::Week => say("Week", "Semana"),
        Kind::Todo => say("To do", "Tareas"),
        Kind::Space => say("Memory and disk", "Memoria y disco"),
        Kind::Timer => say("Timer", "Temporizador"),
        Kind::Notes => say("Notifications", "Notificaciones"),
        Kind::Mixer => say("Volume mixer", "Mezclador de volumen"),
        Kind::Load => say("System load", "Carga del sistema"),
        Kind::Ai => say("AI usage", "Uso de IA"),
        Kind::Devices => say("Peripherals", "Periféricos"),
    }
}

/// Its sign, and what it is called with little room.
pub(super) fn told(kind: Kind) -> (&'static str, &'static str) {
    let say = crate::say::<&'static str>;
    match kind {
        Kind::Pins => ("\u{E718}", named(kind)),
        Kind::Apps => ("\u{E71D}", say("Apps", "Aplicaciones")),
        Kind::Used => ("\u{E734}", named(kind)),
        Kind::Places => ("\u{E8B7}", named(kind)),
        Kind::Files => ("\u{E8A5}", say("Files", "Archivos")),
        Kind::Date => ("\u{E823}", say("Clock", "Reloj")),
        Kind::Calendar => ("\u{E787}", named(kind)),
        Kind::Playing => ("\u{E8D6}", named(kind)),
        Kind::Week => ("\u{E8BF}", named(kind)),
        Kind::Todo => ("\u{E9D5}", named(kind)),
        Kind::Space => ("\u{EDA2}", say("Memory, disk", "Memoria, disco")),
        Kind::Timer => ("\u{E916}", named(kind)),
        Kind::Notes => ("\u{EA8F}", named(kind)),
        Kind::Mixer => ("\u{E9E9}", say("Volume", "Volumen")),
        Kind::Load => ("\u{E9D9}", say("System", "Sistema")),
        Kind::Ai => ("\u{E99A}", named(kind)),
        Kind::Devices => ("\u{E962}", named(kind)),
    }
}

/// What a ready-made arrangement is called.
pub fn styled(style: Option<Style>) -> &'static str {
    let say = crate::say::<&'static str>;
    match style {
        None => say("As it comes", "Como viene"),
        Some(Style::Balanced) => say("Balanced", "Equilibrado"),
        Some(Style::Essential) => say("Essential", "Esencial"),
        Some(Style::Classic) => say("Classic", "Clásico"),
        Some(Style::Day) => say("My day", "Mi día"),
        Some(Style::Work) => say("Work", "Trabajo"),
        Some(Style::Focus) => say("Focus", "Concentración"),
        Some(Style::Leisure) => say("Leisure", "Ocio"),
        Some(Style::Control) => say("My PC", "Mi PC"),
        Some(Style::Development) => say("Development", "Desarrollo"),
        Some(Style::Minimal) => say("Minimal", "Mínimo"),
        Some(Style::Compact) => say("Compact", "Compacto"),
        Some(Style::Column) => say("Column", "Columna"),
        Some(Style::Launcher) => say("Launcher", "Lanzador"),
        Some(Style::Files) => say("Files", "Archivos"),
        Some(Style::Planner) => say("Planner", "Agenda"),
        Some(Style::Study) => say("Study", "Estudio"),
        Some(Style::Music) => say("Music", "Música"),
        Some(Style::Games) => say("Games", "Juegos"),
        Some(Style::Dashboard) => say("Dashboard", "Todo a la vista"),
        Some(Style::Panorama) => say("Panorama", "Panorámico"),
    }
}

/// The widget whose panel's lines that block has.
pub(super) fn widget_of(kind: Kind) -> Option<Widget> {
    match kind {
        Kind::Load => Some(Widget::Load),
        Kind::Ai => Some(Widget::Ai),
        _ => None,
    }
}
