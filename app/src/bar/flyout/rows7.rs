//! What Windows 7 has over the network's sign and over the battery's (docs/WINDOWS7.md, section 2): how things are, with a
//! picture; a few rows to choose in; and the way to Windows' own at the foot.
//!
//! All it says is one picture, painted when it says something else: one goes as the other comes. If that takes another
//! height it is another panel that comes in its place.
use super::frame7::{self, BAND, BANDS, BLACK, Foot, GREY, Hover, INSIDE, LINE, WORDS};
use super::*;
use lumbak_compose::{Coat, ball, shaded};
use lumbak_core::quick::{Mode, Tile};
use lumbak_platform::status::{Battery, Network, NetworkKind};

/// The real ones': the network's is about 288 wide, the battery's 248.
const NETWORK: f32 = 288.0;
const POWER: f32 = 262.0;
/// Where words begin, and those beside a picture; where that is, and how big.
const EDGE: f32 = 22.0;
const BESIDE: f32 = 64.0;
const PICTURE: f32 = 32.0;
/// A row of those that choose, and what is over the first and under the last.
const ROW: f32 = 23.0;
const AIR: f32 = 8.0;
/// The box or the ring of a row.
const MARK: f32 = 13.0;
/// Where their links go: Windows' Network and Sharing Center, and its power plans.
pub const SHARING: &str = "shell:::{8E908FC9-BECC-40f6-915B-F4CA0E70D03D}";
pub const PLANS: &str = "powercfg.cpl";

/// What one says: with the same there is nothing to paint.
#[derive(Clone, PartialEq)]
pub(super) enum Says {
    Network { now: Network, switches: Vec<(Tile, bool)> },
    Power { battery: Battery, mode: Option<Mode> },
}

/// What is chosen in a row, and what it says.
struct Choice {
    name: &'static str,
    on: bool,
    /// One of them, and not each by itself.
    one: bool,
    spot: Spot,
}

impl Says {
    pub fn of(panel: Panel, q: &Quick) -> Option<Says> {
        match panel {
            Panel::Network => {
                let switches = [(Tile::Network, q.state.wifi), (Tile::Bluetooth, q.state.bluetooth)];
                Some(Says::Network { now: q.network.clone(), switches: switches.into_iter().filter_map(|(tile, on)| Some((tile, on?))).collect() })
            }
            Panel::Power => Some(Says::Power { battery: q.battery?, mode: q.state.mode }),
            _ => None,
        }
    }

    fn wide(&self) -> f32 {
        if matches!(self, Says::Network { .. }) { NETWORK } else { POWER }
    }

    /// The top of what is under its picture.
    fn head(&self) -> f32 {
        INSIDE + if matches!(self, Says::Network { .. }) { 80.0 } else { 51.0 }
    }

    /// What is over the rows, and them.
    fn choices(&self) -> (&'static str, Vec<Choice>) {
        let say = crate::say::<&'static str>;
        match self {
            Says::Network { switches, .. } => {
                let row = |(tile, on): &(Tile, bool)| Choice { name: if *tile == Tile::Network { "Wi-Fi" } else { "Bluetooth" }, on: *on, one: false, spot: Spot::Tile(*tile) };
                (say("Wireless connections", "Conexiones inalámbricas"), switches.iter().map(row).collect())
            }
            Says::Power { mode, .. } => {
                let row = |to: Mode| Choice { name: super::super::quick::mode(to), on: *mode == Some(to), one: true, spot: Spot::Mode(to) };
                (say("Select a power plan:", "Seleccione un plan de energía:"), if mode.is_some() { Mode::ALL.map(row).into() } else { Vec::new() })
            }
        }
    }

    fn rows(&self) -> f32 {
        match self.choices().1.len() {
            0 => 0.0,
            many => AIR + ROW * (many as f32 + 1.0) + AIR,
        }
    }

