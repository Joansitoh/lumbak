//! The colours offered for each thing that has one.
use super::*;

/// Colours that are told apart on glass, and light enough for a mark in them to be read there.
pub(super) const COLOURS: [Rgb; 6] = [[108, 184, 255], [95, 214, 168], [255, 196, 92], [255, 140, 122], [245, 138, 194], [176, 150, 255]];

/// And those of the bar's glass, dark for white to be read on them: black and two greys; and a blue, a green, a red and a violet.
pub(super) const GROUNDS: [Rgb; 7] = [[0, 0, 0], [42, 44, 50], [28, 40, 62], [16, 38, 92], [6, 62, 60], [88, 22, 40], [56, 32, 102]];

/// What a colour is picked by hand for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::bar::sheet) enum Hue {
    Accent,
    /// The bar's glass.
    Ground,
    /// What is on in the status panel.
    Quick,
    /// The mark of Start's tile.
    Start,
    Icons(Whose, Which),
}

impl Hue {
    /// Whose look it is about.
    pub fn whose(self) -> Whose {
        if let Hue::Icons(whose, _) = self { whose } else { Whose::All }
    }
}

/// What a swatch shows.
#[derive(Clone, Copy)]
pub(in crate::bar::sheet) enum Swatch {
    /// Each icon's own colours.
    Own,
    Nothing,
    /// None in particular: as it is when nobody chooses.
    Auto,
    Paint(Color),
    /// One that may change while it is looked at: the accent, or Windows'.
    Live(crate::bar::Tint),
    /// A colour of the user's: that one, when it is the one chosen.
    Free(Option<Color>),
}

/// The swatches of a colour that `is` chosen: none of them (`first`), its `greys`, those there are for all, and one of
/// the user's own, which is also the one chosen while it is being picked (`free`). `to`: what a click on one does; `pick`, on
/// the last.
pub(super) fn swatches(first: Swatch, greys: &[Rgb], is: Tint, free: bool, to: impl Fn(Tint) -> Act, pick: Act) -> Vec<(Swatch, Act, bool)> {
    let fixed = |c| (Swatch::Paint(colour(c)), Tint::Fixed(c));
    let offered = std::iter::once((first, Tint::Own)).chain(greys.iter().copied().map(fixed)).chain([(Swatch::Live(accent::LIVE), Tint::Accent)]).chain(COLOURS.map(fixed));
    let all = offered.map(|(swatch, tint)| (swatch, to(tint), !free && tint == is)).collect();
    with_free(all, is.colour(accent::rgb()), pick)
}

/// And after them the one of the user's own, which is the one chosen if none of `all` is: then it is that colour.
pub(super) fn with_free(mut all: Vec<(Swatch, Act, bool)>, is: Option<Rgb>, pick: Act) -> Vec<(Swatch, Act, bool)> {
    let free = all.iter().all(|(.., lit)| !lit);
    all.push((Swatch::Free(is.filter(|_| free).map(colour)), pick, free));
    all
}

/// The swatches of the accent: lumbak's own, Windows', the ready ones and the free one. (`free`: it is being picked.)
pub(in crate::bar::sheet) fn accents(chosen: &Settings, free: bool) -> Vec<(Swatch, Act, bool)> {
    let (paint, windows) = (|c| Swatch::Paint(colour(c)), colours::read().accent);
    let offered = [(paint(OWN), Chosen::Own), (Swatch::Live(colour(windows).into()), Chosen::Windows)].into_iter().chain(PRESETS.map(|c| (paint(c), Chosen::Fixed(c))));
    let all = offered.map(|(swatch, to)| (swatch, Act::Become(Settings { accent: to, ..chosen.clone() }), !free && to == chosen.accent)).collect();
    with_free(all, Some(chosen.accent.colour(windows)), Act::Free(Hue::Accent))
}

/// Those of the bar's glass: its own colour, the dark ones, the accent and the free one, which is seen as dark as the bar has it.
pub(in crate::bar::sheet) fn grounds(chosen: &Settings, free: bool) -> Vec<(Swatch, Act, bool)> {
    let paint = |c| (Swatch::Paint(colour(c)), Tint::Fixed(c));
    let (greys, colours) = GROUNDS.split_at(3);
    let offered = std::iter::once((Swatch::Auto, Tint::Own)).chain(greys.iter().copied().map(paint)).chain([(Swatch::Live(accent::LIVE), Tint::Accent)]).chain(colours.iter().copied().map(paint));
    let all = offered.map(|(swatch, tint)| (swatch, Act::Become(Settings { bar_tint: tint, ..chosen.clone() }), !free && tint == chosen.bar_tint)).collect();
    with_free(all, chosen.bar_tint.colour(accent::rgb()).map(ground), Act::Free(Hue::Ground))
}

/// Those of the status panel: its theme's own, or any other.
pub(in crate::bar::sheet) fn quick_tints(chosen: &Settings, free: bool) -> Vec<(Swatch, Act, bool)> {
    let own = lumbak_core::theme::named(chosen.quick_theme).accent.map_or(Swatch::Live(accent::LIVE), |own| Swatch::Paint(colour(own)));
    swatches(own, &[], chosen.quick_accent, free, |tint| Act::Become(Settings { quick_accent: tint, ..chosen.clone() }), Act::Free(Hue::Quick))
}

/// Those of the mark of Start's tile: white, as it is, or any other.
pub(in crate::bar::sheet) fn start_tints(chosen: &Settings, free: bool) -> Vec<(Swatch, Act, bool)> {
    swatches(Swatch::Paint(WHITE), &[], chosen.start_tint, free, |tint| Act::Become(Settings { start_tint: tint, ..chosen.clone() }), Act::Free(Hue::Start))
}
