//! The full templates themselves (Settings' Templates page), one entry each: its names, its
//! settings over its design's, its icon look and its widgets. Listed by section, in the order shown.
//! Numbers stay inside what Settings' pages allow and widget options are their options.json's;
//! a light glass (dark text) says its Start colour, as the bar's "auto" one is white.
//! The texts are `Words(en, es, en line, es line)`: scripts/i18n-extract.mjs reads them from here.
use super::Section::{self, *};
use super::{Theme, ThemeWidget, Words};
use serde_json::{Value, json};

/* ---- the glass ---- */

/// A custom glass: tint and its opacity, blur, vividness, top light, rim, neon.
#[allow(clippy::too_many_arguments)]
fn glass(tint: &str, alpha: f64, blur: f64, sat: f64, glow: f64, edge: f64, neon: f64) -> Value {
    json!({ "style": "custom", "glass": { "tint": tint, "tintAlpha": alpha, "blur": blur, "sat": sat, "glow": glow, "edge": edge, "neon": neon } })
}

/// A flat colour: no blur, no light.
fn solid(tint: &str, alpha: f64) -> Value {
    glass(tint, alpha, 0.0, 1.0, 0.0, 0.08, 0.0)
}

/// Dark glass lit by the accent's neon (it needs the dark to glow).
fn neon(tint: &str, alpha: f64, strength: f64) -> Value {
    glass(tint, alpha, 3.5, 1.0, 0.3, 0.0, strength)
}

/* ---- icon looks (`AppLook` for all apps) ---- */

/// The icons in one colour ("accent": the template's), and always only their coloured parts: white,
/// black and greys stay. Never a near-white: an icon's white glyph would be lost on it.
fn hue(color: &str) -> Value {
    json!({ "tint": color, "tintColorsOnly": true })
}

/// Each icon on a rounded square of `color`.
fn plate(color: &str, scale: f64) -> Value {
    json!({ "plate": color, "scale": scale })
}

fn outline(color: &str, width: f64) -> Value {
    json!({ "outline": color, "outlineWidth": width })
}

fn glow(color: &str, size: f64) -> Value {
    json!({ "glow": color, "glowSize": size })
}

fn shadow() -> Value {
    json!({ "shadow": true })
}

/// Two looks in one (the later's keys over).
fn both(a: Value, b: Value) -> Value {
    super::deep(&a, &b)
}

/* ---- widgets ---- */

fn widget(kind: &'static str, opts: Value) -> ThemeWidget {
    ThemeWidget { kind, group: None, opts }
}

/// The hardware as rings in the accent, in one card with the peripherals'.
fn rigs(show: &[&str]) -> ThemeWidget {
    ThemeWidget { kind: "system", group: Some("rig"), opts: json!({ "show": show, "format": "rings", "colors": "accent", "spacing": "compact", "hover": { "colors": "accent" } }) }
}

fn pads(only_low: bool) -> ThemeWidget {
    ThemeWidget { kind: "peripherals", group: Some("rig"), opts: json!({ "onlyLow": only_low }) }
}

/// The music while it plays, with a visualizer in the accent.
fn music(style: &str) -> ThemeWidget {
    widget("media", json!({ "idle": "hide", "maxWidth": 170, "viz": { "on": true, "style": style, "color": "accent" } }))
}

/// The music while it plays, title only.
fn quiet_music(max: u32) -> ThemeWidget {
    widget("media", json!({ "idle": "hide", "maxWidth": max, "viz": { "on": false } }))
}

fn system(show: &[&str], format: &str) -> ThemeWidget {
    widget("system", json!({ "show": show, "format": format, "spacing": "compact" }))
}

/* ---- clocks (over every clock's options) ---- */

fn time_only() -> Value {
    json!({ "show": "time", "weekday": false })
}

fn time24() -> Value {
    json!({ "show": "time", "hours": "24", "weekday": false })
}

/// The time over the short date, on the right.
fn stacked() -> Value {
    json!({ "show": "both", "dateStyle": "numeric", "weekday": false, "layout": "stack", "align": "right", "weight": "normal", "scale": 1 })
}

/// One line: weekday, date and time.
fn inline_date() -> Value {
    json!({ "show": "both", "dateStyle": "short", "weekday": true, "layout": "inline", "weight": "medium" })
}

fn t(id: &'static str, section: Section, base: &'static str, words: Words) -> Theme {
    Theme::new(id, section, base, words)
}

pub(super) fn all() -> Vec<Theme> {
    [windows(), islands(), systems(), uses(), gaming(), minimal(), palettes(), nature(), glassy()].into_iter().flatten().collect()
}

fn windows() -> Vec<Theme> {
    vec![
        t("win7", Windows, "win7", Words("Windows 7", "Windows 7", "Aero glass, big buttons, classic Start and the Windows 7 tray.", "Cristal Aero, botones grandes, Inicio clásico y la bandeja de Windows 7."))
            .set(json!({ "accent": "#3a8ee6", "notifyPanel": "lumbak", "notifyStyle": "win7", "notifyBannerStyle": "win7" })),
        // 8.1: accent #4617B4, its Start screen's default colour. Its clock flyout rises from the bar
        // over the clock, with no Action Center. The toasts' corner stays the user's.
        t("win81", Windows, "win81", Words("Windows 8.1", "Windows 8.1", "Flat purple bar with boxed buttons, the Start screen and the 8.1 tray. Windows and desktop stay as they are.", "Barra plana morada con botones en caja, pantalla Inicio y bandeja de 8.1. Ventanas y escritorio no cambian."))
            .set(json!({ "accent": "#4617b4", "notifyPanel": "lumbak", "notifyStyle": "win8", "notifyBannerStyle": "win8", "notifySide": "right", "notifyFrom": "bar" })),
        t("win10", Windows, "win10", Words("Windows 10", "Windows 10", "Black bar on the left, Start with tiles and a side notification panel.", "Barra negra a la izquierda, Inicio con iconos dinámicos y panel de notificaciones lateral."))
            .set(json!({ "accent": "#0078d7", "notifyPanel": "lumbak", "notifyStyle": "win10", "notifySide": "right", "notifyCalendar": false })),
        t("win11", Windows, "win11", Words("Windows 11", "Windows 11", "Centered icons and Windows' own Start, like a fresh Windows 11.", "Iconos centrados y el Inicio de Windows, como un Windows 11 recién instalado."))
            .set(json!({ "accent": "#4cc2ff", "previewDelay": 400 })),
        t("retro95", Windows, "bar", Words("Windows 95 style", "Estilo Windows 95", "Solid grey bar, raised buttons, navy accent and nothing else.", "Barra gris lisa, botones en relieve, acento azul marino y nada más."))
            .set(glass("#c0c0c0", 1.0, 0.0, 1.0, 1.2, 0.5, 0.0))
            .set(json!({ "accent": "#000080", "iconSize": 20, "radius": 0, "align": "left", "indicator": "button", "hoverStyle": "button", "hoverLabel": false, "previews": false, "peek": false,
                         "trayStyle": "win10", "trayHover": "square", "startIcon": "grid", "startColor": "#000080" }))
            .clock(time_only()),
        t("retroxp", Windows, "bar", Words("Windows XP style", "Estilo Windows XP", "Bright blue bar with a light top, green accent and the two-column Start.", "Barra azul viva con brillo arriba, acento verde e Inicio de dos columnas."))
            .set(glass("#245edc", 1.0, 0.0, 1.0, 1.4, 0.35, 0.0))
            .set(json!({ "accent": "#5fd13b", "iconSize": 24, "radius": 0, "align": "left", "indicator": "button", "hoverStyle": "button", "hoverLabel": false, "previews": false,
                         "trayStyle": "win7", "startIcon": "orb" }))
            .clock(time_only())
            .icons(shadow()),
        t("vista", Windows, "bar", Words("Windows Vista style", "Estilo Windows Vista", "Glossy black glass, orb Start and thumbnails on hover.", "Cristal negro brillante, orbe de Inicio y miniaturas al señalar."))
            .set(glass("#0b0e14", 0.72, 3.0, 1.3, 1.5, 0.4, 0.0))
            .set(json!({ "accent": "#4aa3ff", "iconSize": 26, "radius": 0, "align": "left", "indicator": "button", "hoverStyle": "button", "hoverLabel": false, "trayStyle": "win7", "showDesktop": true }))
            .clock(stacked()),
    ]
}

