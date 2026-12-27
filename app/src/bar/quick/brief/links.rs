//! The network's tile, the Bluetooth's, the sound's and the power's.
use super::*;

pub(super) fn says(tile: Tile, q: &Quick) -> Vec<String> {
    let say = |english, spanish| crate::say::<&str>(english, spanish);
    let with = |one: &str, other: &str| [one, " · ", other].concat();
    match tile {
        Tile::Network => {
            let Network { kind, internet, name } = q.network;
            match (*kind, q.state.wifi) {
                (NetworkKind::None, _) => Vec::new(),
                // (It matters beside another too.)
                _ if !internet => {
                    let lost = say("No Internet", "Sin Internet");
                    vec![with(lost, name), lost.into()]
                }
                (NetworkKind::Wifi { bars }, _) => {
                    let how = match bars {
                        0 | 1 => say("Weak signal", "Señal débil"),
                        2 | 3 => say("Good signal", "Buena señal"),
                        _ => say("Excellent signal", "Señal excelente"),
                    };
                    vec![with(name, how)]
                }
                // (A cable, where there is a radio: the tile is of the Wi-Fi, and would say only how that is.)
                (_, Some(radio)) => vec![with(if radio { say("On", "Activado") } else { say("Off", "Desactivado") }, name)],
                _ => Vec::new(),
            }
        }
        Tile::Bluetooth if q.state.bluetooth != Some(false) => match q.devices {
            [] => vec![say("Nothing connected", "Nada conectado").into()],
            [_] => Vec::new(),
            [first, second] => vec![[first.as_str(), ", ", second].concat()],
            [first, second, rest @ ..] => {
                let more = rest.len();
                vec![crate::say(format!("{first}, {second} and {more} more"), format!("{first}, {second} y {more} más"))]
            }
        },
        Tile::Sound => match (q.sound, output(q)) {
            (Some((glyph, percent)), name) if !name.is_empty() => {
                let muted = glyph == status::sound_glyph(&status::Sound { volume: 0.0, muted: true });
                vec![with(name, &if muted { say("Muted", "Silenciado").into() } else { [&percent.to_string(), "%"].concat() })]
            }
            _ => Vec::new(),
        },
        Tile::Power => q.battery.map_or_else(Vec::new, |battery| {
            let mut left = [&battery.percent.to_string(), "%"].concat();
            if battery.charging || battery.plugged {
                left.push_str(", ");
                left.push_str(if battery.charging { say("charging", "cargando") } else { say("plugged in", "conectado") });
            }
            vec![q.state.mode.map_or_else(|| left.clone(), |is| with(mode(is), &left))]
        }),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_core::settings::Language;

    #[test]
    fn each_link_says_how_it_is() {
        let state = State { wifi: Some(true), bluetooth: Some(true), quiet: None, dark: None, awake: false, mode: Some(Mode::Balanced), sound: true, battery: true };
        let home = Network { kind: NetworkKind::Wifi { bars: 3 }, internet: true, name: "Home".into() };
        let lost = Network { internet: false, ..home.clone() };
        let cable = Network { kind: NetworkKind::Ethernet, internet: true, name: "Ethernet".into() };
        let devices = ["Headphones".to_string(), "Mouse".into(), "Pad".into()];
        let outputs = [("0", "Headphones (Some Audio)", true)];
        let battery = Battery { percent: 80, charging: true, plugged: true };
        let q = Quick { sound: Some(('\u{E994}', 40)), outputs: &outputs, apps: None, screens: &[], state, network: &home, devices: &devices, battery: Some(battery), known: true, leaving: false };
        let muted = status::sound_glyph(&status::Sound { volume: 0.4, muted: true });

        for (language, expected) in [
            (Language::En, ["Home · Good signal", "No Internet · Home|No Internet", "On · Ethernet", "Headphones, Mouse and 1 more", "Headphones, Mouse", "Nothing connected", "Headphones · 40%", "Headphones · Muted", "Balanced · 80%, charging", "Balanced · 80%, plugged in", "80%"]),
            (Language::Es, ["Home · Buena señal", "Sin Internet · Home|Sin Internet", "Activado · Ethernet", "Headphones, Mouse y 1 más", "Headphones, Mouse", "Nada conectado", "Headphones · 40%", "Headphones · Silenciado", "Equilibrado · 80%, cargando", "Equilibrado · 80%, conectado", "80%"]),
        ] {
            crate::lang::choose(language);
            let told = |tile, q: &Quick| says(tile, q).join("|");
            let plugged = Some(Battery { charging: false, ..battery });
            let unplugged = Some(Battery { charging: false, plugged: false, ..battery });
            let got = [
                told(Tile::Network, &q),
                told(Tile::Network, &Quick { network: &lost, ..q }),
                told(Tile::Network, &Quick { network: &cable, ..q }),
                told(Tile::Bluetooth, &q),
                told(Tile::Bluetooth, &Quick { devices: &devices[..2], ..q }),
                told(Tile::Bluetooth, &Quick { devices: &[], ..q }),
                told(Tile::Sound, &q),
                told(Tile::Sound, &Quick { sound: Some((muted, 40)), ..q }),
                told(Tile::Power, &q),
                told(Tile::Power, &Quick { battery: plugged, ..q }),
                told(Tile::Power, &Quick { battery: unplugged, state: State { mode: None, ..state }, ..q }),
            ];
            assert_eq!(got, expected);
            assert!(says(Tile::Sound, &Quick { sound: None, ..q }).is_empty());
            assert!(says(Tile::Power, &Quick { battery: None, ..q }).is_empty());
        }
        crate::lang::choose(Language::En);
    }
}
