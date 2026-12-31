//! What tells one flat look from another where only sizes and paint do: a [`Skin`] for each Windows. The bar and what
//! comes out of it ask for theirs ([`Bar::skin`]) and know no look by its name; what only one of them has is in files of
//! its own (`marks81.rs`, `aero.rs`, `titles.rs`), and is there if its skin says so.
use super::{CLEAR, ink};
use crate::bar::*;
use crate::bar::looks::flat::{BOARD, GROUND, MENU, NOTE, RIM};
use lumbak_compose::{Coat, DOWN, Page, Rise, Shade, Sheet};
use lumbak_core::aero;
use lumbak_core::flat::Measures;
use lumbak_core::settings::ButtonSize;
use lumbak_core::{settings, tint};

/// The kinds of things that come out of a flat bar.
#[derive(Clone, Copy, PartialEq)]
pub(in crate::bar) enum Kind {
    /// A panel with white words on what is dark.
    Board,
    /// The icons that are kept away.
    Drawer,
    /// Pictures of windows; and the name of a thing.
    Note,
    Name,
    Menu,
    /// The volume's box, and the clock's.
    Box,
    /// What comes from the side of the screen, all its height: the notifications.
    Side,
}

/// What says that an app is open, or in front.
#[derive(Clone, Copy, PartialEq)]
pub(in crate::bar) enum Under {
    /// A line at its foot, and a light over all of its button in front.
    Line,
    /// Windows 8.1's plates (`marks81.rs`).
    Sheets,
    /// Windows 7's frames of glass (`aero.rs`).
    Frames,
    /// Windows Vista's buttons, each with its window's title (`titles.rs`).
    Titles,
}

