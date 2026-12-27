//! What is listened for: the wake phrase, a stop, and the orders as they are said. `#` is a figure up to a hundred, `*` the
//! name of an app, and `~` whatever is dictated. Each is one that `parse` knows once it is heard (a test says them all).

pub struct Spoken {
    pub wake: &'static [&'static str],
    pub stop: &'static [&'static str],
    pub orders: &'static [&'static str],
    units: [&'static str; 30],
    tens: [&'static str; 11],
    and: &'static str,
}

pub static SPANISH: Spoken = Spoken {
    wake: &["oye lumbi", "hey lumbi", "ey lumbi"],
    stop: &[
        "para", "para ya", "no para", "no no para", "no no no para", "espera para", "párate", "detente", "stop", "cancela", "cancélalo", "no cancela", "quieto",
        "para vamos a hacer otra cosa", "no no para vamos a hacer otra cosa", "para otra cosa", "vamos a hacer otra cosa", "otra cosa",
    ],
    orders: &[
        "abre *", "cierra *", "cambia a *", "busca ~", "busca en internet ~",
        "sube el volumen", "baja el volumen", "más alto", "más bajo", "volumen #", "volumen al #", "pon el volumen al #", "sube el volumen al #", "baja el volumen al #", "volumen al máximo",
        "silencia", "silencia el sonido", "quita el silencio", "sube el brillo", "baja el brillo", "brillo #", "brillo al #", "pon el brillo al #", "sube el brillo al #", "baja el brillo al #",
        "activa el wifi", "desactiva el wifi", "activa el bluetooth", "desactiva el bluetooth", "activa no molestar", "desactiva no molestar", "activa el modo no molestar", "desactiva el modo no molestar",
        "pon música", "reanuda", "pausa", "pausa la música", "para la música", "siguiente", "siguiente canción", "anterior", "canción anterior",
        "captura de pantalla", "haz una captura", "bloquea el ordenador", "bloquea el equipo", "muestra el escritorio", "minimiza todo",
        "temporizador de un minuto", "temporizador de # minutos", "temporizador de # segundos", "temporizador de media hora", "temporizador de una hora", "pon un temporizador de # minutos",
        "pon un temporizador de media hora", "pon un temporizador de una hora", "avísame en # minutos", "avísame en una hora",
        "qué puedes hacer", "qué sabes hacer",
        "abre la configuración", "abre la configuración de sonido", "abre la configuración de pantalla", "abre la configuración de red", "abre la configuración de bluetooth",
    ],
    units: [
        "cero", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez", "once", "doce", "trece", "catorce", "quince", "dieciséis", "diecisiete", "dieciocho", "diecinueve",
        "veinte", "veintiuno", "veintidós", "veintitrés", "veinticuatro", "veinticinco", "veintiséis", "veintisiete", "veintiocho", "veintinueve",
    ],
    tens: ["", "", "", "treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa", "cien"],
    and: " y ",
};

pub static ENGLISH: Spoken = Spoken {
    wake: &["hey lumbi", "okay lumbi"],
    stop: &[
        "stop", "stop it", "no stop", "no no stop", "wait stop", "cancel", "cancel that", "no cancel",
        "stop let's do something else", "no no stop let's do something else", "cancel something else", "let's do something else", "something else",
    ],
    orders: &[
        "open *", "launch *", "close *", "switch to *", "search for ~", "search the web for ~",
        "turn up the volume", "turn down the volume", "turn the volume up", "turn the volume down", "louder", "quieter", "volume #", "volume to #", "set the volume to #", "volume to maximum",
        "mute", "mute the sound", "unmute", "turn up the brightness", "turn down the brightness", "brightness #", "brightness to #", "set the brightness to #",
        "turn on wifi", "turn off wifi", "turn on bluetooth", "turn off bluetooth", "turn on do not disturb", "turn off do not disturb",
        "play", "play music", "resume", "pause", "pause the music", "stop the music", "next", "next song", "previous", "previous song",
        "take a screenshot", "lock the pc", "lock the computer", "show the desktop", "minimize everything",
        "timer for one minute", "timer for # minutes", "timer for # seconds", "timer for half an hour", "timer for an hour", "set a timer for # minutes", "set a timer for an hour",
        "what can you do",
        "open settings", "open sound settings", "open display settings", "open network settings", "open bluetooth settings",
    ],
    units: [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
        "twenty", "twenty one", "twenty two", "twenty three", "twenty four", "twenty five", "twenty six", "twenty seven", "twenty eight", "twenty nine",
    ],
    tens: ["", "", "", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety", "hundred"],
    and: " ",
};

impl Spoken {
    /// Each figure from nothing to a hundred, as it is said.
    pub fn figures(&self) -> impl Iterator<Item = String> {
        (0..=100).map(|n| match (n / 10, n % 10) {
            _ if n < 30 => self.units[n].into(),
            (tens, 0) => self.tens[tens].into(),
            (tens, unit) => format!("{}{}{}", self.tens[tens], self.and, self.units[unit]),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lumbi::{Action, orders::figures, parse};
    use crate::search::fold;

    #[test]
    fn all_that_is_listened_for_is_an_order() {
        for spoken in [&SPANISH, &ENGLISH] {
            for order in spoken.orders {
                for n in ["cinco", "forty"] {
                    let said = order.replace('#', n).replace('*', "Paint").replace('~', "fotos de gatos");
                    assert!(parse(&said).is_some_and(|a| a != Action::Stop && a != Action::Listen), "{said}");
                }
            }
            for stop in spoken.stop {
                let other = stop.contains("otra cosa") || stop.contains("something else");
                assert!(parse(stop) == Some(if other { Action::Listen } else { Action::Stop }), "{stop}");
            }
            assert!(spoken.wake.iter().all(|w| parse(w).is_none()));
            for (n, said) in spoken.figures().enumerate() { assert_eq!(figures(&fold(&said)), n.to_string(), "{said}"); }
        }
    }
}
