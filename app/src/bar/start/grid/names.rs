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

/// What a ready-made arrangement is called, and what it is for.
pub fn styled(style: Option<Style>) -> [&'static str; 2] {
    let say = crate::say::<&'static str>;
    match style {
        None => [say("As it comes", "Como viene"), say("lumbak's own menu", "El menú de lumbak")],
        Some(Style::Balanced) => [say("Balanced", "Equilibrado"), say("Apps, calendar and music", "Aplicaciones, calendario y música")],
        Some(Style::Essential) => [say("Essential", "Esencial"), say("Your apps and the day", "Tus aplicaciones y el día")],
        Some(Style::Classic) => [say("Classic", "Clásico"), say("All apps, files and folders", "Todas las aplicaciones, archivos y carpetas")],
        Some(Style::Day) => [say("My day", "Mi día"), say("Calendar, to do and notifications", "Calendario, tareas y notificaciones")],
        Some(Style::Work) => [say("Work", "Trabajo"), say("To do, files and folders", "Tareas, archivos y carpetas")],
        Some(Style::Focus) => [say("Focus", "Concentración"), say("A timer, to do and music", "Temporizador, tareas y música")],
        Some(Style::Leisure) => [say("Leisure", "Ocio"), say("Music and volume", "Música y volumen")],
        Some(Style::Control) => [say("My PC", "Mi PC"), say("Load, volume, disk and peripherals", "Carga, volumen, disco y periféricos")],
        Some(Style::Development) => [say("Development", "Desarrollo"), say("AI usage, load and files", "Uso de IA, carga y archivos")],
        Some(Style::Minimal) => [say("Minimal", "Mínimo"), say("Your apps and nothing else", "Tus aplicaciones y nada más")],
        Some(Style::Compact) => [say("Compact", "Compacto"), say("Small: apps, the day and the week", "Pequeño: aplicaciones, el día y la semana")],
        Some(Style::Column) => [say("Column", "Columna"), say("Narrow, with all the apps in a list", "Estrecho, con todas las aplicaciones en lista")],
        Some(Style::Launcher) => [say("Launcher", "Lanzador"), say("All the apps, side by side", "Todas las aplicaciones, unas junto a otras")],
        Some(Style::Files) => [say("Files", "Archivos"), say("Recent files and your folders", "Archivos recientes y tus carpetas")],
        Some(Style::Planner) => [say("Planner", "Agenda"), say("The month, to do and notifications", "El mes, tareas y notificaciones")],
        Some(Style::Study) => [say("Study", "Estudio"), say("A timer, to do and your files", "Temporizador, tareas y tus archivos")],
        Some(Style::Music) => [say("Music", "Música"), say("The song and how loud each app is", "La canción y el volumen de cada aplicación")],
        Some(Style::Games) => [say("Games", "Juegos"), say("Load, volume and peripherals", "Carga, volumen y periféricos")],
        Some(Style::Dashboard) => [say("Dashboard", "Todo a la vista"), say("Wide, with a bit of everything", "Ancho, con un poco de todo")],
        Some(Style::Panorama) => [say("Panorama", "Panorámico"), say("Low and very wide", "Bajo y muy ancho")],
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