/// Each thing on an island of its own that grows into its panel; Start and the notifications pour
/// out of theirs, so both are lumbak's.
fn islands() -> Vec<Theme> {
    vec![
        t("island", Islands, "islands", Words("Islands", "Islas", "Thin see-through islands: your PC on the left, the music beside your apps, and the date and weather on the right.", "Islas finas y transparentes: tu equipo a la izquierda, la música junto a tus apps y la fecha y el tiempo a la derecha."))
            .set(glass("#ffffff", 0.01, 0.0, 1.0, 0.2, 0.1, 0.0))
            .set(json!({ "accent": "#2ec4d6", "iconSize": 16, "barSize": 34, "radius": 22, "splitStart": false, "splitTray": false, "startColor": "accent", "startSeparator": false, "startMenu": "board", "trayIconSize": 16, "notifyPanel": "lumbak", "notifyFrom": "bar" }))
            .icons(hue("accent"))
            .clock(json!({ "show": "both", "dateStyle": "long", "weekday": true, "seconds": true, "layout": "inline", "align": "center", "highlight": false, "weight": "normal" }))
            .widgets(vec![
                widget("system", json!({ "show": ["cpu", "ram", "gpu", "battery", "gpuMem"], "format": "rings", "hover": { "columns": 3, "metrics": ["cpu", "gpu", "ram", "gpuMem", "disk", "battery", "gpuTemp"] } })),
                widget("peripherals", json!({ "hover": { "link": false } })),
                widget("media", json!({ "idle": "hide", "showArtist": false, "progress": false, "textOverflow": "scroll", "buttons": { "on": true }, "viz": { "on": true, "style": "bars", "color": "accent" } })),
                widget("weather", json!({})),
                widget("notifications", json!({})),
            ])
            .bubbles(&["system+peripherals", "media", "main", "clock+weather", "notifications"]),
        t("island-glass", Islands, "islands", Words("Glass islands on top", "Islas de cristal arriba", "Clear islands along the top edge: Start on the left, your apps in the middle and the date on the right.", "Islas transparentes en el borde de arriba: Inicio a la izquierda, tus apps en medio y la fecha a la derecha."))
            .set(glass("#1b2436", 0.34, 5.0, 1.6, 1.2, 0.42, 0.0))
            .set(json!({ "position": "top", "spread": true, "accent": "#8fb8ff", "iconSize": 22, "radius": 18, "startIcon": "dots", "startMenu": "grid", "startPosition": "left", "notifyPanel": "lumbak", "notifyFrom": "bar" }))
            .clock(inline_date())
            .widgets(vec![widget("media", json!({ "format": "cover", "idle": "hide", "maxWidth": 200 }))]),
    ]
}

fn systems() -> Vec<Theme> {
    vec![
        t("mac-dock", Systems, "dock", Words("macOS-style bar", "Barra estilo macOS", "Light frosted bar with big icons, a strong magnifier and soft shadows.", "Barra clara esmerilada con iconos grandes, mucha lupa y sombras suaves."))
            .set(glass("#eef0f5", 0.7, 5.0, 1.6, 1.0, 0.5, 0.0))
            .set(json!({ "accent": "#0a6fe0", "iconSize": 28, "magnifyScale": 2, "radius": 24, "startIcon": "dots", "startColor": "#1c1c1e", "startMenu": "full", "notifyPanel": "lumbak" }))
            .icons(shadow()),
        t("mac-top", Systems, "grid", Words("Top menu bar", "Barra superior clásica", "Thin see-through bar on top with small black-and-white icons, date and time in one line.", "Barra fina y translúcida arriba con iconos pequeños en blanco y negro, fecha y hora en una línea."))
            .set(glass("#1c1c22", 0.55, 5.0, 1.7, 0.4, 0.14, 0.0))
            .set(json!({ "position": "top", "accent": "#4aa8ff", "iconSize": 18, "align": "left", "startIcon": "lumbak", "startMenu": "classic", "hoverLabel": false, "previews": false, "notifyPanel": "lumbak", "notifyFrom": "edge" }))
            .clock(inline_date())
            .icons(hue("#8e8e93")),
        t("gnome", Systems, "grid", Words("GNOME-style side bar", "Barra lateral estilo GNOME", "Dark bar down the left, big icons and a full-screen Start.", "Barra oscura a la izquierda, iconos grandes e Inicio a pantalla completa."))
            .set(solid("#1e1e1e", 0.96))
            .set(json!({ "position": "left", "accent": "#3584e4", "iconSize": 28, "startIcon": "dots", "startMenu": "full", "notifyPanel": "lumbak" })),
        t("ubuntu", Systems, "bar", Words("Ubuntu-style side bar", "Barra lateral estilo Ubuntu", "Aubergine bar down the left with an orange accent and plates under the icons.", "Barra berenjena a la izquierda con acento naranja y placas bajo los iconos."))
            .set(solid("#300a24", 0.94))
            .set(json!({ "position": "left", "accent": "#e95420", "iconSize": 28, "radius": 0, "startIcon": "grid", "startColor": "accent", "startMenu": "full", "notifyPanel": "lumbak" }))
            .icons(both(hue("accent"), plate("#ffffff1f", 1.0))),
        t("kde", Systems, "grid", Words("KDE-style panel", "Panel estilo KDE", "Slate panel at the bottom, a blue line on open apps and Start with search.", "Panel gris azulado abajo, línea azul en las apps abiertas e Inicio con búsqueda."))
            .set(solid("#31363b", 0.95))
            .set(json!({ "accent": "#3daee9", "iconSize": 28, "align": "left", "indicator": "line", "hoverLabel": false, "showDesktop": true, "trayStyle": "win10", "startIcon": "lumbak" }))
            .clock(stacked()),
        t("chrome", Systems, "minimal", Words("ChromeOS-style shelf", "Estantería estilo ChromeOS", "Rounded floating shelf with every icon on a white disc.", "Estantería flotante y redondeada con cada icono sobre un disco blanco."))
            .set(glass("#202124", 0.82, 3.5, 1.2, 0.4, 0.1, 0.0))
            .set(json!({ "accent": "#8ab4f8", "iconSize": 28, "radius": 32, "startIcon": "dots", "startMenu": "full", "trayHover": "circle", "notifyPanel": "lumbak" }))
            .icons(plate("#ffffff", 1.0)),
    ]
}

