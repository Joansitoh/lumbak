//! The themes of the quick settings: what each is made of and how its parts are arranged. A theme is a small file of
//! `crates/core/themes`, in the TOML the settings use, and nothing else: docs/THEMES.md says what can be in one. Which tiles there are
//! is the user's; how they look is the theme's. Where everything goes is `quick`'s, which asks this.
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
    ("notebook", include_str!("../themes/notebook.toml")),
    ("phosphor", include_str!("../themes/phosphor.toml")),
    ("blueprint", include_str!("../themes/blueprint.toml")),
    ("carbon", include_str!("../themes/carbon.toml")),
];

/// How a tile says what it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Its icon, and at its side its name over how it is.
    Beside,
    /// Its icon in the top left corner; its name over how it is, at the foot.
    Above,
    /// Its icon over its name, both in the middle of its box.
    Within,
    /// Its icon in its box, and its name under the box.
    Under,
    /// Its icon and nothing else.
    Icon,
    /// A line: its icon, its name, and at the end how it is.
    Line,
}

/// What is behind the things of a section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    /// A card for each.
    Card,
    /// One for all of them.
    Group,
    None,
}

/// What takes the accent of a tile that is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lit {
    /// All its box.
    Box,
    /// The circle of its icon.
    Icon,
    /// Only what is written: its icon and how it is.
    Words,
}

/// What a wide tile is called.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Title {
    /// What it is ("Wi-Fi"), and under it what it is on.
    Own,
    /// What it is on (the network, the headphones), and under it what it is.
    Thing,
}

/// How thick the letters and the icons are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    Light,
    Normal,
    Bold,
    Heavy,
}

/// How the tiles of a section are. Sizes in px at 100 %.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tiles {
    pub form: Form,
    pub columns: usize,
    pub high: f32,
    pub round: f32,
    pub ground: Ground,
    pub lit: Lit,
    /// How wide the circle its icon is in is. 0: in none.
    pub circle: f32,
    /// How big its icon, its name and how it is are; and what it has around them.
    pub icon: f32,
    pub text: f32,
    pub state: f32,
    pub pad: f32,
    /// Whether what it opens is marked on it. Without its arrow, a click on a wide one with a subview opens that, as on a small one.
    pub arrow: bool,
    pub title: Title,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slide {
    /// Its icon, a thick bar, and its number.
    Bar,
    /// A box that fills, with its icon and its number in it.
    Block,
    /// Its icon, a thin line, and its number.
    Line,
    /// Its name and its number over a row of notches.
    Notches,
    /// Its icon, a ruler with a mark on it, and its number.
    Ruler,
    /// A dial with its number in the middle.
    Dial,
    /// It stands, and fills from its foot. The small tiles that come after take the room at its side.
    Pillar,
}

/// How the sliders are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sliders {
    pub form: Slide,
    pub columns: usize,
    pub high: f32,
    /// Of the bar, the line or the notches.
    pub thick: f32,
    pub round: f32,
    pub ground: Ground,
    /// How big its icon and its number are, and what a card has around them. No number of its own: 13, or 26 in a dial.
    pub icon: f32,
    pub text: Option<f32>,
    pub pad: f32,
    /// What is filled, or the accent; and what isn't.
    pub fill: Option<Rgba>,
    pub rest: Rgba,
    pub mixer: Mixer,
}

/// Where the button of the volume mixer is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mixer {
    Under,
    /// A small one at the side of the volume.
    Beside,
    /// Nowhere: the Sound tile opens it too.
    None,
}

/// What is said over everything: how the battery is, or the time in a PC without one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    None,
    Line,
    Number,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foot {
    /// The battery at one end, and the buttons at the other.
    Row,
    /// The buttons all along.
    Spread,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Font {
    /// The one the rest of lumbak is written in.
    Own,
    Mono,
    Serif,
    Technical,
    Hand,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    Same,
    Upper,
    Lower,
}

/// What is drawn on the panel's ground, faintly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    None,
    Dots,
    Grid,
    /// Lines across, close together, as of an old screen.
    Lines,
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
    /// The line around the cards, and how thick it is.
    pub line: Rgba,
    pub line_px: f32,
    /// Of the names, and of the rest.
    pub ink: Rgba,
    pub dim: Rgba,
    /// The icons take these in turn.
    pub icons: Vec<Rgb>,
    pub font: Font,
    pub weight: Weight,
    pub case: Case,
    /// From the panel's edge; between two things; and between two sections.
    pub edge: f32,
    pub gap: f32,
    pub apart: f32,
    pub order: Vec<Section>,
    pub status: Status,
    pub wide: Tiles,
    pub small: Tiles,
    pub sliders: Sliders,
    pub foot: Foot,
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
    Form: Beside "beside", Above "above", Within "within", Under "under", Icon "icon", Line "line";
    Ground: Card "card", Group "group", None "none";
    Lit: Box "box", Icon "icon", Words "words";
    Slide: Bar "bar", Block "block", Line "line", Notches "notches", Ruler "ruler", Dial "dial", Pillar "pillar";
    Title: Own "own", Thing "thing";
    Weight: Light "light", Normal "normal", Bold "bold", Heavy "heavy";
    Mixer: Under "under", Beside "beside", None "none";
    Status: None "none", Line "line", Number "number";
    Foot: Row "row", Spread "spread";
    Font: Own "own", Mono "mono", Serif "serif", Technical "technical", Hand "hand";
    Case: Same "same", Upper "upper", Lower "lower";
    Pattern: None "none", Dots "dots", Grid "grid", Lines "lines", Stars "stars", Rain "rain", Waves "waves", Leaves "leaves";
}