/// Start's mark on its button.
pub(in crate::bar) enum Mark {
    /// Four square panes: the first px across the button, the side, and what is between them.
    Panes(f32, f32, f32),
    /// A drawing in px at 100 % (`compose::logo`), and where its corner is.
    Drawn(&'static str, (f32, f32)),
}

/// A small sign.
#[derive(Clone, Copy)]
pub(in crate::bar) enum Drawing {
    /// Of Windows' own typeface.
    Glyph(&'static str),
    /// In a box of 24.
    Drawn(&'static str),
    /// Windows 7's flag: with something to say, or not.
    Flag(bool),
}

impl Drawing {
    /// Painted in the middle of that, alone; `glyph` writes those that are glyphs.
    pub fn on(self, on: &Surface, glyph: &Text, scale: f32) -> Result<()> {
        let middle = |w: f32, h: f32| (((on.size().0 as f32 - w) / 2.0).round(), ((on.size().1 as f32 - h) / 2.0).round());
        match self {
            Drawing::Glyph(what) => {
                let (w, h) = glyph.measure(what)?;
                on.paint(|dc| glyph.draw(dc, what, middle(w, h).0, middle(w, h).1, f32::MAX))
            }
            Drawing::Drawn(path) => {
                let side = (SIGN * scale).round();
                on.paint(|dc| logo(dc, path, middle(side, side), side, WHITE))
            }
            Drawing::Flag(some) => crate::bar::looks::aero::flag(on, scale, some),
        }
    }
}

/// How big a drawn sign is: as a glyph.
const SIGN: f32 = 16.0;

/// What a thing is made of.
pub(in crate::bar) struct Stuff {
    tint: Tint,
    /// None: one plain colour, with the look's thin line.
    coat: Option<&'static Coat>,
    /// How round its corners are.
    round: f32,
    /// What is written on it.
    ink: Color,
}

#[derive(Clone, Copy)]
enum Tint {
    Plain(Color),
    /// The bar's own.
    Bar,
    /// The user's colour, as Windows 7's glass is: so much of it.
    Window(u8),
    /// The dark of Windows Vista's bar under what its glass is painted with: so much of it.
    Night(u8),
    /// That colour darkened until white reads on it, as Windows 8.1's: so much of it. And its dark shade.
    Accent(u8),
    Deep,
}

pub(in crate::bar) struct Skin {
    pub look: settings::Look,
    pub sizes: Measures,
    /// An app's icon.
    pub icon: f32,
    /// The arrow of the icons that are kept away, on a bar at each edge (`Edge`), and its size if it is a glyph.
    pub arrow: ([Drawing; 4], f32),
    /// The notifications' sign without any, and with some.
    pub bell: [Drawing; 2],
    /// None: the orb.
    pub mark: Option<Mark>,
    pub under: Under,
    /// A line along the bar's outer edge, and one before the desktop's strip.
    pub line: Option<Color>,
    pub strip: Option<Color>,
    /// How much of the light there is under the pointer, and with the button down.
    pub hover: f32,
    pub pressed: f32,
    /// The clock's lines, from the top of the bar: the time's, and the day's if that is there too.
    pub lines: &'static [f32],
    /// Between the bar and what comes out of it, and from there to the sides of the screen.
    pub gap: f32,
    /// What comes out moves the last bit to its place, and doesn't only fade in there.
    pub slides: bool,
    /// A window's card among the pictures, what is over the picture, and what is around them all.
    pub card: (f32, f32),
    pub title: f32,
    pub around: f32,
    /// How high a name's box is.
    pub name: f32,
    /// What is behind the bar is blurred.
    blurs: bool,
    ground: Stuff,
    board: Stuff,
    drawer: Stuff,
    note: Stuff,
    tip: Stuff,
    menu: Stuff,
    small: Stuff,
    side: Stuff,
}

/// A sheet of Windows 7's glass, or Vista's.
const fn glass(much: u8, coat: &'static Coat) -> Stuff {
    Stuff { tint: Tint::Window(much), coat: Some(coat), round: 6.0, ink: WHITE }
}

/// A sheet of one plain colour, with that written on it.
const fn plain(tint: Tint, ink: Color) -> Stuff {
    Stuff { tint, coat: None, round: 0.0, ink }
}

// ---- Windows 7's (docs/WINDOWS7.md)

/// How much the glass blurs what is behind it.
const BLUR: f32 = 6.0;
/// How much of the user's colour a panel's frame has.
const FROST: u8 = 150;
/// The bar's sheet; its edges are plates (`aero.rs`): a bar has them at one side only.
const BAR: Coat = Coat { ramp: &[(0.0, ink(51, 0x2D4B64)), (1.0, ink(51, 0x2D4B64))], to: DOWN, line: CLEAR, inner: CLEAR, page: None };
/// Glass to read white words on, as the Start menu's right side.
pub(in crate::bar) const DARK: Coat = Coat { ramp: &[(0.0, ink(110, 0x0C1A28)), (0.45, ink(185, 0x0A1622)), (1.0, ink(140, 0x0C1A28))], to: DOWN, line: ink(220, 0x182D3F), inner: ink(90, 0xC4DCF0), page: None };
/// And around pictures of windows.
const PANE: Coat = Coat { ramp: &[(0.0, ink(96, 0x9DB4C8)), (0.35, ink(104, 0x4C6478)), (1.0, ink(112, 0x2F4A60))], to: (0.35, 1.0), line: ink(230, 0x1B3346), inner: ink(150, 0xC6DEF4), page: None };
/// A panel's: a frame of glass, a white sheet in it, and the band at its foot with a link; or with two.
const PAGE: Page = Page { inside: 8.0, foot: flyout::BAND, ramp: &[(0.0, WHITE), (1.0, WHITE)], band: [ink(255, 0xF1F5FB), ink(255, 0xCCD9EA)], line: ink(255, 0x324663), outer: ink(255, 0xC6D5EC) };
pub(in crate::bar) const FRAME: Coat = Coat {
    ramp: &[(0.0, ink(120, 0xFFFFFF)), (0.24, ink(70, 0xE4EFFA)), (0.241, ink(34, 0xC8DCF0)), (1.0, ink(50, 0xD8E8F8))],
    to: DOWN,
    line: ink(200, 0x111A28),
    inner: ink(200, 0xE6EDF7),
    page: Some(&PAGE),
};
pub(in crate::bar) const FRAMES: Coat = Coat { page: Some(&Page { foot: flyout::BANDS, ..PAGE }), ..FRAME };
/// A jump list's: the sheet alone, whose band is as high as what is on it (`menu7.rs`).
const JUMP: Coat = Coat { page: Some(&Page { inside: 7.0, foot: 0.0, ramp: &[(0.0, ink(255, 0xF0F4FB)), (0.3, WHITE), (0.7, WHITE), (1.0, ink(255, 0xF0F4FB))], ..PAGE }), ..FRAME };
/// A plain menu's.
pub(in crate::bar) const SHEET: Coat = Coat { ramp: &[(0.0, ink(255, 0xF8F9FA)), (1.0, ink(255, 0xF0F1F2))], to: DOWN, line: ink(255, 0x979797), inner: WHITE, page: None };
const TIP: Coat = Coat { ramp: &[(0.0, WHITE), (0.15, WHITE), (1.0, ink(255, 0xE4E5F0))], to: DOWN, line: ink(255, 0x767676), inner: CLEAR, page: None };

// ---- Windows Vista's (docs/VISTA.md)

/// Where nothing is seen through its bar.
const NIGHT: Color = ink(0, 0x0B1016);
/// Its bar: light grey glass, and black from half way down. The edges are plates, as 7's.
const VISTA_BAR: Coat = Coat {
    ramp: &[(0.0, ink(212, 0x969A9E)), (0.17, ink(206, 0x85898E)), (0.35, ink(196, 0x63686C)), (0.499, ink(192, 0x464A51)), (0.5, ink(166, 0x060F17)), (0.9, ink(172, 0x040D14)), (1.0, ink(190, 0x02080C))],
    to: DOWN,
    line: CLEAR,
    inner: CLEAR,
    page: None,
};
/// The same to read white words on, as its Start menu's right side.
pub(in crate::bar) const VISTA_DARK: Coat = Coat { ramp: &[(0.0, ink(214, 0x5C646F)), (0.12, ink(208, 0x3A4552)), (0.4, ink(206, 0x22303F)), (1.0, ink(214, 0x0B1826))], to: DOWN, line: ink(235, 0x0C1220), inner: ink(200, 0x8B939C), page: None };
/// Around a picture of a window.
const VISTA_PANE: Coat = Coat { ramp: &[(0.0, ink(150, 0xE8EEF3)), (0.45, ink(110, 0xC4CED8)), (0.451, ink(84, 0x9FAEBC)), (1.0, ink(120, 0xD3DDE6))], to: DOWN, line: ink(225, 0x1A222C), inner: ink(215, 0xF6FAFD), page: None };
/// Around the pictures of Alt+Tab: big, it has no break.
const VISTA_BAND: Coat = Coat { ramp: &[(0.0, ink(110, 0xE8EEF3)), (0.35, ink(70, 0xC4CED8)), (1.0, ink(84, 0xD3DDE6))], ..VISTA_PANE };
/// A panel's is 7's, with a grey band; a menu's sheet, flatter.
const VISTA_PAGE: Page = Page { band: [ink(255, 0xF0F0F0), ink(255, 0xDFDFDF)], ..PAGE };
pub(in crate::bar) const VISTA_FRAME: Coat = Coat { page: Some(&VISTA_PAGE), ..FRAME };
pub(in crate::bar) const VISTA_FRAMES: Coat = Coat { page: Some(&Page { foot: flyout::BANDS, ..VISTA_PAGE }), ..FRAME };
pub(in crate::bar) const VISTA_SHEET: Coat = Coat { ramp: &[(0.0, ink(255, 0xF5F5F5)), (1.0, ink(255, 0xF0F0F0))], ..SHEET };

impl Skin {
    pub const WINDOWS10: Skin = {
        Skin {
            look: settings::Look::Windows10,
            sizes: Measures::WINDOWS10,
            icon: ICON,
            arrow: (drawer::ARROW, 12.0),
            bell: [Drawing::Glyph("\u{E91C}"), Drawing::Glyph("\u{E7E7}")],
            mark: Some(Mark::Panes(16.0, 16.0, 1.0)),
            under: Under::Line,
            line: None,
            strip: Some(Color { A: 97, ..WHITE }),
            hover: 0.35,
            pressed: 0.2,
            lines: &[2.0, 20.0],
            gap: 0.0,
            slides: true,
            card: flat::CARD,
            title: flat::NAME,
            around: 0.0,
            name: 26.0,
            blurs: true,
            ground: plain(Tint::Bar, WHITE),
            board: plain(Tint::Plain(BOARD), WHITE),
            drawer: plain(Tint::Bar, WHITE),
            note: plain(Tint::Plain(NOTE), WHITE),
            tip: plain(Tint::Plain(NOTE), WHITE),
            menu: plain(Tint::Plain(MENU), WHITE),
            small: plain(Tint::Plain(BOARD), WHITE),
            side: plain(Tint::Plain(BOARD), WHITE),
        }
    };

    pub const WINDOWS81: Skin = {
        // (Black words.)
        const INK: Color = ink(255, 0x1A1A1A);
        Skin {
            look: settings::Look::Windows81,
            sizes: Measures::WINDOWS81,
            icon: 32.0,
            arrow: ([Drawing::Drawn("M6 14.5L12 8.5L18 14.5z"), Drawing::Drawn("M6 9.5L12 15.5L18 9.5z"), Drawing::Drawn("M9.5 6L15.5 12L9.5 18z"), Drawing::Drawn("M14.5 6L8.5 12L14.5 18z")], 12.0),
            bell: [Drawing::Drawn("M4 2h2v20H4zM7 3h14l-3.5 5 3.5 5H7zM8.8 4.8v6.4h8.8l-2.3-3.2 2.3-3.2z"), Drawing::Drawn("M4 2h2v20H4zM7 3h14l-3.5 5 3.5 5H7z")],
            // (Four panes seen a little from the side.)
            mark: Some(Mark::Drawn("M0 3L11 1.7V11H0zM12 1.6L26 0V11H12zM0 12H11V21.3L0 20zM12 12H26V23L12 21.4z", (12.0, 8.0))),
            under: Under::Sheets,
            line: Some(ink(26, 0)),
            strip: None,
            hover: 1.0,
            pressed: 0.5,
            lines: &[4.0, 21.0],
            gap: 0.0,
            slides: true,
            card: (229.0, 158.0),
            title: 30.0,
            around: 8.0,
            name: 26.0,
            blurs: false,
            ground: plain(Tint::Accent(217), WHITE),
            board: plain(Tint::Deep, WHITE),
            drawer: plain(Tint::Accent(217), WHITE),
            note: plain(Tint::Accent(240), WHITE),
            tip: plain(Tint::Plain(WHITE), INK),
            menu: plain(Tint::Plain(WHITE), INK),
            small: plain(Tint::Plain(WHITE), INK),
            side: plain(Tint::Deep, WHITE),
        }
    };

    pub const WINDOWS7: Skin = {
        Skin {
            look: settings::Look::Windows7,
            sizes: Measures::WINDOWS7,
            icon: 32.0,
            arrow: ([Drawing::Glyph("\u{EDDB}"), Drawing::Glyph("\u{EDDC}"), Drawing::Glyph("\u{E76C}"), Drawing::Glyph("\u{E76B}")], 8.0),
            bell: [Drawing::Flag(false), Drawing::Flag(true)],
            mark: None,
            under: Under::Frames,
            // (Plates of its own, in `aero.rs`.)
            line: None,
            strip: None,
            hover: 1.0,
            pressed: 0.5,
            lines: &[4.0, 21.0],
            gap: 8.0,
            slides: false,
            card: (217.0, 180.0),
            title: 29.0,
            around: 9.0,
            name: 21.0,
            blurs: true,
            ground: Stuff { round: 0.0, ..glass(64, &BAR) },
            board: glass(90, &DARK),
            drawer: glass(FROST, &FRAME),
            note: glass(70, &PANE),
            tip: Stuff { tint: Tint::Plain(WHITE), coat: Some(&TIP), round: 3.0, ink: ink(255, 0x575757) },
            menu: Stuff { tint: Tint::Plain(WHITE), coat: Some(&SHEET), round: 0.0, ink: ink(255, 0) },
            // (Not its own yet.)
            small: plain(Tint::Plain(BOARD), WHITE),
            side: plain(Tint::Plain(BOARD), WHITE),
        }
    };

    pub const VISTA: Skin = {
        Skin {
            look: settings::Look::WindowsVista,
            sizes: Measures::VISTA,
            icon: 16.0,
            arrow: ([Drawing::Glyph("\u{E76B}"), Drawing::Glyph("\u{E76B}"), Drawing::Glyph("\u{E70E}"), Drawing::Glyph("\u{E70E}")], 9.0),
            under: Under::Titles,
            hover: 0.8,
            pressed: 0.4,
            lines: &[7.0],
            gap: 4.0,
            // (Of the picture alone: its title is over it, as a name.)
            card: (188.0, 142.0),
            title: 6.0,
            around: 2.0,
            ground: Stuff { tint: Tint::Night(0), round: 0.0, ..glass(0, &VISTA_BAR) },
            board: Stuff { tint: Tint::Night(40), ..glass(0, &VISTA_DARK) },
            drawer: glass(FROST, &VISTA_FRAME),
            note: glass(60, &VISTA_PANE),
            menu: Stuff { tint: Tint::Plain(WHITE), coat: Some(&VISTA_SHEET), round: 0.0, ink: ink(255, 0) },
            ..Skin::WINDOWS7
        }
    };

    /// The same with the apps' buttons and icons of another size.
    const fn sized(self, button: f32, icon: f32) -> Skin {
        Skin { sizes: self.sizes.with_buttons(button), icon, ..self }
    }

    const SMALL: [Skin; 3] = [Skin::WINDOWS10.sized(36.0, 18.0), Skin::WINDOWS81.sized(44.0, 24.0), Skin::WINDOWS7.sized(44.0, 24.0)];
    const COMPACT: [Skin; 3] = [Skin::WINDOWS10.sized(24.0, 16.0), Skin::WINDOWS81.sized(28.0, 16.0), Skin::WINDOWS7.sized(28.0, 16.0)];

    /// That look's, if it is one of a flat bar, with buttons of that size. (Vista's have their windows' titles, and are as wide as they fit.)
    pub fn of(look: settings::Look, size: ButtonSize) -> Option<&'static Skin> {
        let all: [&'static Skin; 3] = match size {
            ButtonSize::Normal => [&Skin::WINDOWS10, &Skin::WINDOWS81, &Skin::WINDOWS7],
            ButtonSize::Small => [&Skin::SMALL[0], &Skin::SMALL[1], &Skin::SMALL[2]],
            ButtonSize::Compact => [&Skin::COMPACT[0], &Skin::COMPACT[1], &Skin::COMPACT[2]],
        };
        match look {
            settings::Look::Windows10 => Some(all[0]),
            settings::Look::Windows81 => Some(all[1]),
            settings::Look::Windows7 => Some(all[2]),
            settings::Look::WindowsVista => Some(&Skin::VISTA),
            _ => None,
        }
    }

    /// Whether it is glass and light, and has the orb and the rest of `aero.rs`.
    pub fn aero(&self) -> bool {
        self.ground.coat.is_some()
    }

    /// Whether each window has a button with its title.
    pub fn titled(&self) -> bool {
        self.sizes.titles.is_some()
    }

    fn stuff(&self, kind: Kind) -> &Stuff {
        match kind {
            Kind::Board => &self.board,
            Kind::Drawer => &self.drawer,
            Kind::Note => &self.note,
            Kind::Name => &self.tip,
            Kind::Menu => &self.menu,
            Kind::Box => &self.small,
            Kind::Side => &self.side,
        }
    }

    pub fn round(&self, kind: Kind) -> f32 {
        self.stuff(kind).round
    }

    pub fn ink(&self, kind: Kind) -> Color {
        self.stuff(kind).ink
    }
}

/// The user's colours in Windows, as this look goes by them, and the shadow of what stands over the desktop.
pub(in crate::bar) struct Dye<'a> {
    pub skin: &'static Skin,
    pub colours: lumbak_platform::colours::Colours,
    pub shade: Option<&'a Shade>,
}

impl<'a> Dye<'a> {
    fn colour(&self, tint: Tint) -> Color {
        let of = |a, [r, g, b]: [u8; 3]| Color { A: a, R: r, G: g, B: b };
        let some = |much| if self.colours.solid { 255 } else { much };
        match tint {
            Tint::Plain(colour) => colour,
            Tint::Bar => Color { A: some(GROUND.A), ..GROUND },
            Tint::Window(much) => of(some(much), aero::glass(self.colours.accent)),
            Tint::Night(much) => Color { A: some(much), ..NIGHT },
            Tint::Accent(much) => of(some(much), tint::readable(self.colours.accent)),
            Tint::Deep => of(255, tint::deep(self.colours.accent)),
        }
    }