fn uses() -> Vec<Theme> {
    vec![
        t("code", Uses, "win10", Words("Programming", "Programación", "Dense dark bar, CPU and RAM as text, 24-hour clock with seconds.", "Barra oscura y compacta, CPU y RAM en texto, reloj de 24 horas con segundos."))
            .set(json!({ "style": "black", "accent": "#4ec9b0", "iconSize": 22, "startMenu": "grid", "startIcon": "grid", "indicator": "line", "hoverLabel": true,
                         "peek": false, "previewDelay": 300, "notifyPanel": "lumbak", "panelOpacity": 0.92 }))
            .clock(json!({ "hours": "24", "seconds": true, "dateStyle": "numeric", "weekday": false }))
            .widgets(vec![system(&["cpu", "ram"], "text"), quiet_music(160)]),
        t("studio", Uses, "dock", Words("Studio", "Estudio", "Floating bar with a big magnifier, separate bubbles and the cover of what plays.", "Barra flotante con mucha lupa, burbujas separadas y la portada de lo que suena."))
            .set(json!({ "style": "clear", "accent": "#ff7a59", "iconSize": 24, "magnifyScale": 1.8, "splitStart": true, "splitTray": true, "startMenu": "full", "notifyPanel": "lumbak" }))
            .widgets(vec![widget("media", json!({ "format": "cover", "buttons": { "on": true } }))]),
        t("focus", Uses, "minimal", Words("Focus", "Concentración", "Small frosted bar, black-and-white icons, no labels or thumbnails, just the time.", "Barra pequeña y esmerilada, iconos en blanco y negro, sin nombres ni miniaturas, solo la hora."))
            .set(json!({ "style": "frosted", "accent": "#8b9cff", "iconSize": 22, "hoverLabel": false, "previews": false, "peek": false, "notifyPanel": "lumbak", "notifyCalendar": false }))
            .clock(time_only())
            .icons(hue("#8e8e93")),
        t("office", Uses, "bar", Words("Meetings", "Reuniones", "Navy bar with the full date, a mic and camera light and volume on thumbnails.", "Barra azul marino con la fecha completa, aviso de micro y cámara y volumen en las miniaturas."))
            .set(solid("#14213d", 0.94))
            .set(json!({ "accent": "#6aa9ff", "iconSize": 24, "align": "left", "startIcon": "win11", "startMenu": "windows", "notifyPanel": "lumbak" }))
            .clock(json!({ "show": "both", "dateStyle": "long", "weekday": true, "layout": "stack", "align": "right" }))
            .widgets(vec![widget("privacy", json!({ "always": true }))])
            .icons(hue("accent")),
        t("student", Uses, "dock", Words("Student", "Estudiante", "Light floating bar on top, date in one line and keep awake one click away.", "Barra flotante clara arriba, fecha en una línea y no suspender a un clic."))
            .set(glass("#f5f7ff", 0.82, 3.5, 1.3, 1.0, 0.4, 0.0))
            .set(json!({ "position": "top", "accent": "#4b56d2", "iconSize": 26, "radius": 18, "startColor": "#4b56d2", "startMenu": "grid", "notifyPanel": "lumbak" }))
            .clock(inline_date())
            .widgets(vec![widget("awake", json!({}))])
            .icons(both(hue("accent"), plate("#4b56d22e", 1.0))),
        t("stream", Uses, "bar", Words("Streaming", "Directo", "Purple-black bar with mic and camera in view, the music and how the PC holds.", "Barra negra y violeta con micro y cámara a la vista, la música y cómo aguanta el PC."))
            .set(neon("#12061f", 0.92, 0.4))
            .set(json!({ "accent": "#9146ff", "iconSize": 24, "align": "left", "startIcon": "grid", "startMenu": "full", "peek": false, "notifyPanel": "lumbak" }))
            .clock(time24())
            .widgets(vec![widget("privacy", json!({ "always": true })), system(&["cpu", "gpu", "net"], "text"), music("bars")])
            .icons(hue("accent")),
        t("music", Uses, "dock", Words("Music", "Música", "Deep rose glass with the cover, play buttons and a visualizer in its colors.", "Cristal rosa oscuro con la portada, botones de reproducción y un visualizador con sus colores."))
            .set(glass("#2a0a1f", 0.74, 3.8, 1.6, 0.8, 0.25, 0.3))
            .set(json!({ "accent": "#ff4d8d", "iconSize": 24, "radius": 24, "startIcon": "lumbak", "splitTray": true, "notifyPanel": "lumbak" }))
            .widgets(vec![widget("media", json!({ "format": "cover", "maxWidth": 240, "showApp": true, "buttons": { "on": true }, "viz": { "on": true, "style": "bars", "color": "cover" } }))])
            .icons(both(hue("accent"), glow("accent", 5.0))),
        t("video", Uses, "grid", Words("Video editing", "Edición de vídeo", "Neutral grey down the left, so your colors aren't tinted, and the PC in rings.", "Gris neutro a la izquierda, que no altera tus colores, y el equipo en anillos."))
            .set(solid("#1a1a1a", 0.98))
            .set(json!({ "position": "left", "accent": "#b8b8b8", "iconSize": 24, "notifyPanel": "lumbak" }))
            .clock(time24())
            .widgets(vec![system(&["cpu", "gpu", "ram"], "rings")]),
        t("writing", Uses, "minimal", Words("Writing", "Escritura", "Cream pill on top with brown icons and only the time, to keep your eyes on the page.", "Píldora crema arriba con iconos marrones y solo la hora, para no apartar la vista del texto."))
            .set(glass("#f6f0e1", 0.9, 2.0, 1.0, 0.3, 0.25, 0.0))
            .set(json!({ "position": "top", "accent": "#8a5a2b", "iconSize": 22, "radius": 20, "startColor": "#4a3b28", "hoverLabel": false, "previews": false, "peek": false, "notifyPanel": "lumbak", "notifyCalendar": false }))
            .clock(time_only())
            .icons(hue("#7a5c38")),
        t("monitor", Uses, "grid", Words("Monitoring", "Monitorización", "Thick black bar with CPU, GPU, RAM, disk and network graphs always in view.", "Barra negra gruesa con gráficas de CPU, GPU, RAM, disco y red siempre a la vista."))
            .set(solid("#08090c", 0.97))
            .set(json!({ "accent": "#2ee6a6", "iconSize": 24, "barSize": 56, "align": "left", "indicator": "line", "notifyPanel": "lumbak" }))
            .clock(json!({ "show": "both", "hours": "24", "seconds": true, "dateStyle": "numeric", "weekday": false }))
            .widgets(vec![system(&["cpu", "gpu", "ram", "disk", "net"], "graph")])
            .icons(hue("accent")),
        t("battery", Uses, "bar", Words("Battery saving", "Ahorro de batería", "Plain black bar with no effects or thumbnails, and the battery beside it.", "Barra negra lisa sin efectos ni miniaturas, con la batería al lado."))
            .set(solid("#000000", 1.0))
            .set(json!({ "accent": "#7ddc7a", "iconSize": 22, "align": "left", "startIcon": "dots", "startMenu": "windows", "hoverLabel": false, "previews": false, "peek": false }))
            .clock(time_only())
            .widgets(vec![system(&["battery"], "bars")]),
        t("ultrawide", Uses, "dock", Words("Ultrawide", "Pantalla ultraancha", "Three bubbles spread out: Start on one side, apps in the middle, tray on the other.", "Tres burbujas repartidas: Inicio a un lado, apps en medio y bandeja al otro."))
            .set(glass("#0f1424", 0.68, 3.5, 1.3, 0.8, 0.24, 0.0))
            .set(json!({ "accent": "#7aa2ff", "spread": true, "splitStart": true, "splitTray": true, "iconSize": 24, "radius": 20, "startMenu": "grid", "startPosition": "left", "notifyPanel": "lumbak" }))
            .clock(stacked())
            .icons(hue("accent")),
        t("bigeasy", Uses, "bar", Words("Big and easy to see", "Grande y fácil de ver", "Huge icons with a white outline, large clock and strong contrast.", "Iconos enormes con contorno blanco, reloj grande y mucho contraste."))
            .set(solid("#000000", 1.0))
            .set(json!({ "accent": "#ffd400", "iconSize": 48, "radius": 0, "align": "left", "indicator": "line", "hoverLabel": true, "startIcon": "win11", "startColor": "accent", "startMenu": "full", "trayIconSize": 24, "previewDelay": 600, "notifyPanel": "lumbak" }))
            .clock(json!({ "show": "both", "dateStyle": "dayMonth", "weekday": true, "layout": "stack", "align": "right", "weight": "bold", "scale": 1.4 }))
            .icons(outline("#ffffff", 2.0)),
        t("small", Uses, "grid", Words("Small screen", "Pantalla pequeña", "Narrow bar down the right that leaves all the height to your windows.", "Barra estrecha a la derecha que deja toda la altura a tus ventanas."))
            .set(glass("#14151a", 0.86, 2.5, 1.0, 0.3, 0.18, 0.0))
            .set(json!({ "position": "right", "accent": "#56c2d6", "iconSize": 20, "startIcon": "win11", "trayIconSize": 16 }))
            .clock(time_only()),
    ]
}