    /// How high its band is, and what is in it.
    fn foot(&self) -> (f32, Vec<(&'static str, &'static str)>) {
        let say = crate::say::<&'static str>;
        match self {
            Says::Network { .. } => (BAND, vec![(say("Open Network and Sharing Center", "Abrir el Centro de redes y recursos compartidos"), SHARING)]),
            Says::Power { .. } => (BANDS, vec![(say("Adjust screen brightness", "Ajustar brillo de pantalla"), "ms-settings:display"), (say("More power options", "Más opciones de energía"), PLANS)]),
        }
    }

    pub fn size(&self) -> (f32, f32) {
        (self.wide(), self.head() + self.rows() + self.foot().0 + INSIDE)
    }

    /// Its frame, with a band that high.
    pub fn frame(&self) -> &'static Coat {
        if matches!(self, Says::Network { .. }) { &skin::FRAME } else { &skin::FRAMES }
    }

    /// Row `i` of those that choose, in all of it.
    fn row(&self, i: usize) -> Shape {
        Shape { x: INSIDE + 4.0, y: self.head() + AIR + ROW * (i as f32 + 1.0), w: self.wide() - 2.0 * (INSIDE + 4.0), h: ROW, r: 0.0 }
    }

    /// The two lines beside its picture: what it is about, and how it is.
    fn told(&self) -> (String, String) {
        let say = |english: &str, spanish: &str| crate::say(english, spanish).to_string();
        match self {
            Says::Network { now, .. } if now.kind == NetworkKind::None => (say("Not connected", "Sin conexión"), say("There are no networks connected", "No hay redes conectadas")),
            Says::Network { now, .. } => (now.name.clone(), if now.internet { say("Internet access", "Acceso a Internet") } else { say("No Internet access", "Sin acceso a Internet") }),
            Says::Power { battery, .. } => {
                let how = match (battery.charging, battery.plugged) {
                    (true, _) => say("Plugged in, charging", "Conectado, cargando"),
                    (false, true) => say("Plugged in, not charging", "Conectado, sin cargar"),
                    _ => say("On battery", "Con batería"),
                };
                (format!("{}% {}", battery.percent, crate::say("available", "disponible")), how)
            }
        }
    }

    fn paint(&self, dc: &Context, pens: &Pens, scale: f32) -> Result<()> {
        let px = |v: f32| (v * scale).round();
        let line = |pen: &Text, what: &str, x: f32, middle: f32, room: f32| -> Result<()> { pen.draw(dc, what, px(x), px(middle) - (pen.measure(what)?.1 / 2.0).round(), px(room)) };
        let (wide, head) = (self.wide(), self.head());
        let (top, room) = (head - 41.0, wide - INSIDE - BESIDE - 8.0);
        let at = (px(EDGE), px(top) - px(PICTURE / 2.0));
        let (title, how) = self.told();
        match self {
            Says::Network { now, .. } => {
                if now.kind != NetworkKind::None {
                    line(&pens.word, crate::say("Currently connected to:", "Actualmente conectado a:"), EDGE, INSIDE + 17.0, wide - 2.0 * EDGE)?;
                }
                frame7::network(dc, (at.0, at.1 + px(10.0)), px(PICTURE), now.internet)?;
                let signal = if let NetworkKind::Wifi { bars } = now.kind { Some(bars) } else { None };
                line(&pens.bold, &title, BESIDE, top + 2.0, room - if signal.is_some() { 26.0 } else { 0.0 })?;
                line(&pens.word, &how, BESIDE, top + 18.0, room)?;
                if let Some(good) = signal {
                    frame7::bars(dc, (px(wide - INSIDE - 14.0) - px(18.0), px(top + 1.0)), px(18.0), good)?;
                }
            }
            Says::Power { battery, .. } => {
                frame7::battery(dc, (at.0, px(INSIDE + 25.0) - px(PICTURE / 2.0)), px(PICTURE), battery.percent)?;
                line(&pens.bold, &title, BESIDE, INSIDE + 18.0, room)?;
                line(&pens.word, &how, BESIDE, INSIDE + 34.0, room)?;
            }
        }
        let (over, choices) = self.choices();
        if choices.is_empty() {
            return Ok(());
        }
        fill(dc, Shape { x: px(INSIDE), y: px(head), w: px(wide) - 2.0 * px(INSIDE), h: px(1.0).max(1.0), r: 0.0 }, LINE)?;
        line(&pens.dim, over, EDGE, head + AIR + ROW / 2.0, wide - 2.0 * EDGE)?;
        for (i, choice) in choices.iter().enumerate() {
            let row = self.row(i);
            let middle = row.y + row.h / 2.0;
            let mark = Shape { x: px(EDGE + 6.0), y: px(middle) - (px(MARK) / 2.0).round(), w: px(MARK), h: px(MARK), r: 0.0 };
            if choice.one { ring(dc, mark, choice.on)? } else { tick(dc, mark, &pens.sign, choice.on)? }
            line(&pens.word, choice.name, EDGE + 27.0, middle, wide - EDGE - 40.0)?;
        }
        Ok(())
    }

    fn spots(&self, scale: f32) -> Vec<(Shape, Spot)> {
        let px = |v: f32| (v * scale).round();
        let rows = self.choices().1;
        rows.into_iter().enumerate().map(|(i, choice)| (self.row(i), choice.spot)).map(|(at, spot)| (Shape { x: px(at.x), y: px(at.y), w: px(at.w), h: px(at.h), r: 0.0 }, spot)).collect()
    }
}

