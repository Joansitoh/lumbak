//! The themes of the quick settings. In all of them the panel is lumbak's: its letters, its corners and its sizes. A theme says its
//! colours, and which of a few forms its tiles and its sliders have. It is a small file of `crates/core/themes`, in the TOML the
//! settings use, and nothing else: docs/THEMES.md says what can be in one. Where everything goes is `panel`'s, which asks this.
use crate::accent::{self, contrast};
use crate::icon_look::Rgb;
use crate::quick::{Place, Section};
use crate::store::{self, Value};
use std::sync::OnceLock;

/// Red, green, blue, and how much of it.
pub type Rgba = [u8; 4];

/// Those there are: how the settings call each, and its file. The first is lumbak's own.
const FILES: &[(&str, &str)] = &[
    ("lumbak", include_str!("../themes/lumbak.toml")),
    ("aurora", include_str!("../themes/aurora.toml")),
    ("candy", include_str!("../themes/candy.toml")),
    ("ember", include_str!("../themes/ember.toml")),
    ("midnight", include_str!("../themes/midnight.toml")),
    ("neon", include_str!("../themes/neon.toml")),
    ("vampire", include_str!("../themes/vampire.toml")),
    ("forest", include_str!("../themes/forest.toml")),
    ("sunset", include_str!("../themes/sunset.toml")),
    ("tide", include_str!("../themes/tide.toml")),
    ("rose", include_str!("../themes/rose.toml")),
];

/// How a tile says what it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Its icon, and at its side its name over how it is.
    Beside,
    /// The same with its icon in a circle, which is what lights up.
    Circle,
    /// Its icon in the top left corner; its name over how it is, at the foot.
    Above,
    /// Its icon over its name, both in the middle of its box.
    Within,
    /// Its icon in its box, and its name under the box.
    Under,
    /// Its icon and nothing else.
    Icon,
}

/// How the tiles of a section are. Sizes in px at 100 %.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tiles {
    pub form: Form,
    pub columns: usize,
    pub high: f32,
    pub round: f32,
    /// How wide the circle its icon is in is. 0: in none.
    pub circle: f32,
    /// How big its icon and its name are; and what it has around them. (How it is is always as big.)
    pub icon: f32,
    pub text: f32,
    pub pad: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slide {
    /// Its icon, a thick bar, and its number.
    Bar,
    /// A box that fills, with its icon and its number in it.
    Block,
    /// It stands, and fills from its foot. The small tiles that come after take the room at its side.
    Pillar,
    /// A thin bar under its name, from its icon to a bigger one. (No file can ask for it: it is of [`control`].)
    Module,
}

/// How the sliders are. What is filled has the accent, if the theme doesn't say.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sliders {
    pub form: Slide,
    pub fill: Option<Rgba>,
    pub rest: Rgba,
}

/// What is drawn on the panel's ground, faintly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    None,
    Dots,
    Stars,
    /// Slanted ones.
    Rain,
    Waves,
    Leaves,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub id: &'static str,
    /// In English and in Spanish.
    pub name: [String; 2],
    pub about: [String; 2],
    pub accent: Option<Rgb>,
    /// The panel's own colour from its top to its foot; none: the glass as it is.
    pub ground: Option<[Rgba; 2]>,
    pub pattern: Pattern,
    pub pattern_ink: Rgba,
    pub card: Rgba,
    /// Of the names, and of the rest.
    pub ink: Rgba,
    pub dim: Rgba,
    /// The icons take these in turn.
    pub icons: Vec<Rgb>,
    pub order: Vec<Section>,
    pub wide: Tiles,
    pub small: Tiles,
    pub sliders: Sliders,
    /// There is no panel under it: each thing floats in a glass of its own. (No file can ask for it either.)
    pub loose: bool,
}

/// All of them, read once.
pub fn all() -> &'static [Theme] {
    static ALL: OnceLock<Vec<Theme>> = OnceLock::new();
    // (Each is read by a test. If one still weren't right, it isn't offered.)
    ALL.get_or_init(|| FILES.iter().filter_map(|(id, text)| read(id, text).ok()).collect())
}

/// Lumbak's own.
pub fn own() -> &'static Theme {
    static OWN: OnceLock<Theme> = OnceLock::new();
    all().first().unwrap_or_else(|| OWN.get_or_init(|| Theme::base("lumbak")))
}