fn gaming() -> Vec<Theme> {
    vec![
        // A floating pill in black glass, neon light around it; full-screen Start.
        t("neon", Gaming, "minimal", Words("Neon", "Neón", "Floating black pill with a neon glow around it, glowing icons, CPU and GPU rings and the music.", "Píldora negra flotante con un brillo de neón alrededor, iconos que brillan, anillos de CPU y GPU y la música."))
            .colors(&["#00e5ff", "#ff2bd6", "#39ff14", "#a259ff", "#ff6a00", "#ff1744"])
            .set(neon("#040409", 0.9, 1.0))
            .set(json!({ "iconSize": 24, "radius": 18, "startIcon": "grid", "startMenu": "full", "previews": true, "peek": false, "notifyPanel": "lumbak", "panelOpacity": 0.94 }))
            .clock(time24())
            .widgets(vec![rigs(&["cpu", "gpu"]), pads(false), music("bars")])
            .icons(both(hue("accent"), glow("accent", 6.0))),
        // An attached bar of deep violet glass with a glow over it, like an 80s skyline.
        t("synthwave", Gaming, "bar", Words("Synthwave", "Synthwave", "Violet bar with a neon glow, outlined icons, the music as a wave and hardware rings.", "Barra violeta con brillo de neón, iconos con contorno, la música en onda y anillos del equipo."))
            .colors(&["#ff2bd6", "#b026ff", "#ff7b00", "#00e5ff", "#ff3864", "#ffd319"])
            .set(neon("#1a0636", 0.78, 0.85))
            .set(json!({ "iconSize": 24, "startIcon": "grid", "startMenu": "full", "indicator": "line", "previews": true, "peek": false, "notifyPanel": "lumbak" }))
            .clock(json!({ "show": "both", "hours": "24", "dateStyle": "numeric", "weekday": false, "layout": "stack", "align": "right", "weight": "normal", "scale": 1 }))
            .widgets(vec![music("wave"), rigs(&["cpu", "gpu", "ram"]), pads(false)])
            .icons(both(hue("accent"), outline("accent", 1.5))),
        // Esports: Start and the apps in one neon bubble, the tray in another, no magnifier.
        t("arena", Gaming, "dock", Words("Arena", "Arena", "Neon bubbles for the apps and the tray, hardware rings, peripheral battery and no thumbnails.", "Burbujas de neón para las apps y la bandeja, anillos del equipo, batería de periféricos y sin miniaturas."))
            .colors(&["#ff1744", "#ff6a00", "#ffc400", "#00e676", "#2979ff", "#d500f9"])
            .set(neon("#07080f", 0.86, 0.7))
            .set(json!({ "iconSize": 24, "radius": 12, "magnify": false, "splitStart": false, "splitTray": true, "startIcon": "grid", "startMenu": "full", "previews": false, "peek": false }))
            .clock(json!({ "show": "time", "hours": "24" }))
            .widgets(vec![rigs(&["cpu", "gpu", "ram"]), pads(false)])
            .icons(hue("accent")),
        // Almost nothing: a small black pill with a faint neon glow.
        t("stealth", Gaming, "minimal", Words("Stealth", "Sigilo", "Small black pill with a hint of neon, muted icons; peripherals only when one runs low.", "Píldora negra pequeña con un toque de neón e iconos apagados; los periféricos solo si les queda poca batería."))
            .colors(&["#39ff14", "#00e5ff", "#ff1744", "#ffc400", "#a259ff", "#ffffff"])
            .set(neon("#000000", 0.95, 0.35))
            .set(json!({ "iconSize": 22, "radius": 12, "hoverLabel": false, "previews": false, "peek": false, "startIcon": "dots", "notifyPanel": "lumbak", "notifyCalendar": false }))
            .clock(time24())
            .widgets(vec![rigs(&["cpu", "gpu"]), pads(true)])
            .icons(hue("#8b93a1")),
        t("terminal", Gaming, "grid", Words("Terminal", "Terminal", "Black bar on top, green phosphor icons and text readings, like an old monitor.", "Barra negra arriba, iconos verde fósforo y lecturas en texto, como un monitor antiguo."))
            .set(solid("#010801", 0.97))
            .set(json!({ "position": "top", "accent": "#33ff66", "iconSize": 20, "align": "left", "indicator": "line", "startIcon": "dots", "startColor": "accent", "hoverLabel": false, "previews": false }))
            .clock(json!({ "show": "time", "hours": "24", "seconds": true, "blink": true, "weekday": false }))
            .widgets(vec![widget("system", json!({ "show": ["cpu", "ram", "net"], "format": "text", "layout": "inline", "spacing": "wide" }))])
            .icons(hue("accent")),
        t("vaporwave", Gaming, "dock", Words("Vaporwave", "Vaporwave", "Pastel pink and cyan: milky bar, cyan outlines and a big magnifier.", "Rosa y cian pastel: barra lechosa, contornos cian y mucha lupa."))
            .set(glass("#ffd1f3", 0.72, 4.5, 1.7, 1.2, 0.6, 0.0))
            .set(json!({ "accent": "#c2187a", "iconSize": 24, "magnifyScale": 1.9, "radius": 8, "startIcon": "grid", "startColor": "accent", "startMenu": "full", "splitTray": true }))
            .icons(both(hue("accent"), outline("#2de2e6", 2.5))),
        t("cyberpunk", Gaming, "bar", Words("Cyberpunk", "Cyberpunk", "Square warning-yellow bar with black icons and hardware bars.", "Barra recta amarillo de aviso con iconos negros y barras del equipo."))
            .set(solid("#fcee0a", 0.97))
            .set(json!({ "accent": "#0b0b0b", "iconSize": 26, "radius": 0, "align": "left", "indicator": "line", "startIcon": "grid", "startColor": "#0b0b0b", "startMenu": "full", "hoverLabel": false, "trayHover": "square" }))
            .clock(time24())
            .widgets(vec![system(&["cpu", "gpu", "ram"], "bars")])
            .icons(hue("#0b0b0b")),
        t("lava", Gaming, "dock", Words("Lava", "Lava", "Smouldering red glass with icons glowing ember orange.", "Cristal rojo incandescente con iconos que brillan en naranja brasa."))
            .set(glass("#2b0500", 0.86, 3.5, 1.4, 0.9, 0.2, 0.75))
            .set(json!({ "accent": "#ff5a1f", "iconSize": 24, "radius": 26, "startIcon": "lumbak", "startMenu": "full", "notifyPanel": "lumbak" }))
            .widgets(vec![system(&["cpu", "gpu"], "rings")])
            .icons(both(hue("accent"), glow("#ff7a1a", 9.0))),
        t("ice", Gaming, "minimal", Words("Ice", "Hielo", "Pale blue glass with a white rim and icons turned ice blue.", "Cristal azul pálido con filo blanco e iconos teñidos de azul hielo."))
            .set(glass("#d7f1ff", 0.68, 5.0, 1.3, 1.4, 0.9, 0.0))
            .set(json!({ "accent": "#0f6fb8", "iconSize": 24, "radius": 8, "splitStart": true, "splitTray": true, "startColor": "#0f4f86", "startMenu": "full" }))
            .icons(both(hue("#2b8fd6"), shadow())),
        t("rgb", Gaming, "dock", Words("RGB", "RGB", "Black bubbles, rainbow visualizer and every icon with its own glow.", "Burbujas negras, visualizador arcoíris y cada icono con su resplandor."))
            .colors(&["#ff2bd6", "#00e5ff", "#39ff14", "#ffea00", "#ff3d00", "#7c4dff"])
            .set(neon("#050505", 0.94, 0.9))
            .set(json!({ "iconSize": 24, "radius": 10, "splitStart": true, "splitTray": true, "startIcon": "grid", "startMenu": "full", "startColor": "accent" }))
            .clock(time24())
            .widgets(vec![widget("media", json!({ "idle": "hide", "viz": { "on": true, "style": "bars", "color": "rainbow" } })), rigs(&["cpu", "gpu"]), pads(false)])
            .icons(both(glow("accent", 4.0), outline("#ffffff40", 1.0))),
        t("console", Gaming, "dock", Words("Retro console", "Consola retro", "Chunky plum bubbles with every icon on a colored button.", "Burbujas gruesas color ciruela con cada icono sobre un botón de color."))
            .set(solid("#2b2440", 0.96))
            .set(json!({ "accent": "#ffcc33", "iconSize": 28, "barSize": 56, "radius": 30, "magnify": false, "splitStart": true, "splitTray": true, "startColor": "accent", "startMenu": "full" }))
            .clock(time24())
            .icons(plate("#b3315a", 0.95)),
        t("racing", Gaming, "bar", Words("Racing", "Carreras", "Carbon bar on top with a racing-red glow, red icons and the dashboard in bars.", "Barra de carbono arriba con brillo rojo de carreras, iconos rojos y el salpicadero en barras."))
            .set(glass("#111113", 0.94, 0.0, 1.0, 0.6, 0.5, 0.45))
            .set(json!({ "position": "top", "accent": "#ff2a1f", "iconSize": 24, "radius": 0, "align": "left", "indicator": "line", "startIcon": "lumbak", "startMenu": "full" }))
            .clock(time24())
            .widgets(vec![system(&["cpu", "gpu", "ram"], "bars"), widget("peripherals", json!({ "onlyLow": true }))])
            .icons(both(hue("accent"), shadow())),
    ]
}

