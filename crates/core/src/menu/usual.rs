//! The pages of Windows' settings that everybody looks for: what is found of them where Windows keeps no list of its own
//! (before Windows 11). Elsewhere that list is read, and this is not used.
use crate::search::{Item, LINK};

/// (Its name in English, in Spanish, other words people type for it, what opens it.)
const PAGES: &[(&str, &str, &str, &str)] = &[
    ("Bluetooth & devices", "Bluetooth y dispositivos", "bt devices dispositivos", "bluetooth"),
    ("Printers & scanners", "Impresoras y escáneres", "printer impresora scanner", "printers"),
    ("Mouse", "Mouse", "raton ratón cursor pointer puntero", "mousetouchpad"),
    ("Touchpad", "Panel táctil", "touchpad trackpad", "devices-touchpad"),
    ("Display", "Pantalla", "monitor screen resolution resolucion scale escala brightness brillo hdr", "display"),
    ("Night light", "Luz nocturna", "night light blue light luz azul", "nightlight"),
    ("Sound", "Sonido", "audio volume volumen speakers altavoces microphone microfono", "sound"),
    ("Volume mixer", "Mezclador de volumen", "mixer mezclador volume volumen", "apps-volume"),
    ("Notifications", "Notificaciones", "notifications avisos do not disturb no molestar", "notifications"),
    ("Focus", "Concentración", "focus foco", "focus"),
    ("Power & battery", "Energía y batería", "power energia battery bateria sleep suspender", "powersleep"),
    ("Storage", "Almacenamiento", "disk disco space espacio storage sense", "storagesense"),
    ("Multitasking", "Multitarea", "snap alt tab desktops escritorios", "multitasking"),
    ("Clipboard", "Portapapeles", "clipboard history historial", "clipboard"),
    ("About", "Información", "about acerca pc name nombre del equipo specs rename", "about"),
    ("Windows Update", "Windows Update", "update actualizar actualizaciones", "windowsupdate"),
    ("Wi-Fi", "Wi-Fi", "wifi wireless inalambrica network red", "network-wifi"),
    ("Network & internet", "Red e Internet", "network red internet ethernet", "network"),
    ("VPN", "VPN", "vpn", "network-vpn"),
    ("Proxy", "Proxy", "proxy", "network-proxy"),
    ("Airplane mode", "Modo avión", "airplane avion flight", "network-airplanemode"),
    ("Mobile hotspot", "Zona con cobertura inalámbrica móvil", "hotspot tethering compartir", "network-mobilehotspot"),
    ("Background", "Fondo", "wallpaper fondo de pantalla background", "personalization-background"),
    ("Colors", "Colores", "colors accent acento dark mode modo oscuro light claro theme", "colors"),
    ("Themes", "Temas", "themes temas", "themes"),
    ("Lock screen", "Pantalla de bloqueo", "lock screen bloqueo", "lockscreen"),
    ("Fonts", "Fuentes", "fonts fuentes tipografias", "fonts"),
    ("Taskbar", "Barra de tareas", "taskbar barra", "taskbar"),
    ("Installed apps", "Aplicaciones instaladas", "uninstall desinstalar programs programas apps aplicaciones", "appsfeatures"),
    ("Default apps", "Aplicaciones predeterminadas", "default predeterminadas open with abrir con", "defaultapps"),
    ("Startup apps", "Aplicaciones de arranque", "startup inicio arranque autostart", "startupapps"),
    ("Optional features", "Características opcionales", "features caracteristicas", "optionalfeatures"),
    ("Your info", "Tu información", "account cuenta profile perfil picture foto", "yourinfo"),
    ("Sign-in options", "Opciones de inicio de sesión", "password contrasena pin hello fingerprint huella login", "signinoptions"),
    ("Email & accounts", "Correo electrónico y cuentas", "email correo accounts cuentas", "emailandaccounts"),
    ("Date & time", "Fecha y hora", "date fecha time hora clock reloj timezone zona horaria", "dateandtime"),
    ("Language & region", "Idioma y región", "language idioma region keyboard teclado", "regionlanguage"),
    ("Typing", "Escritura", "typing escritura autocorrect autocorreccion", "typing"),
    ("Game Mode", "Modo de juego", "game juego gaming", "gaming-gamemode"),
    ("Accessibility", "Accesibilidad", "accessibility accesibilidad", "easeofaccess"),
    ("Text size", "Tamaño del texto", "text size tamano letra font", "easeofaccess-display"),
    ("Magnifier", "Lupa", "magnifier lupa zoom", "easeofaccess-magnifier"),
    ("Narrator", "Narrador", "narrator narrador screen reader", "easeofaccess-narrator"),
    ("Privacy & security", "Privacidad y seguridad", "privacy privacidad security seguridad permissions permisos", "privacy"),
    ("Windows Security", "Seguridad de Windows", "defender antivirus firewall security seguridad", "windowsdefender"),
    ("Camera", "Cámara", "camera camara webcam", "privacy-webcam"),
    ("Microphone", "Micrófono", "microphone microfono mic", "privacy-microphone"),
    ("Location", "Ubicación", "location ubicacion gps", "privacy-location"),
    ("Recovery", "Recuperación", "recovery recuperacion reset restablecer", "recovery"),
    ("Activation", "Activación", "activation activacion product key clave", "activation"),
    ("Troubleshoot", "Solucionar problemas", "troubleshoot solucionar problemas", "troubleshoot"),
    ("For developers", "Para programadores", "developer developers desarrolladores programadores", "developers"),
];

/// Those pages, by their names in Spanish or in English, and found by the other's too.
pub fn pages(spanish: bool) -> Vec<Item> {
    let page = |&(english, theirs, words, to): &(&str, &str, &str, &str)| {
        let (name, other) = if spanish { (theirs, english) } else { (english, theirs) };
        Item { name: name.into(), key: format!("{LINK}ms-settings:{to}"), phrases: format!("{other};{}", words.replace(' ', ";")), ..Item::default() }
    };
    PAGES.iter().map(page).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::{Index, Started};

    #[test]
    fn they_are_found_in_both_languages() {
        let index = Index::new(pages(true));
        let first = |typed| index.search(typed, &Started::default(), 9).first().map(|i| index.entries()[*i].key.strip_prefix("page:link:ms-settings:").unwrap());
        for (typed, to) in [("bluetooth", "bluetooth"), ("pantalla", "display"), ("display", "display"), ("wallpaper", "personalization-background"), ("desinstalar", "appsfeatures")] {
            assert_eq!(first(typed), Some(to));
        }
    }
}
