//! A gesture of lumbak's little character, read from the CSS its SVG is animated with (`assets/brand`): where each of its
//! parts is, along the way. The files themselves go inside the program, a few kB each: whoever changes one changes it here
//! too. Moving the parts is `lumbak_compose::Puppet`'s.

/// How a part is at a moment of the gesture: moved, turned and stretched around its own middle, in the drawing's units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    /// 0 to 1 of the whole gesture.
    pub at: f32,
    pub by: (f32, f32),
    /// Degrees.
    pub turn: f32,
    pub size: (f32, f32),
}

impl Key {
    pub const fn new(at: f32, by: (f32, f32), turn: f32, size: (f32, f32)) -> Self {
        Key { at, by, turn, size }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Gesture<'a> {
    pub ms: u32,
    /// It goes on for as long as it is seen.
    pub loops: bool,
    parts: Vec<(&'a str, Vec<Key>)>,
}

impl<'a> Gesture<'a> {
    /// One of our own, that no file has.
    pub fn made(ms: u32, loops: bool, parts: &[(&'a str, &[Key])]) -> Self {
        Gesture { ms, loops, parts: parts.iter().map(|(part, keys)| (*part, keys.to_vec())).collect() }
    }

    /// Nothing, for that long: between two others.
    pub fn rest(ms: u32) -> Self {
        Gesture { ms, loops: false, parts: Vec::new() }
    }

    /// How that part goes; nothing, if it stays as it is.
    pub fn part(&self, name: &str) -> Option<&[Key]> {
        self.parts.iter().find(|(part, _)| *part == name).map(|(_, keys)| &keys[..])
    }
}

/// The gesture in that file. None: there is none in it.
pub fn read(svg: &str) -> Option<Gesture<'_>> {
    // (`@keyframes br-t-idle-eyes {`, a line for each moment, and a bracket by itself.)
    let parts = svg.split("@keyframes ").skip(1).map(|rest| {
        let (name, rest) = rest.split_once(" {")?;
        let keys = rest.lines().skip(1).take_while(|line| line.trim() != "}").map(key).collect::<Option<Vec<_>>>()?;
        Some((name.rsplit('-').next()?, keys))
    });
    let parts = parts.collect::<Option<Vec<_>>>()?;
    // (`animation: br-t-idle-eyes 8000ms ease-in-out infinite both`: the same for every part.)
    let (ms, rest) = svg.split_once("ms ease-in-out ")?;
    Some(Gesture { ms: ms.rsplit(' ').next()?.parse().ok()?, loops: rest.starts_with("infinite"), parts })
}

/// `18.96% { transform: translate(-7px,-0.2px) rotate(0deg) scale(1.15,0.22) }`: its six numbers, always in that order.
fn key(line: &str) -> Option<Key> {
    let mut numbers = line.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).filter(|word| !word.is_empty()).map(|word| word.parse().ok());
    let mut next = || numbers.next()?;
    let key = Key { at: next()? / 100.0, by: (next()?, next()?), turn: next()?, size: (next()?, next()?) };
    numbers.next().is_none().then_some(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every gesture there is can be read, as long and as often as `states.json` has it, from its start to its end.
    #[test]
    fn all_of_the_characters_gestures_are_read() {
        let brand = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/brand");
        let states = std::fs::read_to_string(brand.join("states.json")).unwrap();
        let mut read_so_far = 0;
        for state in states.split("\"id\": \"").skip(1) {
            let name = state.split('"').next().unwrap();
            let svg = std::fs::read_to_string(brand.join(format!("transparent/{name}.svg"))).unwrap();
            let gesture = read(&svg).unwrap_or_else(|| panic!("{name}"));
            assert!(state.contains(&format!("\"ms\": {},", gesture.ms)) && state.contains(&format!("\"loop\": {},", gesture.loops)), "{name}");
            assert!(gesture.part("face").is_some() || gesture.part("eyes").is_some(), "{name}");
            for (part, keys) in &gesture.parts {
                // (The errors eyes are two crosses, which the puppet has not.)
                assert!(name == "error" || ["face", "eyes", "lids", "happy", "line"].contains(part), "{name}: {part}");
                assert!(keys[0].at == 0.0 && keys[keys.len() - 1].at == 1.0 && keys.is_sorted_by(|a, b| a.at < b.at), "{name}: {part}");
            }
            read_so_far += 1;
        }
        assert_eq!(read_so_far, 12);
        assert_eq!(read("<svg></svg>"), None);
    }

    #[test]
    fn a_moment_is_six_numbers() {
        let line = "  25% { transform: translate(-7px,-0.2px) rotate(6deg) scale(1.15,0.22) }";
        assert_eq!(key(line), Some(Key { at: 0.25, by: (-7.0, -0.2), turn: 6.0, size: (1.15, 0.22) }));
        assert_eq!(key("  0% { opacity: 1 }"), None);
    }
}