fn minimal() -> Vec<Theme> {
    vec![
        t("paper", Minimal, "bar", Words("Paper", "Papel", "Flat warm white bar with ink-colored text and no decoration.", "Barra lisa blanco cálido con texto color tinta y sin adornos."))
            .set(solid("#faf8f3", 0.97))
            .set(json!({ "accent": "#2f5d9e", "iconSize": 24, "radius": 0, "startIcon": "grid", "startColor": "#2a2a2e", "startMenu": "grid", "align": "left" }))
            .clock(stacked()),
        t("snow", Minimal, "dock", Words("Snow", "Nieve", "Frosty white pill with a white plate under each icon.", "Píldora blanca escarchada con una placa blanca bajo cada icono."))
            .set(glass("#ffffff", 0.75, 6.0, 1.2, 1.0, 0.7, 0.0))
            .set(json!({ "accent": "#2563eb", "iconSize": 28, "radius": 28, "magnifyScale": 1.4, "startColor": "#334155", "notifyPanel": "lumbak" }))
            .icons(both(plate("#ffffff", 0.95), shadow())),
        t("sand", Minimal, "minimal", Words("Sand", "Arena de playa", "Soft beige pill with terracotta icons and quiet corners.", "Píldora beige suave con iconos terracota y esquinas tranquilas."))
            .set(glass("#e9dcc3", 0.9, 2.0, 1.0, 0.6, 0.3, 0.0))
            .set(json!({ "accent": "#9c4a2a", "iconSize": 24, "radius": 10, "startColor": "#6b3a22" }))
            .clock(time_only())
            .icons(hue("#b4643c")),
        t("mono", Minimal, "minimal", Words("White on black", "Blanco sobre negro", "Black pill with the icons in black and white, nothing else.", "Píldora negra con los iconos en blanco y negro, sin nada más."))
            .set(solid("#0a0a0a", 0.93))
            .set(json!({ "accent": "#ffffff", "iconSize": 24, "radius": 32, "hoverLabel": false }))
            .clock(time_only())
            .icons(hue("#808080")),
        t("ink", Minimal, "grid", Words("Ink", "Tinta", "Blue-black bar with cream icons and a thin line on open apps.", "Barra azul casi negro con iconos crema y una línea fina en las apps abiertas."))
            .set(solid("#0d1526", 0.98))
            .set(json!({ "accent": "#e8d8a8", "iconSize": 24, "indicator": "line", "startIcon": "lumbak", "hoverLabel": false }))
            .clock(stacked())
            .icons(hue("#cbb98a")),
        t("eink", Minimal, "bar", Words("E-ink", "Tinta electrónica", "Grey-white like an e-reader: black icons, no blur, no shine.", "Gris claro como un lector electrónico: iconos negros, sin desenfoque ni brillos."))
            .set(solid("#e6e6e2", 1.0))
            .set(json!({ "accent": "#111111", "iconSize": 22, "radius": 0, "align": "left", "indicator": "line", "hoverLabel": false, "previews": false, "peek": false, "startIcon": "grid", "startColor": "#111111", "trayHover": "none" }))
            .clock(json!({ "show": "both", "hours": "24", "dateStyle": "short", "weekday": true, "layout": "inline", "weight": "bold" }))
            .icons(hue("#161616")),
        t("essentials", Minimal, "minimal", Words("The essentials", "Lo imprescindible", "A tiny see-through pill: icons, clock and not a single extra.", "Una píldora transparente y diminuta: iconos, reloj y ni un extra."))
            .set(json!({ "style": "clear", "accent": "#cfd8ff", "iconSize": 20, "radius": 30, "hoverLabel": false, "previews": false, "peek": false }))
            .clock(time_only())
            .icons(shadow()),
        t("porcelain", Minimal, "dock", Words("Porcelain", "Porcelana", "White bubbles apart, shadowed icons and a calm blue.", "Burbujas blancas separadas, iconos con sombra y un azul sereno."))
            .set(json!({ "style": "white", "accent": "#4a6fd4", "iconSize": 24, "radius": 30, "magnify": false, "splitStart": true, "splitTray": true, "startIcon": "dots", "startColor": "#34405c" }))
            .clock(time_only())
            .icons(shadow()),
    ]
}

