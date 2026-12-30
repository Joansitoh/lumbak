//! The languages lumbak speaks.

/// What lumbak's texts and dates are in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    /// Windows' own.
    #[default]
    Auto,
    En,
    Es,
    PtBr,
    Ca,
    Fr,
    De,
    It,
    Nl,
    Pl,
    Cs,
    Ru,
    Uk,
    Tr,
    Ja,
    Ko,
    ZhCn,
    ZhTw,
}

impl Language {
    /// Those lumbak speaks: how each is written in the file, and its number in Windows (a `LANGID`). English and Spanish
    /// go first, which are written at each text; the rest have a table (`app/src/lang.rs`).
    pub const ALL: [(Language, &'static str, u16); 17] = [
        (Language::En, "en", 0x0409),
        (Language::Es, "es", 0x0C0A),
        (Language::PtBr, "pt-br", 0x0416),
        (Language::Ca, "ca", 0x0403),
        (Language::Fr, "fr", 0x040C),
        (Language::De, "de", 0x0407),
        (Language::It, "it", 0x0410),
        (Language::Nl, "nl", 0x0413),
        (Language::Pl, "pl", 0x0415),
        (Language::Cs, "cs", 0x0405),
        (Language::Ru, "ru", 0x0419),
        (Language::Uk, "uk", 0x0422),
        (Language::Tr, "tr", 0x041F),
        (Language::Ja, "ja", 0x0411),
        (Language::Ko, "ko", 0x0412),
        (Language::ZhCn, "zh-cn", 0x0804),
        (Language::ZhTw, "zh-tw", 0x0404),
    ];

    /// How it is written in the file.
    pub fn code(self) -> &'static str {
        Language::ALL.iter().find(|l| l.0 == self).map_or("auto", |l| l.1)
    }

    /// The one the texts are in, never `Auto`: for that, the nearest to Windows' own (`windows`, its number), the same one
    /// or one of another country. English for a Windows in a language we don't speak.
    pub fn spoken(self, windows: u16) -> Language {
        if self != Language::Auto {
            return self;
        }
        // (Hong Kong and Macau write as Taiwan does, and all of Chinese is one language by its number.)
        let windows = if matches!(windows, 0x0C04 | 0x1404) { 0x0404 } else { windows };
        let find = |like: &dyn Fn(u16) -> bool| Language::ALL.iter().find(|l| like(l.2)).map(|l| l.0);
        find(&|l| l == windows).or_else(|| find(&|l| primary(l) == primary(windows))).unwrap_or(Language::En)
    }

    /// Whether dates stay as the user's region writes them: always, if no language was chosen; else only if that
    /// region speaks it (a Mexican who chooses Spanish keeps Mexico's dates, not Spain's).
    pub fn keeps_region(self, region: u16) -> bool {
        Language::ALL.iter().find(|l| l.0 == self).is_none_or(|l| primary(l.2) == primary(region))
    }
}

/// The language of a `LANGID`, without the country.
fn primary(language: u16) -> u16 {
    language & 0x3FF
}
