//! The tiles of the widgets: the PC's load, the plans of the AIs, and the peripherals. Each is told by who tells its widget.
use lumbak_core::devices::{Device, Kind};

/// All of them in a line, then one fewer each time.
fn fewer(parts: &[String]) -> Vec<String> {
    (1..=parts.len()).rev().map(|n| parts[..n].join(" · ")).collect()
}

/// Each value's name, and what it is now.
pub(in crate::bar) fn load(values: &[(impl std::fmt::Display, String)]) -> Vec<String> {
    let plain: Vec<String> = values.iter().map(|(name, is)| format!("{name} {is}")).collect();
    let mut says = fewer(&plain);
    // (Two still fit in half a row without their signs.)
    if let [one, two, ..] = &plain[..] {
        says.insert(says.len() - 1, format!("{} · {}", one.trim_end_matches('%'), two.trim_end_matches('%')));
    }
    says
}

/// Each provider with its tightest limit, in the user's order; `None`: they have no provider at all.
pub(in crate::bar) fn ai(limits: Option<&[(String, String)]>) -> Vec<String> {
    let Some(limits) = limits else { return vec![crate::say("No providers", "Sin proveedores").to_string()] };
    let mut says = fewer(&limits.iter().map(|(name, is)| format!("{name} {is}")).collect::<Vec<_>>());
    says.extend(limits.first().map(|one| one.1.clone()));
    says
}

/// Those of the kinds the user wants, the one with least battery first.
pub(in crate::bar) fn devices(found: &[&Device]) -> Vec<String> {
    if found.is_empty() {
        return vec![crate::say("None found", "Ninguno").to_string()];
    }
    let known: Vec<(&Device, u8)> = found.iter().filter_map(|device| Some((*device, device.battery?))).take(3).collect();
    let kind = |device: &Device| match device.kind {
        Kind::Mouse => crate::say("Mouse", "Ratón"),
        Kind::Keyboard => crate::say("Keyboard", "Teclado"),
        Kind::Audio => crate::say("Headphones", "Auriculares"),
        Kind::Gamepad => crate::say("Controller", "Mando"),
        _ => "",
    };
    // (By their names, or by what they are, which is shorter.)
    let mut says = fewer(&known.iter().map(|(device, battery)| format!("{} {battery}%", device.name)).collect::<Vec<_>>());
    says.extend(fewer(&known.iter().map(|(device, battery)| format!("{} {battery}%", kind(device)).trim_start().to_string()).collect::<Vec<_>>()));
    lumbak_core::order::few(&mut says, |one| std::cmp::Reverse(one.chars().count()));
    says.extend(known.first().map(|(_, battery)| format!("{battery}%")));
    says
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_core::settings::Language;

    #[test]
    fn the_richest_comes_first_and_the_shortest_fits_half_a_row() {
        let device = |name: &str, kind, battery| Device { name: name.into(), kind, battery, ..Default::default() };
        let found = [device("A made-up headset", Kind::Audio, Some(100)), device("A made-up mouse", Kind::Mouse, Some(100)), device("mute", Kind::Keyboard, None)];
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            let full = || "100%".to_string();
            let lines = [
                load(&[("CPU", full()), ("RAM", full()), ("GPU", full())]),
                ai(Some(&[("Claude".into(), full()), ("A made-up provider".into(), full())])),
                ai(None),
                devices(&found.iter().collect::<Vec<_>>()),
                devices(&[]),
            ];
            for says in lines {
                let long: Vec<usize> = says.iter().map(|one| one.chars().count()).collect();
                assert!(crate::lang::fits(says.last().unwrap(), *long.iter().min().unwrap() as f32, 15.0) && long.iter().max() == long.first(), "{says:?}");
            }
        }
        crate::lang::choose(Language::En);
        assert_eq!(load(&[("CPU", "12%".to_string()), ("RAM", "48%".to_string())]), ["CPU 12% · RAM 48%", "CPU 12 · RAM 48", "CPU 12%"]);
    }
}