fn palettes() -> Vec<Theme> {
    vec![
        // Everything in one colour, any: the card's dots, or their own.
        t("onecolor", Palettes, "minimal", Words("One color", "Un solo color", "Dark pill with your icons, Start and marks in the one color you pick.", "Píldora oscura con tus iconos, Inicio y las marcas del color que elijas."))
            .colors(&["#4f9dff", "#3ecf6e", "#ffb02e", "#ff5a5a", "#ff5fa2", "#a970ff"])
            .set(glass("#101114", 0.9, 3.0, 1.0, 0.4, 0.14, 0.0))
            .set(json!({ "iconSize": 24, "radius": 20, "startIcon": "grid", "startColor": "accent", "notifyPanel": "lumbak" }))
            .icons(hue("accent")),
        t("onecolor-light", Palettes, "bar", Words("One color, light", "Un solo color, clara", "White bar with your icons, Start and marks in the one color you pick.", "Barra blanca con tus iconos, Inicio y las marcas del color que elijas."))
            .colors(&["#2563eb", "#15803d", "#b45309", "#c81e3a", "#be185d", "#7c3aed"])
            .set(glass("#fafafa", 0.92, 3.0, 1.0, 0.4, 0.2, 0.0))
            .set(json!({ "iconSize": 24, "radius": 0, "indicator": "line", "startIcon": "grid", "startColor": "accent", "notifyPanel": "lumbak" }))
            .clock(stacked())
            .icons(hue("accent")),
        t("nord", Palettes, "dock", Words("Nord", "Nord", "Arctic blue-grey floating bar with frost-blue icons.", "Barra flotante gris azulado ártico con iconos azul escarcha."))
            .set(glass("#2e3440", 0.92, 3.0, 1.0, 0.5, 0.2, 0.0))
            .set(json!({ "accent": "#88c0d0", "iconSize": 24, "radius": 12, "magnifyScale": 1.4, "startColor": "accent", "notifyPanel": "lumbak" }))
            .icons(hue("accent")),
        t("dracula", Palettes, "bar", Words("Dracula", "Dracula", "Dark violet bar with a pink accent and purple outlines on the icons.", "Barra violeta oscura con acento rosa e iconos con contorno morado."))
            .set(solid("#282a36", 0.96))
            .set(json!({ "accent": "#ff79c6", "iconSize": 24, "radius": 0, "indicator": "line", "align": "left", "startIcon": "lumbak", "startMenu": "grid" }))
            .clock(stacked())
            .icons(both(hue("accent"), outline("#bd93f9", 1.5))),
        t("catppuccin", Palettes, "minimal", Words("Catppuccin Mocha", "Catppuccin Mocha", "Soft mocha pill, mauve accent and a plate under each icon.", "Píldora mocha suave, acento malva y una placa bajo cada icono."))
            .set(glass("#1e1e2e", 0.93, 2.5, 1.0, 0.4, 0.14, 0.0))
            .set(json!({ "accent": "#cba6f7", "iconSize": 28, "radius": 24, "startColor": "accent", "splitTray": true, "notifyPanel": "lumbak" }))
            .icons(both(hue("accent"), plate("#313244", 1.0))),
        t("latte", Palettes, "dock", Words("Catppuccin Latte", "Catppuccin Latte", "Light latte bar on top with a purple accent and shadowed icons.", "Barra latte clara arriba con acento morado e iconos con sombra."))
            .set(solid("#eff1f5", 0.95))
            .set(json!({ "position": "top", "accent": "#8839ef", "iconSize": 24, "radius": 14, "magnify": false, "startColor": "#8839ef" }))
            .clock(inline_date())
            .icons(both(hue("accent"), shadow())),
        t("gruvbox", Palettes, "grid", Words("Gruvbox", "Gruvbox", "Retro warm brown bar with an orange accent and square corners.", "Barra marrón cálida de aire retro con acento naranja y esquinas rectas."))
            .set(solid("#282828", 0.98))
            .set(json!({ "accent": "#fe8019", "iconSize": 26, "align": "left", "indicator": "flat", "hoverStyle": "button", "startColor": "#fabd2f", "trayHover": "square" }))
            .clock(time24())
            .widgets(vec![system(&["cpu", "ram"], "text")])
            .icons(hue("#d79921")),
        t("solarized-dark", Palettes, "bar", Words("Solarized dark", "Solarized oscuro", "Deep teal bar down the left with cyan and yellow touches.", "Barra verde azulado a la izquierda con toques cian y amarillo."))
            .set(solid("#002b36", 0.97))
            .set(json!({ "position": "left", "accent": "#2aa198", "iconSize": 24, "radius": 0, "startIcon": "dots", "startColor": "#b58900", "startMenu": "grid" }))
            .clock(time24())
            .icons(hue("accent")),
        t("solarized-light", Palettes, "minimal", Words("Solarized light", "Solarized claro", "Cream pill with the Solarized blue and soft sand plates.", "Píldora crema con el azul de Solarized y placas color arena."))
            .set(solid("#fdf6e3", 0.96))
            .set(json!({ "accent": "#268bd2", "iconSize": 28, "radius": 8, "startColor": "#cb4b16", "startIcon": "grid" }))
            .clock(time_only())
            .icons(both(hue("accent"), plate("#eee8d5", 1.0))),
        t("tokyo", Palettes, "dock", Words("Tokyo Night", "Tokyo Night", "Indigo night glass with a violet glow around the icons.", "Cristal índigo nocturno con un resplandor violeta en los iconos."))
            .set(glass("#1a1b26", 0.88, 3.5, 1.3, 0.6, 0.2, 0.3))
            .set(json!({ "accent": "#7aa2f7", "iconSize": 24, "radius": 16, "startIcon": "lumbak", "splitStart": true, "notifyPanel": "lumbak" }))
            .widgets(vec![quiet_music(180)])
            .icons(both(hue("accent"), glow("#bb9af780", 7.0))),
        t("rose-pine", Palettes, "minimal", Words("Rosé Pine", "Rosé Pine", "Muted plum pill with rose and gold, icons tinted iris.", "Píldora ciruela apagada con rosa y oro e iconos teñidos de lila."))
            .set(solid("#191724", 0.94))
            .set(json!({ "accent": "#ebbcba", "iconSize": 24, "radius": 30, "startColor": "#f6c177", "splitStart": true }))
            .clock(time_only())
            .icons(hue("#c4a7e7")),
        t("rose-dawn", Palettes, "bar", Words("Rosé Pine Dawn", "Rosé Pine Dawn", "Warm dawn-white bar with pine and rose accents.", "Barra blanco amanecer con acentos verde pino y rosa."))
            .set(solid("#faf4ed", 0.97))
            .set(json!({ "accent": "#286983", "iconSize": 26, "radius": 0, "indicator": "line", "startIcon": "lumbak", "startColor": "#b4637a", "startMenu": "windows" }))
            .icons(both(hue("accent"), shadow())),
        t("onedark", Palettes, "grid", Words("One Dark", "One Dark", "Code-editor grey bar with a blue line on open apps and Start with search.", "Barra gris de editor de código con línea azul en las apps abiertas e Inicio con búsqueda."))
            .set(solid("#282c34", 0.97))
            .set(json!({ "accent": "#61afef", "iconSize": 26, "indicator": "line", "startColor": "#c678dd", "previewDelay": 300 }))
            .clock(stacked())
            .widgets(vec![quiet_music(160)])
            .icons(hue("accent")),
        t("monokai", Palettes, "bar", Words("Monokai", "Monokai", "Olive-black bar on top with hot pink, lime and yellow.", "Barra negro oliva arriba con rosa intenso, lima y amarillo."))
            .set(solid("#272822", 0.98))
            .set(json!({ "position": "top", "accent": "#a6e22e", "iconSize": 24, "radius": 6, "align": "left", "startIcon": "grid", "startColor": "#f92672", "startMenu": "grid", "trayHover": "square" }))
            .clock(time24())
            .icons(both(hue("accent"), outline("#e6db74a0", 1.0))),
        t("everforest", Palettes, "dock", Words("Everforest", "Everforest", "Green-grey forest palette with moss plates and soft corners.", "Paleta verde grisácea de bosque con placas musgo y esquinas suaves."))
            .set(solid("#2d353b", 0.95))
            .set(json!({ "accent": "#a7c080", "iconSize": 28, "radius": 18, "magnifyScale": 1.3, "startColor": "accent", "startIcon": "dots" }))
            .clock(time_only())
            .icons(both(hue("accent"), plate("#475258", 1.0))),
    ]
}

