//! The devices connected to this PC (a mouse, a keyboard, a headset, a controller) and the battery each has left: what is
//! told of them, and in what order. Asking them is `lumbak-platform`'s.
use crate::line_up::LineUp;

/// What a device is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Kind {
    #[default]
    Other,
    Audio,
    Keyboard,
    Mouse,
    Gamepad,
    Phone,
    Computer,
}

impl Kind {
    /// The kinds the user chooses among, by their names in the settings.
    pub const ALL: [(Kind, &'static str); 5] = [(Kind::Mouse, "mouse"), (Kind::Keyboard, "keyboard"), (Kind::Audio, "audio"), (Kind::Gamepad, "gamepad"), (Kind::Other, "other")];

    /// Which of those it goes by.
    pub fn chosen_as(self) -> Kind {
        if self.is_peripheral() { self } else { Kind::Other }
    }

    /// Something one works or plays with: told of even when it says no battery. A phone or another PC is not.
    pub fn is_peripheral(self) -> bool {
        matches!(self, Kind::Audio | Kind::Keyboard | Kind::Mouse | Kind::Gamepad)
    }
}

/// A connected device. Its name is its maker's or its user's: it goes on the screen and to no log.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Device {
    pub name: String,
    pub kind: Kind,
    /// Of 100. None: it can't be read.
    pub battery: Option<u8>,
    pub charging: bool,
    /// The battery is only one of a few steps: told in words.
    pub approx: bool,
}

impl Device {
    /// The battery is at `at` of 100 or less, and nothing charges it.
    pub fn is_low(&self, at: u8) -> bool {
        self.battery.is_some_and(|b| b <= at) && !self.charging
    }
}

/// How many the pill tells at most.
pub const PILL: u8 = 4;

/// What was found, as it is told: the one with least battery first, those that say none last, and by name.
pub fn ordered(mut found: Vec<Device>) -> Vec<Device> {
    found.retain(|d| d.battery.is_some() || d.kind.is_peripheral());
    found.line_up_by_cached_key(|d| (d.battery.is_none(), d.battery, d.name.to_lowercase()));
    found
}

/// Those of the kinds the user wants.
pub fn told<'a>(found: &'a [Device], kinds: &[Kind]) -> Vec<&'a Device> {
    found.iter().filter(|d| kinds.contains(&d.kind.chosen_as())).collect()
}

/// Which of those (`told`, in their order) go on the pill: the `many` with least battery, or with `only_low` those of them
/// that are low. With none that says its battery, one of each kind, so that there is a way to the panel.
pub fn on_pill<'a>(told: &[&'a Device], many: u8, low: u8, only_low: bool) -> Vec<&'a Device> {
    let mut pill: Vec<&Device> = told.iter().copied().filter(|d| if only_low { d.is_low(low) } else { d.battery.is_some() }).collect();
    if pill.is_empty() && !only_low {
        for device in told {
            if !pill.iter().any(|d| d.kind == device.kind) {
                pill.push(device);
            }
        }
    }
    pill.truncate(many.into());
    pill
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(name: &str, kind: Kind, battery: Option<u8>) -> Device {
        Device { name: name.into(), kind, battery, ..Default::default() }
    }

    #[test]
    fn the_emptiest_goes_first() {
        let found = vec![
            device("wired mouse", Kind::Mouse, None),
            device("keyboard", Kind::Keyboard, Some(80)),
            device("A phone", Kind::Phone, None),
            device("Headset", Kind::Audio, Some(12)),
            device("another", Kind::Mouse, Some(80)),
        ];
        let names: Vec<String> = ordered(found).into_iter().map(|d| d.name).collect();
        assert_eq!(names, ["Headset", "another", "keyboard", "wired mouse"]);
    }

    #[test]
    fn what_is_low() {
        let mut mouse = device("mouse", Kind::Mouse, Some(20));
        assert!(mouse.is_low(20) && !mouse.is_low(19));
        mouse.charging = true;
        assert!(!mouse.is_low(20) && !device("mouse", Kind::Mouse, None).is_low(20));
    }

    #[test]
    fn the_pill_tells_as_many_as_it_is_asked() {
        let found = [
            device("headset", Kind::Audio, Some(12)),
            device("phone", Kind::Phone, Some(30)),
            device("mouse", Kind::Mouse, Some(80)),
            device("keyboard", Kind::Keyboard, None),
        ];
        let every = Kind::ALL.map(|k| k.0);
        let pill = |kinds: &[Kind], many, only_low| on_pill(&told(&found, kinds), many, 20, only_low).iter().map(|d| d.name.clone()).collect::<Vec<_>>();
        assert_eq!((pill(&every, 1, false), pill(&every, 4, false)), (vec!["headset".into()], ["headset", "phone", "mouse"].map(String::from).to_vec()));
        assert_eq!(pill(&[Kind::Mouse, Kind::Keyboard], 4, false), ["mouse"]);
        assert_eq!((pill(&every, 4, true).len(), pill(&[Kind::Mouse], 4, true).len()), (1, 0));
        // None says its battery: what they are, each kind once.
        let mute = [device("a", Kind::Mouse, None), device("b", Kind::Mouse, None), device("c", Kind::Keyboard, None)];
        assert_eq!(on_pill(&told(&mute, &every), 4, 20, false).len(), 2);
        assert!(on_pill(&told(&mute, &every), 4, 20, true).is_empty());
    }
}