    /// The tint of the bar itself.
    pub fn ground(&self) -> Color {
        self.colour(self.skin.ground.tint)
    }

    /// And of a glass of that kind.
    pub fn tint(&self, kind: Kind) -> Color {
        self.colour(self.skin.stuff(kind).tint)
    }

    fn sheet(&self, stuff: &Stuff) -> Option<Sheet<'a>> {
        stuff.coat.map(|coat| Sheet { tint: self.colour(stuff.tint), blur: BLUR, coat, shade: self.shade })
    }

    /// The bar.
    pub fn bar(&self, engine: &Engine, screen: &Screen, at: Shape) -> Result<Glass> {
        match self.sheet(&self.skin.ground) {
            Some(sheet) => Glass::coated(engine, screen, at, Sheet { shade: None, ..sheet }),
            None if self.skin.blurs => Glass::flat(engine, screen, at, self.ground(), None),
            None => Glass::clear(engine, screen, at, self.ground()),
        }
    }

    /// A panel of Windows 7's, in such a frame.
    pub fn rise(&self, painter: &Painter, screen: &Screen, at: Shape, frame: &'static Coat) -> Result<Rise> {
        // (What is all dark glass goes by no colour in a look whose glass is black.)
        let tint = match self.skin.board.tint {
            night @ Tint::Night(_) if frame.page.is_none() => night,
            _ => Tint::Window(FROST),
        };
        let sheet = Sheet { tint: self.colour(tint), blur: BLUR, coat: frame, shade: self.shade };
        Rise::coated(painter, screen, at, sheet)
    }