fn nature() -> Vec<Theme> {
    vec![
        t("ocean", Nature, "dock", Words("Ocean", "Océano", "Deep-sea glass, sea-tinted icons and the music as a wave.", "Cristal de mar profundo, iconos teñidos de mar y la música en una ola."))
            .set(glass("#04243d", 0.72, 5.0, 1.6, 1.0, 0.35, 0.0))
            .set(json!({ "accent": "#38c6e0", "iconSize": 24, "radius": 32, "magnifyScale": 1.7, "startIcon": "dots", "startColor": "accent" }))
            .widgets(vec![music("line")])
            .icons(hue("#38c6e0")),
        t("forest", Nature, "bar", Words("Forest", "Bosque", "Dark pine bar with leaf-green lines on open apps and shadowed icons.", "Barra verde pino con líneas verde hoja en las apps abiertas e iconos con sombra."))
            .set(solid("#10281c", 0.94))
            .set(json!({ "accent": "#7bd88f", "iconSize": 28, "radius": 0, "indicator": "line", "startIcon": "lumbak", "startMenu": "windows" }))
            .clock(stacked())
            .icons(both(hue("accent"), shadow())),
        t("sunset", Nature, "minimal", Words("Sunset", "Atardecer", "Wine-colored pill with icons glowing like the last light.", "Píldora color vino con iconos encendidos como la última luz."))
            .set(glass("#4a1a2c", 0.72, 4.0, 1.8, 1.2, 0.4, 0.0))
            .set(json!({ "accent": "#ffb26b", "iconSize": 24, "radius": 32, "magnify": true, "magnifyScale": 1.5, "startIcon": "lumbak" }))
            .clock(time_only())
            .icons(both(hue("accent"), glow("#ff8a5c90", 8.0))),
        t("aurora", Nature, "dock", Words("Aurora", "Aurora", "Night glass on top with a teal glow, teal icons with a violet halo and bubbles spread out.", "Cristal nocturno arriba con brillo turquesa, iconos turquesa con halo violeta y burbujas repartidas."))
            .set(glass("#07142b", 0.62, 5.5, 1.9, 1.0, 0.3, 0.6))
            .set(json!({ "position": "top", "accent": "#3fffc2", "iconSize": 24, "radius": 24, "spread": true, "splitStart": true, "splitTray": true, "startColor": "accent" }))
            .icons(both(hue("accent"), glow("#a56bff", 7.0))),
        t("lavender", Nature, "minimal", Words("Lavender", "Lavanda", "Pale lavender pill with purple plates and a light frost.", "Píldora lavanda clara con placas moradas y un leve esmerilado."))
            .set(glass("#e6dcff", 0.82, 4.0, 1.3, 1.0, 0.6, 0.0))
            .set(json!({ "accent": "#6d4fc4", "iconSize": 28, "radius": 22, "startColor": "#4d3596", "splitStart": true }))
            .clock(time_only())
            .icons(both(hue("accent"), plate("#7c5cd640", 1.0))),
        t("sakura", Nature, "dock", Words("Cherry blossom", "Cerezo en flor", "Blush white glass with pink-tinted icons and very round corners.", "Cristal blanco rosado con iconos teñidos de rosa y esquinas muy redondas."))
            .set(glass("#ffe4ee", 0.82, 4.0, 1.4, 1.2, 0.5, 0.0))
            .set(json!({ "accent": "#c43b6d", "iconSize": 24, "radius": 32, "magnifyScale": 1.5, "startColor": "#b02f61", "startIcon": "dots" }))
            .icons(both(hue("#e0558a"), shadow())),
        t("coffee", Nature, "grid", Words("Coffee", "Café", "Roasted brown bar with caramel icons and accent.", "Barra marrón tostado con iconos y acento color caramelo."))
            .set(solid("#2a1c14", 0.95))
            .set(json!({ "accent": "#d9a066", "iconSize": 28, "indicator": "flat", "hoverStyle": "button", "align": "left", "startColor": "accent", "startIcon": "orb" }))
            .clock(stacked())
            .icons(hue("accent")),
        t("midnight-sky", Nature, "minimal", Words("Night sky", "Cielo nocturno", "Navy pill, pale icons with a faint white halo and only the clock.", "Píldora azul noche, iconos pálidos con un leve halo blanco y solo el reloj."))
            .set(json!({ "style": "midnight", "accent": "#bcd0ff", "iconSize": 24, "radius": 26, "hoverLabel": false }))
            .clock(time_only())
            .icons(both(hue("#93a8e6"), glow("#ffffff40", 4.0))),
        t("autumn", Nature, "bar", Words("Autumn", "Otoño", "Rust-colored bar with icons warmed towards orange.", "Barra color óxido con los iconos calentados hacia el naranja."))
            .set(solid("#4a2410", 0.93))
            .set(json!({ "accent": "#f0a63a", "iconSize": 24, "radius": 8, "align": "left", "startIcon": "grid", "startColor": "accent", "startMenu": "classic" }))
            .icons(hue("#e8862f")),
    ]
}