fn word<T: Word>(key: &str, value: &Value) -> Result<T, String> {
    let known = || T::ALL.iter().map(|(_, name)| *name).collect::<Vec<_>>().join(", ");
    let Value::Text(text) = value else { return Err(format!("{key}: one of {}", known())) };
    T::ALL.iter().find(|(_, name)| name == text).map(|(one, _)| *one).ok_or_else(|| format!("{key}: \"{text}\" is none of {}", known()))
}

fn number(key: &str, value: &Value, least: f32, most: f32) -> Result<f32, String> {
    let n = match value {
        Value::Int(n) => *n as f32,
        Value::Real(n) => *n as f32,
        _ => return Err(format!("{key}: a number")),
    };
    if (least..=most).contains(&n) { Ok(n) } else { Err(format!("{key}: {n} is not from {least} to {most}")) }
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

/// The theme in that file, or what is wrong with it. What it doesn't say is as in lumbak's own.
pub fn read(id: &'static str, text: &str) -> Result<Theme, String> {
    let table = store::parse(text);
    if table.is_damaged() {
        return Err("a line that makes no sense: each is `key = value`".into());
    }
    let mut t = Theme::base(id);
    for (key, value) in table.entries() {
        if let Some(rest) = key.strip_prefix("wide_").or((key == "wide").then_some("form")) {
            t.wide.read(key, rest, value)?;
            continue;
        }
        if let Some(rest) = key.strip_prefix("small_").or((key == "small").then_some("form")) {
            t.small.read(key, rest, value)?;
            continue;
        }
        if let Some(rest) = key.strip_prefix("sliders_").or((key == "sliders").then_some("form")) {
            t.sliders.read(key, rest, value)?;
            continue;
        }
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
            "line" => t.line = colour(key, value)?,
            "line_px" => t.line_px = number(key, value, 0.0, 3.0)?,
            "ink" => t.ink = colour(key, value)?,
            "dim" => t.dim = colour(key, value)?,
            "icons" => {
                let Value::List(list) = value else { return Err(format!("{key}: a list of colours")) };
                t.icons = list.iter().map(|one| hex(key, one).map(rgb)).collect::<Result<_, _>>()?;
            }
            "font" => t.font = word(key, value)?,
            "weight" => t.weight = word(key, value)?,
            "case" => t.case = word(key, value)?,
            "edge" => t.edge = number(key, value, 6.0, 24.0)?,
            "gap" => t.gap = number(key, value, 0.0, 16.0)?,
            "apart" => t.apart = number(key, value, 0.0, 28.0)?,
            "order" => {
                let Value::List(list) = value else { return Err(format!("{key}: a list of sections")) };
                let one = |name: &String| Section::ALL.iter().find(|(_, own)| own == name).map(|(section, _)| *section).ok_or_else(|| format!("{key}: there is no \"{name}\""));
                t.order = list.iter().map(one).collect::<Result<_, _>>()?;
                let whole = Section::ALL.iter().all(|(section, _)| t.order.contains(section)) && t.order.len() == Section::ALL.len();
                if !whole || t.order.last() != Some(&Section::Foot) {
                    return Err(format!("{key}: \"wide\", \"sliders\" and \"small\" in any order, and \"foot\" at the end"));
                }
            }
            "status" => t.status = word(key, value)?,
            "foot" => t.foot = word(key, value)?,
            _ => return Err(format!("{key}: there is no such thing")),
        }
    }
    t.check()?;
    Ok(t)
}

