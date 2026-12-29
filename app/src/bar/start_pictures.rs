//! The ready-made arrangements of the Start menu in small, as where their blocks are, and in a few words what each is for.
use super::*;

/// How big a picture is, px at 100 %, and how round.
pub(super) const PICTURE: (f32, f32) = (150.0, 94.0);
const ROUND: f32 = 16.0;
/// What is behind the blocks, and its edge.
const GROUND: Color = Color { A: 255, R: 40, G: 43, B: 53 };
const RIM: Color = Color { A: 255, R: 72, G: 76, B: 88 };

/// What a ready-made arrangement is for; and the user's own (`mine`).
pub(super) fn styled_about(style: Option<Style>, mine: bool) -> &'static str {
    let say = crate::say::<&'static str>;
    match style {
        _ if mine => say("As you left it", "Como lo dejaste"),
        None => say("lumbak's own menu", "El menú de lumbak"),
        Some(Style::Balanced) => say("Apps, calendar and music", "Aplicaciones, calendario y música"),
        Some(Style::Essential) => say("Your apps and the day", "Tus aplicaciones y el día"),
        Some(Style::Classic) => say("All apps, files and folders", "Todas las aplicaciones, archivos y carpetas"),
        Some(Style::Day) => say("Calendar, to do and notifications", "Calendario, tareas y notificaciones"),
        Some(Style::Work) => say("To do, files and folders", "Tareas, archivos y carpetas"),
        Some(Style::Focus) => say("A timer, to do and music", "Temporizador, tareas y música"),
        Some(Style::Leisure) => say("Music and volume", "Música y volumen"),
        Some(Style::Control) => say("Load, volume, disk and peripherals", "Carga, volumen, disco y periféricos"),
        Some(Style::Development) => say("AI usage, load and files", "Uso de IA, carga y archivos"),
        Some(Style::Minimal) => say("Your apps and nothing else", "Tus aplicaciones y nada más"),
        Some(Style::Compact) => say("Small: apps, the day and the week", "Pequeño: aplicaciones, el día y la semana"),
        Some(Style::Column) => say("Narrow, with all the apps in a list", "Estrecho, con todas las aplicaciones en lista"),
        Some(Style::Launcher) => say("All the apps, side by side", "Todas las aplicaciones, unas junto a otras"),
        Some(Style::Files) => say("Recent files and your folders", "Archivos recientes y tus carpetas"),
        Some(Style::Planner) => say("The month, to do and notifications", "El mes, tareas y notificaciones"),
        Some(Style::Study) => say("A timer, to do and your files", "Temporizador, tareas y tus archivos"),
        Some(Style::Music) => say("The song and how loud each app is", "La canción y el volumen de cada aplicación"),
        Some(Style::Games) => say("Load, volume and peripherals", "Carga, volumen y periféricos"),
        Some(Style::Dashboard) => say("Wide, with a bit of everything", "Ancho, con un poco de todo"),
        Some(Style::Panorama) => say("Low and very wide", "Bajo y muy ancho"),
    }
}

/// A ready-made one, for whoever tells of them.
pub(in crate::bar) fn pictured(dc: &Context, style: Style, at: Shape, scale: f32) -> Result<()> {
    plan(dc, &style.laid(), at, scale)
}

/// That arrangement.
pub(super) fn plan(dc: &Context, laid: &Laid, at: Shape, scale: f32) -> Result<()> {
    let line = scale.round().max(1.0);
    fill(dc, Shape { r: ROUND * scale, ..at }, RIM)?;
    fill(dc, Shape { x: line, y: line, w: at.w - 2.0 * line, h: at.h - 2.0 * line, r: ROUND * scale - line }, GROUND)?;
    let (x, y) = (14.0 * scale, 12.0 * scale);
    let (all, high) = map(laid, (at.w - 2.0 * x, at.h - 2.0 * y), 2.6 * scale);
    let down = ((at.h - high) / 2.0).round();
    let wide = all.iter().map(|s| s.x + s.w).fold(0.0, f32::max);
    let x = ((at.w - wide) / 2.0).round();
    all.into_iter().try_for_each(|s| fill(dc, Shape { x: x + s.x, y: down + s.y, ..s }, Color { A: 104, ..WHITE }))
}