fn glassy() -> Vec<Theme> {
    vec![
        t("liquid", Glassy, "dock", Words("Liquid glass", "Cristal líquido", "Almost invisible glass that lets the wallpaper through, big icons and magnifier.", "Cristal casi invisible que deja ver el fondo, iconos grandes y lupa."))
            .set(glass("#ffffff", 0.06, 2.0, 1.8, 1.5, 0.45, 0.0))
            .set(json!({ "accent": "#7cc4ff", "iconSize": 28, "magnifyScale": 1.9, "radius": 32, "notifyPanel": "lumbak" }))
            .icons(shadow()),
        t("crystal", Glassy, "dock", Words("Crystal", "Cristal tallado", "Clear bubbles with a bright rim and a thin white outline on the icons.", "Burbujas transparentes con filo brillante y un fino contorno blanco en los iconos."))
            .set(glass("#ffffff", 0.0, 0.8, 1.4, 1.5, 1.0, 0.0))
            .set(json!({ "accent": "#ffffff", "iconSize": 24, "radius": 14, "splitStart": true, "splitTray": true, "startIcon": "dots" }))
            .icons(outline("#ffffffb0", 1.0)),
        t("smoke", Glassy, "minimal", Words("Smoke", "Humo", "Smoked grey glass with colorless icons that stay out of the way.", "Cristal ahumado gris con iconos sin color que no llaman la atención."))
            .set(glass("#3a3a40", 0.62, 6.0, 0.3, 0.5, 0.2, 0.0))
            .set(json!({ "accent": "#e4e4e8", "iconSize": 24, "radius": 16, "startIcon": "lumbak" }))
            .icons(hue("#9a9aa2")),
        t("bubblegum", Glassy, "dock", Words("Bubble gum", "Chicle", "Glossy pink glass, very round, with every icon on a white sweet.", "Cristal rosa brillante, muy redondo, con cada icono sobre un caramelo blanco."))
            .set(glass("#ffc2e2", 0.75, 3.0, 1.7, 1.5, 0.8, 0.0))
            .set(json!({ "accent": "#b01670", "iconSize": 28, "radius": 32, "startColor": "#8a1257", "splitStart": true, "splitTray": true }))
            .icons(both(hue("accent"), both(plate("#ffffffd0", 0.95), shadow()))),
        t("frost-top", Glassy, "bar", Words("Frosted top", "Escarcha superior", "Frosted bar against the top edge: the blur does all the work.", "Barra esmerilada pegada arriba, donde el desenfoque lo hace todo."))
            .set(glass("#c9d6ee", 0.22, 6.0, 1.7, 1.0, 0.3, 0.0))
            .set(json!({ "position": "top", "accent": "#8fb8ff", "iconSize": 24, "radius": 0, "startIcon": "win11", "startMenu": "windows" }))
            .clock(inline_date()),
        t("obsidian", Glassy, "dock", Words("Obsidian", "Obsidiana", "Polished black glass with a sharp highlight and plates in your color.", "Cristal negro pulido con un reflejo marcado y placas del color que elijas."))
            .colors(&["#4f9dff", "#ff5fa2", "#3ecf6e", "#ffb02e", "#a970ff", "#ff5a5a"])
            .set(glass("#040406", 0.82, 4.0, 1.5, 1.5, 0.45, 0.0))
            .set(json!({ "iconSize": 28, "radius": 20, "magnifyScale": 1.5, "startColor": "accent", "notifyPanel": "lumbak" }))
            .icons(plate("accent", 0.95)),
    ]
}
