//! What is read off the loop whenever Windows says it changed: the notifications, what is playing, and the network, the sound and the battery.
use crate::*;

/// The notifications as last read, newest first (none until the first read), and what is playing
/// with its picture.
pub static NOTES: Mutex<Option<Vec<notes::Note>>> = Mutex::new(None);
pub static MEDIA: Mutex<(Option<media::Track>, Option<Arc<Icon>>)> = Mutex::new((None, None));
/// And that picture bigger, for the big player: none while that doesn't show.
pub static LARGE: Mutex<Option<Arc<Icon>>> = Mutex::new(None);
/// Between those words.
pub const BETWEEN: &str = "  ·  ";
/// The glyphs of the network, the sound and the battery, the sound itself, and the three in words,
/// as last read.
pub static SYSTEM: Mutex<(String, Option<status::Sound>, String)> = Mutex::new((String::new(), None, String::new()));
/// The pill hears of the notifications: Windows lets us read them, and says when one comes.
pub static HEARS: AtomicBool = AtomicBool::new(false);
/// It is Windows that has them quiet, and not the user.
pub static RULED: AtomicBool = AtomicBool::new(false);

/// Something read off the loop whenever it changes (Windows' services answer in tens of ms, or
/// never): one read at a time, and one more after it if it changed meanwhile. A burst of changes is
/// two reads, not twenty.
pub struct Source {
    pub read: fn(),
    pub reading: bool,
    pub stale: bool,
}

impl Source {
    pub fn new(read: fn()) -> Self {
        read();
        Source { read, reading: true, stale: false }
    }

    /// One that isn't read until it is first told it changed.
    pub fn idle(read: fn()) -> Self {
        Source { read, reading: false, stale: false }
    }

    pub fn changed(&mut self) {
        match self.reading {
            true => self.stale = true,
            false => (self.reading, _) = (true, (self.read)()),
        }
    }

    /// The read is in.
    pub fn came(&mut self) {
        self.reading = std::mem::take(&mut self.stale);
        if self.reading {
            (self.read)();
        }
    }
}

/// The notifications Windows holds. A list that could not be read leaves the last one standing.
pub fn read_notes() {
    lumbak_core::aside::spawn(|| {
        static WATCH: OnceLock<bool> = OnceLock::new();
        let told = *WATCH.get_or_init(|| notes::watch(|| post(WM_NOTES)));
        let list = notes::list();
        HEARS.store(told && list.is_some(), Relaxed);
        RULED.store(notes::ruled(), Relaxed);
        if let Some(list) = list {
            *NOTES.lock().unwrap() = Some(list);
        }
        post(WM_NOTES_READ);
        lumbak_platform::toast::warm();
    });
}

/// What is playing, and its picture big enough for the panel on any monitor.
pub fn read_media() {
    // One reader at a time, which reads again for what changed meanwhile: if Windows' service doesn't answer, one
    // thread waits on it, not one for each change.
    static READING: AtomicBool = AtomicBool::new(false);
    static AGAIN: AtomicBool = AtomicBool::new(false);
    AGAIN.store(true, Relaxed);
    if READING.swap(true, Relaxed) {
        return;
    }
    lumbak_core::aside::spawn(|| {
        static WATCH: Once = Once::new();
        loop {
            while AGAIN.swap(false, Relaxed) {
                WATCH.call_once(|| _ = media::watch(|| post(WM_MEDIA)));
                sources::read();
                post(WM_MEDIA_READ);
            }
            READING.store(false, Relaxed);
            if !AGAIN.load(Relaxed) || READING.swap(true, Relaxed) {
                break;
            }
        }
    });
}

/// What the system's signs say, or one of them. None: it is something else.
pub fn system_says(on: Hit) -> Option<String> {
    // (Before them is what the user writes with, if that is said.)
    let on = match (on, writing::says()) {
        (Hit::Sign(0), Some(writes)) => return Some(writes),
        (Hit::Sign(n), Some(_)) => Hit::Sign(n - 1),
        _ => on,
    };
    let system = SYSTEM.lock().unwrap();
    match on {
        Hit::System => Some(system.2.clone()),
        // (Each has its words, in the same order.)
        Hit::Sign(n) => Some(system.2.split(BETWEEN).nth(n).unwrap_or_default().to_string()),
        _ => None,
    }
    .filter(|words| !words.is_empty())
}

/// The network, the sound and the battery.
pub fn read_status() {
    lumbak_core::aside::spawn(|| {
        static WATCH: Once = Once::new();
        WATCH.call_once(|| _ = status::watch(|_| post(WM_STATUS)));
        let (network, sound, battery) = (status::network(), status::sound(), status::battery());
        let mut glyphs = String::from(status::network_glyph(&network));
        glyphs.extend(sound.map(|s| status::sound_glyph(&s)));
        glyphs.extend(battery.map(|b| status::battery_glyph(&b)));
        let mut words = vec![if network.name.is_empty() { say("No network", "Sin red").to_string() } else { network.name.clone() }];
        words.extend(sound.map(|s| match s.muted {
            true => say("Muted", "Silenciado").to_string(),
            false => format!("{} {:.0}%", say("Volume", "Volumen"), s.volume * 100.0),
        }));
        words.extend(battery.map(|b| format!("{} {}%", say("Battery", "Batería"), b.percent)));
        *lumbak_core::held(&quick::AROUND) = (network, battery);
        *SYSTEM.lock().unwrap() = (glyphs, sound, words.join(BETWEEN));
        post(WM_STATUS_READ);
    });
}