const fn ink(rgb: u32) -> Color {
    Color { A: 255, R: (rgb >> 16) as u8, G: (rgb >> 8) as u8, B: rgb as u8 }
}

/// Windows 7's ring for one of several, and the box of what is on or off.
fn ring(dc: &Context, at: Shape, on: bool) -> Result<()> {
    let inner = |by: f32| Shape { x: at.x + by, y: at.y + by, w: at.w - 2.0 * by, h: at.h - 2.0 * by, r: at.w };
    fill(dc, inner(0.0), ink(0x8E8F8F))?;
    fill(dc, inner(1.0), ink(0xF4F4F4))?;
    shaded(dc, inner(2.0), &[(0.0, ink(0xCBCFD5)), (1.0, ink(0xF6F6F6))])?;
    if on { ball(dc, inner((at.w * 0.22).round()), (0.35, 0.3), &[(0.0, ink(0x9FE4FF)), (0.5, ink(0x1E7FC0)), (1.0, ink(0x0C2F55))]) } else { Ok(()) }
}

fn tick(dc: &Context, at: Shape, sign: &Text, on: bool) -> Result<()> {
    let inner = |by: f32| Shape { x: at.x + by, y: at.y + by, w: at.w - 2.0 * by, h: at.h - 2.0 * by, r: 0.0 };
    fill(dc, inner(0.0), ink(0x8E8F8F))?;
    fill(dc, inner(1.0), ink(0xF4F4F4))?;
    shaded(dc, inner(2.0), &[(0.0, ink(0xCBCFD5)), (1.0, ink(0xF6F6F6))])?;
    if !on {
        return Ok(());
    }
    let what = "\u{E73E}";
    let (w, h) = sign.measure(what)?;
    sign.draw(dc, what, at.x + ((at.w - w) / 2.0).round(), at.y + ((at.h - h) / 2.0).round(), f32::MAX)
}

struct Pens {
    word: Text,
    bold: Text,
    dim: Text,
    sign: Text,
}

pub(super) struct Rows {
    scale: f32,
    pens: Pens,
    hover: Hover,
    said: Said<Says>,
    foot: Foot,
    spots: Vec<(Shape, Spot)>,
}

impl Rows {
    fn new(painter: &Painter, scale: f32, says: Says, body: &Rise) -> Result<Rows> {
        let px = |v: f32| (v * scale).round();
        let word = Text::plain(painter, px(WORDS), 400, BLACK)?;
        let pens = Pens { bold: Text::plain(painter, px(WORDS), 600, BLACK)?, dim: word.tinted(GREY), word, sign: Text::plain_glyphs(painter, px(10.0), ink(0x21469B))? };
        let hover = Hover::new(painter, scale, body, false)?;
        let on = Self::painted(painter, scale, &pens, &says, body)?;
        let ((w, h), (band, links)) = (says.size(), says.foot());
        let foot = Foot::new(painter, scale, body, (px(w), px(h)), band, &links)?;
        let mut rows = Rows { scale, pens, hover, said: Said { says, on }, foot, spots: Vec::new() };
        rows.lay();
        Ok(rows)
    }