/// What lumbak's own is in the look of macOS: its modules float by themselves, capsules and circles that are white when they are on, and the
/// sliders are thin and white. It isn't offered by itself: it is that one, dressed as the rest.
pub fn control() -> &'static Theme {
    static CONTROL: OnceLock<Theme> = OnceLock::new();
    CONTROL.get_or_init(|| Theme {
        card: [255, 255, 255, 14],
        wide: Tiles { high: 72.0, round: 38.0, circle: 44.0, icon: 18.0, pad: 14.0, ..Tiles::of(Form::Circle) },
        small: Tiles { high: 72.0, round: 38.0, icon: 22.0, ..Tiles::of(Form::Icon) },
        sliders: Sliders { form: Slide::Module, fill: Some([255, 255, 255, 235]), rest: [255, 255, 255, 46] },
        loose: true,
        ..own().clone()
    })
}

/// One that isn't among them, to see how it looks: it is called "tried" from then on. What is wrong with it, if anything is.
pub fn try_out(text: &str) -> Result<(), String> {
    read("tried", text).map(|theme| _ = TRIED.set(theme))
}

static TRIED: OnceLock<Theme> = OnceLock::new();

/// The one of that name; or lumbak's own.
pub fn named(id: &str) -> &'static Theme {
    all().iter().chain(TRIED.get()).find(|theme| theme.id == id).unwrap_or_else(own)
}

macro_rules! words {
    ($($what:ty: $($one:ident $name:literal),+;)+) => { $(impl Word for $what {
        const ALL: &'static [(Self, &'static str)] = &[$((<$what>::$one, $name)),+];
    })+ };
}

trait Word: Copy + 'static {
    const ALL: &'static [(Self, &'static str)];
}

words! {
    Form: Beside "beside", Circle "circle", Above "above", Within "within", Under "under", Icon "icon";
    Slide: Bar "bar", Block "block", Pillar "pillar";
    Pattern: None "none", Dots "dots", Stars "stars", Rain "rain", Waves "waves", Leaves "leaves";
}

fn word<T: Word>(key: &str, value: &Value) -> Result<T, String> {
    let known = || T::ALL.iter().map(|(_, name)| *name).collect::<Vec<_>>().join(", ");
    let Value::Text(text) = value else { return Err(format!("{key}: one of {}", known())) };
    T::ALL.iter().find(|(_, name)| name == text).map(|(one, _)| *one).ok_or_else(|| format!("{key}: \"{text}\" is none of {}", known()))
}

/// "#rrggbb", or "#rrggbbaa".
fn hex(key: &str, text: &str) -> Result<Rgba, String> {
    let bad = || format!("{key}: \"{text}\" is not \"#rrggbb\" nor \"#rrggbbaa\"");
    let digits = text.strip_prefix('#').filter(|d| matches!(d.len(), 6 | 8) && d.bytes().all(|b| b.is_ascii_hexdigit())).ok_or_else(bad)?;
    let whole = if digits.len() == 6 { format!("{digits}ff") } else { digits.to_string() };
    u32::from_str_radix(&whole, 16).map(u32::to_be_bytes).map_err(|_| bad())
}

fn colour(key: &str, value: &Value) -> Result<Rgba, String> {
    if let Value::Text(text) = value { hex(key, text) } else { Err(format!("{key}: a colour")) }
}

fn rgb([r, g, b, _]: Rgba) -> Rgb {
    [r, g, b]
}

fn said(key: &str, value: &Value) -> Result<String, String> {
    match value {
        Value::Text(text) if !text.trim().is_empty() => Ok(text.clone()),
        _ => Err(format!("{key}: some words")),
    }
}

/// A wide tile says how it is, and a small one has no room for that.
fn among(key: &str, form: Form, wide: bool) -> Result<Form, String> {
    if Tiles::of(form).tells() == wide { Ok(form) } else { Err(format!("{key}: that one is for the {} tiles", if wide { "small" } else { "wide" })) }
}