impl Tiles {
    fn read(&mut self, key: &str, what: &str, value: &Value) -> Result<(), String> {
        match what {
            "form" => self.form = word(key, value)?,
            "columns" => self.columns = number(key, value, 1.0, 6.0)? as usize,
            "high" => self.high = number(key, value, 28.0, 140.0)?,
            "round" => self.round = number(key, value, 0.0, 60.0)?,
            "ground" => self.ground = word(key, value)?,
            "lit" => self.lit = word(key, value)?,
            "circle" => self.circle = number(key, value, 0.0, 60.0)?,
            "icon" => self.icon = number(key, value, 12.0, 34.0)?,
            "text" => self.text = number(key, value, 10.0, 22.0)?,
            "state" => self.state = number(key, value, 9.0, 18.0)?,
            "pad" => self.pad = number(key, value, 6.0, 26.0)?,
            "arrow" => {
                let Value::Bool(on) = value else { return Err(format!("{key}: true or false")) };
                self.arrow = *on;
            }
            "title" => self.title = word(key, value)?,
            _ => return Err(format!("{key}: there is no such thing")),
        }
        Ok(())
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
        let ends = if arrow { px(self.pad + 20.0) } else { pad };
        // (The room of an icon of the usual size: names are one under another whatever their icons.)
        let cell = px(20.0).max(holds);
        let two = |x: f32, y: f32, room: f32| [Place { x, y, w: room, h: name.1 }, Place { x, y: y + name.1, w: room, h: state.1 }];
        let (own, held, [name_at, state_at]) = match self.form {
            Form::Beside => {
                let left = pad + mid(cell, holds) + if self.circle > 0.0 { 0.0 } else { px(1.0) };
                let from = pad + cell + px(12.0);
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
            Form::Line => {
                let left = pad;
                let from = left + cell + px(10.0);
                let end = w - if arrow { px(self.pad + 16.0) } else { pad };
                let wide = state.0.min((end - from) * 0.5);
                (whole, (left + mid(cell, holds), mid(h, circle.max(sign.1))), [Place { x: from, y: mid(h, name.1), w: end - wide - px(8.0) - from, h: name.1 }, Place { x: end - wide, y: mid(h, state.1), w: wide, h: state.1 }])
            }
        };
        let high = circle.max(sign.1);
        let around = Place { x: held.0, y: held.1, w: holds, h: high };
        // (With no circle there is only its box to be lit.)
        let lit = if self.lit == Lit::Icon && circle > 0.0 { around } else { own };
        let sign = Place { x: held.0 + mid(holds, sign.0), y: held.1 + mid(high, sign.1), w: sign.0, h: sign.1 };
        Face { own, circle: (circle > 0.0).then_some(around), lit, sign, name: name_at, state: state_at }
    }

    /// Whether how it is has a place in it.
    pub fn tells(&self) -> bool {
        matches!(self.form, Form::Beside | Form::Above | Form::Line)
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

impl Sliders {
    fn read(&mut self, key: &str, what: &str, value: &Value) -> Result<(), String> {
        match what {
            "form" => self.form = word(key, value)?,
            "columns" => self.columns = number(key, value, 1.0, 4.0)? as usize,
            "high" => self.high = number(key, value, 28.0, 200.0)?,
            "thick" => self.thick = number(key, value, 2.0, 60.0)?,
            "round" => self.round = number(key, value, 0.0, 60.0)?,
            "ground" => self.ground = word(key, value)?,
            "icon" => self.icon = number(key, value, 12.0, 34.0)?,
            "text" => self.text = Some(number(key, value, 10.0, 48.0)?),
            "pad" => self.pad = number(key, value, 6.0, 26.0)?,
            "fill" => self.fill = Some(colour(key, value)?),
            "rest" => self.rest = colour(key, value)?,
            "mixer" => self.mixer = word(key, value)?,
            _ => return Err(format!("{key}: there is no such thing")),
        }
        Ok(())
    }

    /// How big its number is.
    pub fn count(&self) -> f32 {
        self.text.unwrap_or(if self.form == Slide::Dial { 26.0 } else { 13.0 })
    }

    /// Whether what it is of is written in it: if not, it is over it when there are several screens.
    pub fn is_named(&self) -> bool {
        matches!(self.form, Slide::Notches | Slide::Dial)
    }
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
            line: white(0),
            line_px: 0.0,
            ink: white(255),
            dim: white(168),
            icons: Vec::new(),
            font: Font::Own,
            weight: Weight::Normal,
            case: Case::Same,
            edge: 18.0,
            gap: 8.0,
            apart: 14.0,
            order: Section::ALL.map(|(section, _)| section).to_vec(),
            status: Status::None,
            wide: Tiles { form: Form::Beside, columns: 2, high: 56.0, round: 16.0, ground: Ground::Card, lit: Lit::Box, circle: 0.0, icon: 15.0, text: 13.0, state: 12.5, pad: 12.0, arrow: true, title: Title::Own },
            small: Tiles { form: Form::Under, columns: 4, high: 68.0, round: 16.0, ground: Ground::Card, lit: Lit::Box, circle: 0.0, icon: 15.0, text: 11.0, state: 11.0, pad: 12.0, arrow: true, title: Title::Own },
            sliders: Sliders { form: Slide::Bar, columns: 1, high: 40.0, thick: 26.0, round: 60.0, ground: Ground::None, icon: 15.0, text: None, pad: 12.0, fill: None, rest: white(31), mixer: Mixer::Under },
            foot: Foot::Row,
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
        let small = |of: &Tiles, what: &str| {
            // (A line of letters is a third higher than they are.)
            let (holds, words) = (of.icon.max(of.circle), (of.text + of.state) * 1.33);
            let need: f32 = match of.form {
                Form::Above => 2.0 * of.pad - 3.0 + holds + words,
                Form::Under => holds + 40.0,
                Form::Within => holds + of.text * 1.33 + 19.0,
                Form::Beside => words.max(holds) + 10.0,
                Form::Icon | Form::Line => 28f32.max(holds + 8.0),
            }.floor();
            if of.form == Form::Under && of.text > 12.0 {
                return Err(format!("{what}_text: 12 at most with \"under\""));
            }
            let wide = match of.form {
                Form::Beside | Form::Above => 2,
                Form::Line => 1,
                Form::Within | Form::Under => 4,
                Form::Icon => 6,
            };
            if of.high < need {
                return Err(format!("{what}_high: it takes {need} at least"));
            }
            if of.columns > wide { Err(format!("{what}_columns: {wide} at most, so that the names fit")) } else { Ok(()) }
        };
        small(&self.wide, "wide")?;
        small(&self.small, "small")?;
        let s = &self.sliders;
        let (least, columns) = match s.form {
            Slide::Bar | Slide::Line | Slide::Ruler | Slide::Block => (32.0, 1),
            Slide::Notches => (56.0, 2),
            Slide::Dial => (110.0, 2),
            Slide::Pillar => (0.0, 4),
        };
        if s.high < least || s.columns > columns {
            return Err(format!("sliders: that kind takes {least} px of height at least, and {columns} in a row at most"));
        }
        if s.form == Slide::Pillar && (s.columns != self.small.columns || !matches!(self.small.form, Form::Icon | Form::Within)) {
            return Err("sliders = \"pillar\": the small tiles go beside them, as many in a row, and are \"icon\" or \"within\"".into());
        }
        if s.form == Slide::Pillar && !self.order.windows(2).any(|two| two == [Section::Sliders, Section::Small]) {
            return Err("order: with \"pillar\", \"small\" goes right after \"sliders\", for they stand side by side".into());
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

    pub fn cased(&self, text: &str) -> String {
        match self.case {
            Case::Same => text.to_string(),
            Case::Upper => text.to_uppercase(),
            Case::Lower => text.to_lowercase(),
        }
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
            ("gap = 90", "gap: 90 is not from"),
            ("card = \"red\"", "card: \"red\" is not"),
            ("colour = 3", "colour: there is no such thing"),
            ("what", "a line that makes no sense"),
            ("ground = \"#ffffff\"", "ink can't be read"),
            ("order = [\"foot\", \"wide\", \"sliders\", \"small\"]", "order: "),
            ("sliders = \"pillar\"", "sliders"),
            ("small_columns = 6", "small_columns: 4 at most"),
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
            for circle in [0.0, 36.0] {
                for (w, scale) in [(74.0, 1.0), (158.0, 1.0), (324.0, 1.0), (486.0, 1.5)] {
                    if w < 100.0 && matches!(form, Form::Beside | Form::Above | Form::Line) {
                        continue;
                    }
                    let tiles = Tiles { form: *form, high: 80.0, circle, ..Theme::base("a").wide };
                    let (h, words) = (80.0 * scale, [(18.0 * scale, 18.0 * scale), (300.0, 16.0 * scale), (120.0, 14.0 * scale)]);
                    let face = tiles.face((w, h), words, true, scale);
                    for (what, at) in [("own", face.own), ("lit", face.lit), ("sign", face.sign), ("name", face.name), ("state", face.state)] {
                        assert!(at.x >= 0.0 && at.y >= 0.0 && at.w >= 0.0 && at.x + at.w <= w && at.y + at.h <= h, "{form:?} {circle} {w}: {what} {at:?}");
                    }
                    for at in [face.name, face.state].into_iter().filter(|at| at.w > 0.0) {
                        let (a, b) = (face.sign, at);
                        assert!(a.x + a.w <= b.x || a.y + a.h <= b.y, "{form:?} {circle} {w}: {a:?} {b:?}");
                    }
                }
            }
        }
    }
}
