//! The tiles that turn something on, and those that open something of Windows'.
use super::*;

/// For the whole row and for half of it. What Windows doesn't tell how it is says what it is for, or the key Windows has for it.
pub(super) fn says(tile: Tile, q: &Quick) -> Vec<String> {
    let say = crate::say::<&'static str>;
    if let (Tile::Saver, Some(battery)) = (tile, q.battery) {
        let n = battery.percent;
        let whole = crate::say(format!("{n}% battery · saves power"), format!("{n}% batería · gasta menos"));
        let half = whole.split(" ·").next().unwrap_or_default().to_string();
        return vec![whole, half];
    }
    let two = match (tile, q.state.on(tile)) {
        (Tile::Quiet, Some(true)) => [say("On · only alarms and priority", "Activado · solo alarmas y prioridad"), say("Only priority", "Solo urgentes")],
        (Tile::Quiet, Some(false)) => [say("Off · all notifications show", "Desactivado · llegan todos los avisos"), say("All come in", "Llega todo")],
        (Tile::Quiet, None) => [say("Hides notification pop-ups", "Oculta los avisos emergentes"), say("Fewer alerts", "Menos avisos")],
        (Tile::Dark, Some(true)) => [say("On · Windows and apps in dark", "Activado · Windows y apps en oscuro"), say("All in dark", "Todo oscuro")],
        (Tile::Dark, Some(false)) => [say("Off · Windows and apps in light", "Desactivado · Windows y apps en claro"), say("All in light", "Todo en claro")],
        (Tile::Dark, None) => [say("Dark colours for Windows and apps", "Colores oscuros en Windows y apps"), say("Easy on eyes", "Menos brillo")],
        (Tile::Awake, Some(true)) => [say("On · the screen stays on", "Activado · la pantalla no se apaga"), say("Screen stays", "No se apaga")],
        (Tile::Awake, _) => [say("Off · sleeps as usual", "Desactivado · reposo como siempre"), say("As usual", "Con reposo")],
        (Tile::Night, _) => [say("Warmer colours, easier at night", "Colores cálidos para la noche"), say("Warm colours", "Más cálido")],
        (Tile::Saver, _) => [say("Makes the battery last longer", "Hace que la batería dure más"), say("Uses less", "Gasta menos")],
        (Tile::Airplane, _) => [say("Turns Wi-Fi and Bluetooth off", "Apaga el Wi-Fi y el Bluetooth"), say("Radios off", "Sin radios")],
        (Tile::Hotspot, _) => [say("Shares your Internet over Wi-Fi", "Comparte tu Internet por Wi-Fi"), say("Share the net", "Da Internet")],
        (Tile::Snip, _) => [say("Part of the screen · Win+Shift+S", "Parte de la pantalla · Win+Shift+S"), "Win+Shift+S"],
        (Tile::Picker, _) => [say("Click a colour, copy its code", "Clic en un color y copia su código"), say("Copies code", "Copia código")],
        (Tile::Cast, _) => [say("Your screen on a TV · Win+K", "Tu pantalla en la tele · Win+K"), "Win+K"],
        (Tile::Project, _) => [say("Duplicate or extend · Win+P", "Duplicar o ampliar · Win+P"), "Win+P"],
        (Tile::Access, _) => [say("Text size, contrast, zoom · Win+U", "Texto, contraste, zoom · Win+U"), say("Text, zoom", "Texto y zoom")],
        (Tile::Captions, _) => [say("Live captions · Win+Ctrl+L", "Subtítulos en directo · Win+Ctrl+L"), "Win+Ctrl+L"],
        (Tile::Sharing, _) => [say("Send to your phone and nearby PCs", "Envía al móvil y a PC cercanos"), say("To nearby PCs", "PC cercanos")],
        _ => return Vec::new(),
    };
    two.map(String::from).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bar::quick::tests::told;
    use lumbak_core::settings::{Font, Language, Settings};
    use lumbak_platform::status::{Battery, Network};

    /// Each tile says its two ways in each language and state: the whole row's first, both with room, never the tile's name.
    #[test]
    fn the_switches_say_what_fits() -> Result<()> {
        const MINE: [Tile; 14] = [Tile::Quiet, Tile::Dark, Tile::Awake, Tile::Night, Tile::Saver, Tile::Airplane, Tile::Hotspot, Tile::Snip, Tile::Picker, Tile::Cast, Tile::Project, Tile::Access, Tile::Captions, Tile::Sharing];
        let mut wrong = Vec::new();
        for (language, font) in [Language::En, Language::Es, Language::PtBr].into_iter().flat_map(|language| [Font::Inter, Font::Windows].map(|font| (language, font))) {
            crate::lang::choose(language);
            told(&Settings { font, ..Settings::default() }, |bar, _| {
                let inner = WIDE - 2.0 * EDGE;
                let rooms = [inner - 44.0 - ENDS, (inner - GAP) / 2.0 - 44.0 - ENDS];
                let network = Network::default();
                for (is, battery) in [(None, None), (Some(false), None), (Some(true), Some(Battery { percent: 100, charging: true, plugged: true }))] {
                    let state = State { quiet: is, dark: is, awake: is == Some(true), ..State::default() };
                    let q = Quick { sound: None, outputs: &[], apps: None, screens: &[], state, network: &network, devices: &[], battery, known: true, leaving: false };
                    for tile in MINE {
                        let lines = says(tile, &q);
                        assert_eq!(lines.len(), 2, "{tile:?}");
                        assert!(lines[0].chars().count() > lines[1].chars().count() && lines[1].chars().count() <= 14, "{lines:?}");
                        for (line, room) in lines.iter().zip(rooms) {
                            let wide = bar.dim.measure(line)?.0;
                            if wide > room || line == super::super::super::told(tile).1 {
                                wrong.push(format!("{language:?} {font:?}: {line}, {wide} of {room}"));
                            }
                        }
                    }
                }
                Ok(())
            })?;
        }
        crate::lang::choose(Language::En);
        assert!(wrong.is_empty(), "{wrong:#?}");
        Ok(())
    }
}