/// The theme in that file, or what is wrong with it. What it doesn't say is as in lumbak's own.
pub fn read(id: &'static str, text: &str) -> Result<Theme, String> {
    let table = store::parse(text);
    if table.is_damaged() {
        return Err("a line that makes no sense: each is `key = value`".into());
    }
    let mut t = Theme::base(id);
    for (key, value) in table.entries() {
        match key {
            "name" => t.name[0] = said(key, value)?,
            "name_es" => t.name[1] = said(key, value)?,
            "about" => t.about[0] = said(key, value)?,
            "about_es" => t.about[1] = said(key, value)?,
            "accent" => t.accent = Some(rgb(colour(key, value)?)),
            "ground" => t.ground = Some([colour(key, value)?; 2]),
            "ground_to" => match &mut t.ground {
                Some(ground) => ground[1] = colour(key, value)?,
                None => return Err("ground_to: it goes after `ground`".into()),
            },
            "pattern" => t.pattern = word(key, value)?,
            "pattern_ink" => t.pattern_ink = colour(key, value)?,
            "card" => t.card = colour(key, value)?,
            "ink" => t.ink = colour(key, value)?,
            "dim" => t.dim = colour(key, value)?,
            "icons" => {
                let Value::List(list) = value else { return Err(format!("{key}: a list of colours")) };
                t.icons = list.iter().map(|one| hex(key, one).map(rgb)).collect::<Result<_, _>>()?;
            }
            "order" => {
                let Value::List(list) = value else { return Err(format!("{key}: a list of sections")) };
                let one = |name: &String| Section::ALL.iter().find(|(_, own)| own == name).map(|(section, _)| *section).ok_or_else(|| format!("{key}: there is no \"{name}\""));
                t.order = list.iter().map(one).collect::<Result<_, _>>()?;
                let whole = Section::ALL.iter().all(|(section, _)| t.order.contains(section)) && t.order.len() == Section::ALL.len();
                if !whole || t.order.last() != Some(&Section::Foot) {
                    return Err(format!("{key}: \"wide\", \"sliders\" and \"small\" in any order, and \"foot\" at the end"));
                }
            }
            "wide" => t.wide = Tiles::of(among(key, word(key, value)?, true)?),
            "small" => t.small = Tiles::of(among(key, word(key, value)?, false)?),
            "sliders" => t.sliders.form = word(key, value)?,
            "sliders_fill" => t.sliders.fill = Some(colour(key, value)?),
            "sliders_rest" => t.sliders.rest = colour(key, value)?,
            _ => return Err(format!("{key}: there is no such thing")),
        }
    }
    t.check()?;
    Ok(t)
}

impl Tiles {
    /// Those of that form: the same in every theme.
    pub const fn of(form: Form) -> Tiles {
        let plain = Tiles { form, columns: 2, high: 56.0, round: 16.0, circle: 0.0, icon: 15.0, text: 13.0, pad: 12.0 };
        match form {
            Form::Beside => plain,
            Form::Circle => Tiles { circle: 34.0, pad: 10.0, ..plain },
            Form::Above => Tiles { high: 88.0, icon: 20.0, pad: 14.0, ..plain },
            Form::Within => Tiles { columns: 4, high: 68.0, icon: 18.0, text: 11.0, ..plain },
            Form::Under => Tiles { columns: 4, high: 68.0, text: 11.0, ..plain },
            Form::Icon => Tiles { columns: 4, high: 56.0, icon: 18.0, ..plain },
        }
    }

    /// What a tile is written in on: `(sign, name, state)`, and what of it is its box, and what takes the accent. All of it from the
    /// cell's top left corner, px.
    pub fn face(&self, (w, h): (f32, f32), [sign, name, state]: [(f32, f32); 3], arrow: bool, scale: f32) -> Face {
        let px = |v: f32| (v * scale).round();
        let mid = |all: f32, of: f32| ((all - of) / 2.0).round();
        let whole = Place { x: 0.0, y: 0.0, w, h };
        let circle = px(self.circle);
        // The box its icon is in the middle of.
        let holds = circle.max(sign.0);
        let pad = px(self.pad);
        let ends = if arrow { px(self.pad + 18.0) } else { pad };
        // (The room of an icon of the usual size: names are one under another whatever their icons.)
        let cell = px(20.0).max(holds);
        let two = |x: f32, y: f32, room: f32| [Place { x, y, w: room, h: name.1 }, Place { x, y: y + name.1, w: room, h: state.1 }];
        let (own, held, [name_at, state_at]) = match self.form {
            Form::Beside | Form::Circle => {
                let left = pad + mid(cell, holds) + if self.circle > 0.0 { 0.0 } else { px(1.0) };
                let from = pad + cell + px(if circle > 0.0 { 10.0 } else { 12.0 });
                (whole, (left, mid(h, circle.max(sign.1))), two(from, mid(h, name.1 + state.1), w - from - ends))
            }
            // (A line of letters has some air of its own under it.)
            Form::Above => (whole, (pad, pad), two(pad, h - name.1 - state.1 - pad + px(3.0), w - 2.0 * pad)),
            Form::Within => {
                let high = circle.max(sign.1);
                let top = mid(h, high + px(5.0) + name.1);
                let wide = name.0.min(w - px(6.0));
                (whole, (mid(w, holds), top), [Place { x: mid(w, wide), y: top + high + px(5.0), w: wide, h: name.1 }, Place::default()])
            }
            Form::Under => {
                let (box_high, wide) = (h - px(20.0), name.0.min(w));
                (Place { h: box_high, ..whole }, (mid(w, holds), mid(box_high, circle.max(sign.1))), [Place { x: mid(w, wide), y: box_high + px(3.0), w: wide, h: name.1 }, Place::default()])
            }
            Form::Icon => (whole, (mid(w, holds), mid(h, circle.max(sign.1))), [Place::default(); 2]),
        };
        let high = circle.max(sign.1);
        let around = Place { x: held.0, y: held.1, w: holds, h: high };
        let lit = if circle > 0.0 { around } else { own };
        let sign = Place { x: held.0 + mid(holds, sign.0), y: held.1 + mid(high, sign.1), w: sign.0, h: sign.1 };
        Face { own, circle: (circle > 0.0).then_some(around), lit, sign, name: name_at, state: state_at }
    }