    /// A jump list of Windows 7's.
    pub fn jump(&self, ground: &Glass, screen: &Screen, at: Shape) -> Result<Glass> {
        ground.another_coated(screen, at, Sheet { tint: self.colour(Tint::Window(FROST)), blur: BLUR, coat: &JUMP, shade: self.shade })
    }

    /// The band of Windows Vista's Alt+Tab.
    pub fn band(&self, ground: &Glass, screen: &Screen, at: Shape) -> Result<Glass> {
        ground.another_coated(screen, at, Sheet { tint: self.colour(Tint::Window(FROST)), blur: BLUR, coat: &VISTA_BAND, shade: self.shade })
    }

    /// A glass of that kind on the bar's screen, whose glass is `ground`.
    pub fn glass(&self, ground: &Glass, screen: &Screen, at: Shape, kind: Kind) -> Result<Glass> {
        let stuff = self.skin.stuff(kind);
        match self.sheet(stuff) {
            Some(sheet) => ground.another_coated(screen, at, sheet),
            // (A line of light, or of shade on what is white.)
            None => ground.another(screen, at, self.colour(stuff.tint), Some(if stuff.ink == WHITE { RIM } else { ink(82, 0) })),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_platform::colours::Colours;
    use settings::Look;

    const NOW: Colours = Colours { light: [118, 185, 237], accent: [255, 235, 59], solid: false };

    fn ground(skin: &'static Skin, colours: Colours) -> Color {
        Dye { skin, colours, shade: None }.ground()
    }

    #[test]
    fn the_flat_looks_have_a_skin_and_no_other() {
        for look in [Look::Islands, Look::Base, Look::Macos, Look::Windows11, Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista] {
            for size in [ButtonSize::Normal, ButtonSize::Small, ButtonSize::Compact] {
                assert_eq!(Skin::of(look, size).map(|s| s.look), Some(look).filter(|l| l.flat()));
            }
        }
    }

    #[test]
    fn white_words_read_on_windows_81s_bar_of_any_accent() {
        let bar = ground(&Skin::WINDOWS81, NOW);
        assert!(tint::contrast([bar.R, bar.G, bar.B]) >= 4.5 && bar.A < 255);
    }

    #[test]
    fn with_transparency_off_every_bar_is_solid() {
        let now = Colours { solid: true, ..NOW };
        assert!([&Skin::WINDOWS10, &Skin::WINDOWS81, &Skin::WINDOWS7, &Skin::VISTA].iter().all(|skin| ground(skin, now).A == 255));
    }
}