    fn painted(painter: &Painter, scale: f32, pens: &Pens, says: &Says, body: &Rise) -> Result<Surface> {
        let (w, h) = says.size();
        let on = Surface::new(painter, (w * scale).round() as u32, ((h - says.foot().0 - INSIDE) * scale).round() as u32)?;
        on.paint(|dc| says.paint(dc, pens, scale))?;
        body.hold(on.visual())?;
        Ok(on)
    }

    fn lay(&mut self) {
        self.spots = self.said.says.spots(self.scale);
        self.spots.extend(&self.foot.spots);
    }

    /// It says this now, in the same room. What was there is given back, to be kept until it has gone.
    fn show(&mut self, painter: &Painter, body: &Rise, says: Says) -> Result<Option<Surface>> {
        if self.said.says == says {
            return Ok(None);
        }
        let on = Self::painted(painter, self.scale, &self.pens, &says, body)?;
        let gone = change(&mut self.said, says, on, false)?;
        self.lay();
        Ok(Some(gone))
    }

    pub fn spots(&self) -> &[(Shape, Spot)] {
        &self.spots
    }

    pub fn point(&mut self, on: Option<(Shape, Spot)>) -> Result<()> {
        self.hover.go(on.map(|(at, _)| at), &self.foot)
    }
}

impl Bar {
    /// That panel, the network's or the battery's, says how things are; it opens, if it wasn't.
    pub fn rows7(&mut self, painter: &Painter, panel: Panel, q: &Quick) -> Result<()> {
        let (begun, Some(says)) = (Instant::now(), Says::of(panel, q)) else { return Ok(()) };
        let mut was = self.take_flyout(panel);
        if let Some(Flyout { what: What::Rows(rows), body, .. }) = &mut was
            && rows.said.says.size() == says.size()
        {
            let gone = rows.show(painter, body, says)?;
            gone.into_iter().for_each(|gone| self.bin(gone));
            was.into_iter().for_each(|fly| self.put_flyout(fly));
            return Ok(());
        }
        let (w, h) = says.size();
        let from = if panel == Panel::Network { self.network_sign() } else { self.power_sign() };
        let at = self.over_sign(from, (self.px(w), self.px(h)), self.above());
        let body = self.rise7(painter, at, says.frame())?;
        let rows = Rows::new(painter, self.screen.scale, says, &body)?;
        body.come(0.0)?;
        if let Some(old) = was {
            old.body.go()?;
            self.bin(old);
        }
        self.put_flyout(Flyout { panel, at, whole: at, what: What::Rows(Box::new(rows)), body, under: None });
        self.timed("the sign's panel", begun);
        self.lay()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn network(switches: &[(Tile, bool)]) -> Says {
        Says::Network { now: Network { kind: NetworkKind::Wifi { bars: 3 }, internet: true, name: "Made up".into() }, switches: switches.into() }
    }

    /// Every row that chooses is under its picture and over the band, one under another.
    #[test]
    fn the_rows_are_in_the_sheet() {
        let battery = Battery { percent: 80, charging: false, plugged: false };
        for says in [network(&[]), network(&[(Tile::Bluetooth, true)]), network(&[(Tile::Network, true), (Tile::Bluetooth, false)]), Says::Power { battery, mode: None }, Says::Power { battery, mode: Some(Mode::Balanced) }] {
            let (mut top, foot) = (says.head(), says.size().1 - INSIDE - says.foot().0);
            for (at, _) in says.spots(1.0) {
                assert!(at.y >= top && at.y + at.h <= foot && at.x >= INSIDE && at.x + at.w <= says.size().0 - INSIDE, "{at:?}");
                top = at.y + at.h;
            }
        }
    }
}