    /// Whether how it is has a place in it.
    pub fn tells(&self) -> bool {
        matches!(self.form, Form::Beside | Form::Circle | Form::Above)
    }
}

/// Where the parts of a tile are, from its top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub own: Place,
    pub circle: Option<Place>,
    pub lit: Place,
    pub sign: Place,
    pub name: Place,
    pub state: Place,
}

/// `over` on `under`, as much as there is of it.
pub fn over([r, g, b, a]: Rgba, under: Rgb) -> Rgb {
    crate::tint::mix(under, [r, g, b], f32::from(a) / 255.0)
}

impl Theme {
    /// Lumbak's own, which is what the rest start from.
    fn base(id: &'static str) -> Theme {
        let white = |a: u8| [255, 255, 255, a];
        Theme {
            id,
            name: Default::default(),
            about: Default::default(),
            accent: None,
            ground: None,
            pattern: Pattern::None,
            pattern_ink: white(14),
            card: white(17),
            ink: white(255),
            dim: white(168),
            icons: Vec::new(),
            order: Section::ALL.map(|(section, _)| section).to_vec(),
            wide: Tiles::of(Form::Beside),
            small: Tiles::of(Form::Under),
            sliders: Sliders { form: Slide::Bar, fill: None, rest: white(31) },
            loose: false,
        }
    }

    /// What can't be told apart, or doesn't fit, is said.
    fn check(&self) -> Result<(), String> {
        for (what, words) in [("name", &self.name), ("about", &self.about)] {
            let most = if what == "name" { 18 } else { 44 };
            if let Some(long) = words.iter().find(|w| w.trim().is_empty() || w.chars().count() > most) {
                return Err(format!("{what}, {what}_es: both, and no longer than {most} letters (\"{long}\")"));
            }
        }
        for ground in self.grounds() {
            let card = over(self.card, ground);
            let least = |what: &str, ink: Rgba, on: Rgb, least: f32| {
                let much = contrast(over(ink, on), on);
                if much >= least { Ok(()) } else { Err(format!("{what} can't be read on {on:?}: {much:.1} to 1, and it takes {least}")) }
            };
            for on in [ground, card] {
                least("ink", self.ink, on, 4.5)?;
                least("dim", self.dim, on, 3.0)?;
                for [r, g, b] in self.icons.iter().copied().chain(self.accent) {
                    least("an icon, or the accent,", [r, g, b, 255], on, 2.5)?;
                }
            }
        }
        if self.sliders.form == Slide::Pillar {
            if self.small.form == Form::Under {
                return Err("sliders = \"pillar\": the small tiles go beside them, and are \"icon\" or \"within\"".into());
            }
            if !self.order.windows(2).any(|two| two == [Section::Sliders, Section::Small]) {
                return Err("order: with \"pillar\", \"small\" goes right after \"sliders\", for they stand side by side".into());
            }
        }
        Ok(())
    }

    /// The colours the panel may have: its own from its top to its foot, over the darkest and the lightest there can be under it.
    fn grounds(&self) -> Vec<Rgb> {
        // (What our glass is with something dark and something light behind it.)
        let glass = [[20, 23, 31], [52, 56, 68]];
        self.ground.map_or(glass.to_vec(), |own| own.into_iter().flat_map(|own| glass.map(|glass| over(own, glass))).collect())
    }

