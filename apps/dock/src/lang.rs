//! The dock's UI language: Settings' `lang` ("es" / "en", or "auto" = Windows').
use std::sync::OnceLock;
use windows::Win32::Globalization::GetUserDefaultLocaleName;

/// The user's Windows locale ("es-ES", "en-US"...), read once.
/// ponytail: a regional-format change shows after a dock restart.
pub fn locale_name() -> &'static str {
    static NAME: OnceLock<String> = OnceLock::new();
    NAME.get_or_init(|| {
        let mut buf = [0u16; 85];
        let n = unsafe { GetUserDefaultLocaleName(&mut buf) }.max(1) as usize - 1;
        String::from_utf16_lossy(&buf[..n])
    })
}

/// The UI language is Spanish (`lang`, or Windows' for "auto").
pub fn is_es(lang: &str) -> bool {
    match lang {
        "es" => true,
        "en" => false,
        _ => locale_name().to_lowercase().starts_with("es"),
    }
}

/// `util.ts locale()`: Windows' locale when it is in the UI language, else that language's default
/// (dates and numbers in the UI language, with the user's regional variant when it matches).
pub fn locale(es: bool) -> &'static str {
    let sys = locale_name();
    if sys.to_lowercase().starts_with(if es { "es" } else { "en" }) {
        sys
    } else if es {
        "es-ES"
    } else {
        "en-US"
    }
}

/// `let t = tr(es);` then `t("Open", "Abrir")`.
pub fn tr(es: bool) -> impl Fn(&'static str, &'static str) -> &'static str + Copy {
    move |en, sp| if es { sp } else { en }
}