    /// What is written on the accent.
    pub fn on_accent(accent: Rgb) -> Rgb {
        accent::ink(accent, accent::SIGNS)
    }

    /// The order its sections go in: the user's, if they have changed it; else the theme's.
    pub fn ordered(&self, chosen: &[Section]) -> Vec<Section> {
        let place = |section: &Section| Section::ALL.iter().position(|(one, _)| one == section);
        if !chosen.iter().map(place).is_sorted() {
            return chosen.to_vec();
        }
        self.order.iter().copied().filter(|section| chosen.contains(section)).collect()
    }

    /// How the wide tiles are, or the small ones.
    pub fn tiles(&self, wide: bool) -> &Tiles {
        if wide { &self.wide } else { &self.small }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_can_be_read_and_has_a_name_of_its_own() {
        for (n, (id, text)) in FILES.iter().enumerate() {
            let theme = read(id, text).unwrap_or_else(|what| panic!("{id}.toml: {what}"));
            assert!(all()[..n].iter().all(|other| other.id != theme.id && other.name != theme.name), "{id}");
        }
        assert_eq!(all().len(), FILES.len());
    }

    #[test]
    fn the_one_of_macos_is_read_as_any() {
        assert_eq!(control().check(), Ok(()));
        assert_eq!(control().id, own().id);
    }

    #[test]
    fn the_first_is_what_the_rest_start_from() {
        let own = named("no such theme");
        assert_eq!(*own, Theme { name: own.name.clone(), about: own.about.clone(), ..Theme::base("lumbak") });
    }

    #[test]
    fn what_is_wrong_in_a_file_is_said() {
        const HEAD: &str = "name = \"A\"\nname_es = \"A\"\nabout = \"B\"\nabout_es = \"B\"\n";
        let wrong = |more: &str| read("a", &format!("{HEAD}{more}")).err();
        assert_eq!(wrong(""), None);
        for (more, says) in [
            ("wide = \"tall\"", "wide: \"tall\" is none of beside"),
            ("wide = \"icon\"", "wide: that one is for the small"),
            ("card = \"red\"", "card: \"red\" is not"),
            ("colour = 3", "colour: there is no such thing"),
            ("what", "a line that makes no sense"),
            ("ground = \"#ffffff\"", "ink can't be read"),
            ("order = [\"foot\", \"wide\", \"sliders\", \"small\"]", "order: "),
            ("sliders = \"pillar\"", "sliders"),
            ("weight = \"bold\"", "weight: there is no such thing"),
        ] {
            let said = wrong(more).unwrap_or_default();
            assert!(said.starts_with(says), "{more}: {said}");
        }
    }

    #[test]
    fn a_users_order_is_theirs() {
        use Section::*;
        let theme = Theme { order: vec![Sliders, Wide, Small, Foot], ..Theme::base("a") };
        assert_eq!(theme.ordered(&[Wide, Sliders, Foot]), [Sliders, Wide, Foot]);
        assert_eq!(theme.ordered(&[Small, Wide, Foot]), [Small, Wide, Foot]);
    }

    /// Whatever its form, all that a tile says is in it, and its icon is over nothing.
    #[test]
    fn a_tile_holds_all_it_says() {
        for (form, _) in Form::ALL {
            for (w, scale) in [(74.0, 1.0), (158.0, 1.0), (324.0, 1.0), (486.0, 1.5)] {
                let tiles = Tiles::of(*form);
                if w < 100.0 && tiles.tells() {
                    continue;
                }
                let (h, words) = (tiles.high * scale, [(18.0 * scale, 18.0 * scale), (300.0, 16.0 * scale), (120.0, 14.0 * scale)]);
                let face = tiles.face((w, h), words, true, scale);
                for (what, at) in [("own", face.own), ("lit", face.lit), ("sign", face.sign), ("name", face.name), ("state", face.state)] {
                    assert!(at.x >= 0.0 && at.y >= 0.0 && at.w >= 0.0 && at.x + at.w <= w && at.y + at.h <= h, "{form:?} {w}: {what} {at:?}");
                }
                for at in [face.name, face.state].into_iter().filter(|at| at.w > 0.0) {
                    let (a, b) = (face.sign, at);
                    assert!(a.x + a.w <= b.x || a.y + a.h <= b.y, "{form:?} {w}: {a:?} {b:?}");
                }
            }
        }
    }
}
