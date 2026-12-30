//! What is new in this version: a window that comes by itself once, the first time each version runs, and again from the
//! settings. On its first page, one after another, what stands out, each with a small scene made here of plates and paint
//! ([`scene`]) that Lumbi hops along; on the other, all that changed, as in the release's notes: the newest section of
//! `CHANGELOG.md`, which is inside the program. Nothing is asked of the network.
//!
//! For a new version: its section on top of `CHANGELOG.md`, and what stands out of it in [`HOT`] and [`scene`].
//!
//! A nightly has only the other page, with what is "Unreleased" so far: first what the person hasn't been told of in the nightlies before
//! (`State::news_known`), whose new things are said to be in beta, and then the rest. It comes by itself with each that has something more.
use super::tour::{self, Frame, Lookout, Mood};
use super::welcome::{Held, turn};
use super::*;
use lumbak_compose::{Foothold, Puppet, moves};
use lumbak_core::state::State;
use scene::{Ink, Slide};

mod scene;
mod notes;
mod list;
use notes::{Kind, lines, nightly};
pub use notes::{due, edition, told};
use list::{LINE, List};

const RELEASES: &str = "https://github.com/Joansitoh/lumbak/releases";

const SIZE: (f32, f32) = (880.0, 640.0);
const EDGE: f32 = 32.0;
/// The scene's place; and under it what it is about, the names to go to each by, and the buttons.
const STAGE: (f32, f32, f32) = (76.0, 816.0, 322.0);
const WORDS: (f32, f32) = (412.0, 92.0);
const NAMES: (f32, f32) = (514.0, 40.0);
const FOOT: f32 = 72.0;
/// How long each stays before the next comes by itself, ms. All of them once, and it rests.
const STAYS: u32 = 7000;

/// What stands out of this version, in the order it is told.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Hot {
    Lumbi,
    Talk,
    Passwords,
    Vista,
    Player,
    Languages,
}

const HOT: [Hot; 6] = [Hot::Lumbi, Hot::Talk, Hot::Passwords, Hot::Vista, Hot::Player, Hot::Languages];

/// What a button asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask {
    /// This window, from the settings.
    Open,
    /// That of what stands out.
    Hot(usize),
    /// The page with all the changes, or the other.
    All(bool),
    /// That page of the settings.
    Page(usize),
    /// The releases, in the browser.
    Web,
    Leave,
}

impl Hot {
    /// Its sign, its name on the strip, its title and what is told of it.
    fn told(self) -> [&'static str; 4] {
        let say = crate::say::<&'static str>;
        match self {
            Hot::Lumbi => [
                "\u{E99A}", "Lumbi", say("Lumbi does whole jobs on your PC", "Lumbi hace tareas enteras en tu PC"),
                say("Ask in your own words: it opens the app, finds what you need and writes it. Before it sends anything, it shows you the text and who it is for.", "Pídelo con tus palabras: abre la app, busca lo que necesitas y lo escribe. Antes de enviar nada te enseña el texto y para quién es."),
            ],
            Hot::Talk => [
                "\u{E720}", say("Talk", "Hablar"), say("Talk with Lumbi", "Habla con Lumbi"),
                say("Say “Hey Lumbi” and the conversation stays open. It can hear you with your own PC, free and with no account. It answers in writing, and aloud if you like.", "Di «Oye Lumbi» y la conversación queda abierta. Puede oírte con tu propio PC, gratis y sin cuenta. Responde por escrito y, si quieres, en voz alta."),
            ],
            Hot::Passwords => [
                "\u{E72E}", say("Passwords", "Contraseñas"), say("Edit your passwords where you see them", "Edita tus contraseñas donde las ves"),
                say("Change an entry and save it to your Bitwarden, add new ones, and order them with folders and favourites. You can sign in with your company's account too.", "Cambia una entrada y guárdala en tu Bitwarden, añade otras y ordénalas con carpetas y favoritos. También puedes entrar con la cuenta de tu empresa."),
            ],
            Hot::Vista => [
                "\u{E771}", say("Windows Vista", "Windows Vista"), say("The Windows Vista look", "El aspecto de Windows Vista"),
                say("A bar of black glass with its round Start button, a button with its title for each window, and Vista's own Start menu.", "Una barra de cristal negro con su botón de Inicio redondo, un botón con su título para cada ventana y el menú Inicio de Vista."),
            ],
            Hot::Player => [
                "\u{E8D6}", say("Player", "Reproductor"), say("One player for everything that sounds", "Un reproductor para todo lo que suena"),
                say("With several apps playing, turn the wheel over it or click a dot to go to another. Its card takes the light of the cover.", "Con varias apps sonando, gira la rueda encima o pulsa un punto para pasar a otra. Su tarjeta toma la luz de la portada."),
            ],
            Hot::Languages => [
                "\u{E774}", say("Languages", "Idiomas"), say("lumbak speaks seventeen languages", "lumbak habla diecisiete idiomas"),
                say("The fourteen new ones are a first translation: tell us on GitHub what sounds odd to you.", "Los catorce nuevos son una primera traducción: cuéntanos en GitHub lo que te suene raro."),
            ],
        }
    }

    /// Where it is chosen in the settings.
    fn page(self) -> usize {
        let tab = match self {
            Hot::Lumbi | Hot::Talk => Tab::Lumbi,
            Hot::Passwords => Tab::Clock,
            Hot::Vista => Tab::Style,
            Hot::Player => Tab::Content,
            Hot::Languages => Tab::System,
        };
        entries().iter().position(|entry| entry.tab == tab).unwrap_or(0)
    }
}

fn title() -> String {
    if nightly() {
        let build = crate::program::update::VERSION.rsplit('.').next().unwrap_or_default();
        return crate::say(format!("What's new in nightly {build}"), format!("Novedades de la nightly {build}"));
    }
    let version = edition();
    crate::say(format!("What's new in lumbak {version}"), format!("Novedades de lumbak {version}"))
}

/// What there is to click, by its number in `Body::leaves`. The names are the last: they are only on the first page.
const HEAD: usize = 0;
const DONE: usize = 1;
// (2 is the cross.)
const SIDE: usize = 3;
const STRIP: usize = 4;

fn part_at(n: usize, scale: f32, (w, h): (f32, f32)) -> Shape {
    let px = |v: f32| (v * scale).round();
    let at = |x: f32, y: f32, w: f32, h: f32| Shape { x, y, w, h, r: 0.0 };
    let foot = h - px(FOOT);
    match n {
        HEAD => at(px(EDGE), px(14.0), w - px(EDGE + CORNER + TOP.0 + 10.0), px(46.0)),
        DONE => at(w - px(EDGE + 200.0), foot, px(200.0), px(FOOT)),
        SIDE => at(px(EDGE), foot, px(400.0), px(FOOT)),
        STRIP => at(px(EDGE), px(NAMES.0), w - 2.0 * px(EDGE), px(NAMES.1)),
        _ => Shape { x: w - px(CORNER + TOP.0), y: px(CORNER), w: px(TOP.0), h: px(TOP.1), r: px(10.0) },
    }
}

/// `at`: which of what stands out, or none on the page with all the changes.
fn plan<'a>(n: usize, on: usize, all: bool, texts: &'a [Text; 7], scale: f32, size: (f32, f32)) -> Result<Plan<'a>> {
    let say = crate::say::<&'static str>;
    let (mut plan, at) = (Plan::new(texts, scale), part_at(n, scale, size));
    let mid = (at.h / 2.0).round();
    // A pill `wide` px across with its words in the middle.
    let words = |plan: &mut Plan, what: &str, x: f32, wide: f32| -> Result<()> {
        let w = plan.wide(Pen::Face, what)?;
        plan.word(Pen::Face, what, x + ((wide - w) / 2.0).round(), mid, f32::MAX)
    };
    match n {
        HEAD => {
            let names = [(say("Highlights", "Destacado"), false), (say("All changes", "Todos los cambios"), true)];
            let (h, pad) = (plan.px(32.0), plan.px(16.0));
            let wides = [plan.wide(Pen::Face, names[0].0)? + 2.0 * pad, plan.wide(Pen::Face, names[1].0)? + 2.0 * pad];
            // (A nightly has one page.)
            if nightly() {
                return plan.word(Pen::Title, &title(), 0.0, mid, at.w).map(|()| plan);
            }
            let mut x = at.w - wides[0] - wides[1];
            plan.word(Pen::Title, &title(), 0.0, mid, x - pad)?;
            plan.fill(Shape { x, y: mid - h / 2.0, w: at.w - x, h, r: h / 2.0 }, RAISED);
            for ((name, to), wide) in names.into_iter().zip(wides) {
                let place = Shape { x, y: mid - h / 2.0, w: wide, h, r: h / 2.0 };
                if to == all {
                    plan.moving.push(Moving { at: place, opacity: 1.0, knob: false });
                }
                words(&mut plan, name, x, wide)?;
                plan.spots.push((place, Act::Latest(Ask::All(to))));
                x += wide;
            }
        }
        DONE => {
            let (what, h) = (say("Got it", "Entendido"), plan.px(36.0));
            let wide = (plan.wide(Pen::Face, what)? + plan.px(48.0)).max(plan.px(116.0));
            let place = Shape { x: at.w - wide, y: mid - h / 2.0, w: wide, h, r: h / 2.0 };
            plan.moving.push(Moving { at: place, opacity: 1.0, knob: false });
            words(&mut plan, what, place.x, wide)?;
            plan.spots.push((place, Act::Latest(Ask::Leave)));
        }
        SIDE => {
            let (what, ask) = if all { (say("See it on GitHub", "Ver en GitHub"), Ask::Web) } else { (say("See it in Settings", "Ver en Ajustes"), Ask::Page(HOT[on].page())) };
            let (wide, h) = (plan.wide(Pen::Face, what)? + plan.px(40.0), plan.px(36.0));
            let place = Shape { x: 0.0, y: mid - h / 2.0, w: wide, h, r: h / 2.0 };
            plan.fill(place, RAISED);
            words(&mut plan, what, 0.0, wide)?;
            plan.spots.push((place, Act::Latest(ask)));
        }
        STRIP => {
            // (Each as wide as its name asks for, and all of them the whole strip.)
            let (gap, icon, apart) = (plan.px(6.0), plan.px(18.0), plan.px(7.0));
            let own = HOT.iter().map(|hot| Ok(icon + apart + plan.wide(Pen::Face, hot.told()[1])?)).collect::<Result<Vec<f32>>>()?;
            let more = (at.w - gap * (HOT.len() - 1) as f32 - own.iter().sum::<f32>()) / HOT.len() as f32;
            let mut left = 0.0f32;
            for (i, hot) in HOT.into_iter().enumerate() {
                let [sign, name, ..] = hot.told();
                let place = Shape { x: left.round(), y: 0.0, w: (own[i] + more).floor(), h: at.h, r: at.h / 2.0 };
                left += own[i] + more + gap;
                plan.fill(place, RAISED);
                if i == on {
                    plan.moving.push(Moving { at: place, opacity: 1.0, knob: false });
                }
                let x = place.x + (more / 2.0).round();
                let w = plan.wide(Pen::Glyph, sign)?;
                plan.word(Pen::Glyph, sign, x + ((icon - w) / 2.0).round(), mid, f32::MAX)?;
                plan.word(Pen::Face, name, x + icon + apart, mid, f32::MAX)?;
                plan.spots.push((place, Act::Latest(Ask::Hot(i))));
            }
        }
        _ => {
            let sign = "\u{E711}";
            let wide = plan.wide(Pen::Glyph, sign)?;
            plan.word(Pen::Glyph, sign, ((at.w - wide) / 2.0).round(), at.h / 2.0, f32::MAX)?;
            plan.spots.push((Shape { x: 0.0, y: 0.0, ..at }, Act::Latest(Ask::Leave)));
        }
    }
    Ok(plan)
}

/// The first page: a scene, what it is about, and Lumbi, who goes along from one to the next.
struct Stage {
    /// At the scene's corner; it holds the rest.
    back: Surface,
    slide: Slide,
    words: Surface,
    puppet: Option<Puppet>,
}

impl Stage {
    fn new(painter: &Painter, on: usize, scale: f32, ink: &Ink) -> Result<Stage> {
        let back = Surface::new(painter, 1, 1)?;
        back.place((EDGE * scale).round(), (STAGE.0 * scale).round())?;
        let slide = Slide::new(painter, HOT[on], scale, ink)?;
        let words = Self::words(painter, on, scale, ink)?;
        let at = scene::stands(HOT[on], scale);
        // (Painted for the biggest it is.)
        let puppet = tour::character(painter, scene::biggest(scale), at, moves())?;
        let inside = back.visual().Children()?;
        for visual in [slide.ground.visual(), slide.back.visual(), words.visual()] {
            inside.InsertAtTop(visual)?;
        }
        inside.InsertAtTop(puppet.visual())?;
        Ok(Stage { back, slide, words, puppet: Some(puppet) })
    }

    fn words(painter: &Painter, on: usize, scale: f32, ink: &Ink) -> Result<Surface> {
        let px = |v: f32| (v * scale).round();
        let [_, _, title, line] = HOT[on].told();
        let there = Surface::new(painter, px(STAGE.1) as u32, px(WORDS.1) as u32)?;
        there.paint(|dc| {
            ink.big.draw(dc, title, 0.0, 0.0, px(STAGE.1))?;
            ink.line.write(dc, line, (0.0, px(38.0)), px(LINE), 2)
        })?;
        there.place(0.0, px(WORDS.0 - STAGE.0))?;
        Ok(there)
    }

    /// Another of them, from its side; the one there leaves by the other.
    fn turn(&mut self, painter: &Painter, (from, to): (usize, usize), scale: f32, ink: &Ink) -> Result<Vec<Box<dyn Any>>> {
        let way = (44.0 * scale).round() * if to > from { 1.0 } else { -1.0 };
        let (slide, words) = (Slide::new(painter, HOT[to], scale, ink)?, Self::words(painter, to, scale, ink)?);
        let inside = self.back.visual().Children()?;
        let under = self.puppet.as_ref().map(|puppet| puppet.visual());
        for visual in [slide.ground.visual(), slide.back.visual(), words.visual()] {
            match under {
                Some(puppet) => inside.InsertBelow(visual, puppet)?,
                None => inside.InsertAtTop(visual)?,
            }
        }
        let (old, said) = (std::mem::replace(&mut self.slide, slide), std::mem::replace(&mut self.words, words));
        let at = scene::stands(HOT[to], scale);
        if !moves() {
            // (Still, it is another one there.)
            let puppet = tour::character(painter, scene::biggest(scale), at, false)?;
            inside.InsertAtTop(puppet.visual())?;
            self.puppet = Some(puppet);
            return Ok(Vec::new());
        }
        // (The new ground comes through the old one, which is there until it has.)
        self.slide.ground.visual().SetOpacity(0.0)?;
        self.slide.ground.fade(1.0)?;
        old.back.exit(-way, 0.0)?;
        self.words.enter_after(40, way / 2.0, 0.0)?;
        said.exit(-way / 2.0, 0.0)?;
        if let Some(puppet) = &self.puppet {
            puppet.hop(&[at], 0)?;
            Mood::patted(to).say(puppet, Puppet::HOP + 120)?;
        }
        Ok(vec![Box::new(old), Box::new(said)])
    }
}

struct Body {
    /// The monitor's scale, and what all is drawn at: less, on a screen it doesn't fit in.
    on: f32,
    scale: f32,
    size: (f32, f32),
    texts: [Text; 7],
    ink: Ink,
    leaves: Vec<Frame>,
    stage: Option<Stage>,
    list: Option<List>,
}

impl Body {
    fn new(painter: &Painter, window: &Window, on: usize, all: bool) -> Result<Body> {
        let (size, monitor) = (window.fit(SIZE.0, SIZE.1), window.scale());
        let scale = monitor * (size.0 / (SIZE.0 * monitor)).min(size.1 / (SIZE.1 * monitor)).min(1.0);
        let mut body = Body { on: monitor, scale, size, texts: pens(painter, scale, 24.0)?, ink: Ink::new(painter, scale)?, leaves: Vec::new(), stage: None, list: None };
        for n in 0..if all { STRIP } else { STRIP + 1 } {
            let leaf = body.leaf(painter, n, on, all)?;
            window.hold(leaf.back.visual())?;
            body.leaves.push(leaf);
        }
        body.fill(painter, window, on, all)?;
        Ok(body)
    }

    fn leaf(&self, painter: &Painter, n: usize, on: usize, all: bool) -> Result<Frame> {
        let at = part_at(n, self.scale, self.size);
        Frame::new(painter, plan(n, on, all, &self.texts, self.scale, self.size)?, at, &[Shape { x: 0.0, y: 0.0, ..at }])
    }

    /// That page's own, in place of nothing.
    fn fill(&mut self, painter: &Painter, window: &Window, on: usize, all: bool) -> Result<()> {
        if all {
            let list = List::new(painter, self.scale, self.size, &self.ink)?;
            window.hold(list.back.visual())?;
            self.list = Some(list);
        } else {
            let stage = Stage::new(painter, on, self.scale, &self.ink)?;
            window.hold(stage.back.visual())?;
            self.stage = Some(stage);
        }
        Ok(())
    }

    fn under(&self, (x, y): (f32, f32)) -> Option<(usize, usize)> {
        self.leaves.iter().enumerate().find_map(|(n, leaf)| {
            let at = part_at(n, self.scale, self.size);
            leaf.spots.iter().position(|(spot, _)| spot.has(x - at.x, y - at.y)).map(|i| (n, i))
        })
    }

    /// A point of the window from the scene's corner, where Lumbi counts from.
    fn local(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (x - (EDGE * self.scale).round(), y - (STAGE.0 * self.scale).round())
    }

    fn puppet(&self) -> Option<&Puppet> {
        self.stage.as_ref()?.puppet.as_ref()
    }
}

/// The window, while it is open. Dropped, nothing of it is left.
pub struct Latest {
    on: usize,
    all: bool,
    held: Option<Held>,
    pointer: Option<(f32, f32)>,
    /// What the light is on, and whether the keys put it there.
    hot: Option<(usize, usize)>,
    keyed: bool,
    /// What brings the next one by itself (0: it rests), and how many are still to come so.
    timer: usize,
    turns: usize,
    pats: usize,
    lookout: Lookout,
    body: Body,
    gone: Vec<Box<dyn Any>>,
    window: Window,
}

impl Latest {
    /// `open` is the window from now on, in the middle of `monitor` if it wasn't there; and it comes to the front.
    pub fn open(open: &mut Option<Latest>, engine: &Engine, painter: &Painter, monitor: RECT) -> Result<()> {
        if open.is_none() {
            *open = Some(Latest::new(engine, painter, monitor)?);
        }
        open.iter().for_each(|open| front(open.window.hwnd()));
        Ok(())
    }

    /// Not shown yet.
    fn new(engine: &Engine, painter: &Painter, monitor: RECT) -> Result<Latest> {
        let window = Window::new(engine, Some(heard), &title(), monitor, PANE)?;
        // (A nightly has no page with what stands out.)
        let all = nightly();
        let body = Body::new(painter, &window, 0, all)?;
        let timer = if moves() && !all { unsafe { SetTimer(None, 0, STAYS, None) } } else { 0 };
        Ok(Latest { on: 0, all, held: None, pointer: None, hot: None, keyed: false, timer, turns: HOT.len(), pats: 0, lookout: Lookout::default(), body, gone: Vec::new(), window })
    }

    /// It fades away. (To be kept until it has gone.)
    pub fn leave(&mut self) {
        self.rest();
        self.lookout.keep(false);
        self.window.leave();
    }

    pub fn is(&self, h: HWND) -> bool {
        self.window.hwnd() == h
    }

    /// All of it painted anew: another scale, another language, or the painting device was lost.
    pub fn renew(&mut self, painter: &Painter) -> Result<()> {
        unsafe { _ = SetWindowTextW(self.window.hwnd(), &windows::core::HSTRING::from(title())) };
        (self.held, self.hot, self.keyed) = (None, None, false);
        self.gone.clear();
        self.body = Body::new(painter, &self.window, self.on, self.all)?;
        Ok(())
    }

    pub fn tidy(&mut self) {
        self.gone.clear();
    }

    fn bin(&mut self, things: Vec<Box<dyn Any>>) {
        self.gone.extend(things);
        tidy_soon();
    }

    /// From here on it is the person who goes through them.
    fn rest(&mut self) {
        if self.timer != 0 {
            unsafe { _ = KillTimer(None, std::mem::take(&mut self.timer)) };
        }
    }

    pub fn ticks(&self, timer: usize) -> bool {
        self.timer == timer && timer != 0
    }

    /// The next one by itself, but not while somebody points at something or nobody sees it.
    pub fn tick(&mut self, painter: &Painter) -> Result<()> {
        if self.pointer.is_some() || unsafe { IsIconic(self.window.hwnd()) }.as_bool() {
            return Ok(());
        }
        self.turns -= 1;
        if self.turns == 0 {
            self.rest();
        }
        self.go(painter, (self.on + 1) % HOT.len())
    }

    /// Lumbi looks at the pointer wherever it is. Asked at every turn of the loop.
    pub fn watch(&mut self) -> Result<()> {
        let there = moves() && self.body.puppet().is_some() && self.pointer.is_none();
        self.lookout.keep(there && !unsafe { IsIconic(self.window.hwnd()) }.as_bool());
        if let (Some(at), Some(puppet)) = (self.lookout.sees(&self.window), self.body.puppet()) {
            puppet.watch(Some(self.body.local(at)))?;
        }
        Ok(())
    }

    /// The parts with something to click are as they are now.
    fn tell(&mut self, painter: &Painter) -> Result<()> {
        let mut gone = Vec::new();
        let Body { scale, size, texts, leaves, .. } = &mut self.body;
        for (n, leaf) in leaves.iter_mut().enumerate() {
            gone.extend(leaf.tell(painter, plan(n, self.on, self.all, texts, *scale, *size)?, moves())?);
        }
        if !gone.is_empty() {
            self.bin(gone);
        }
        Ok(())
    }

    fn go(&mut self, painter: &Painter, to: usize) -> Result<()> {
        if to == self.on || self.all {
            return Ok(());
        }
        let from = std::mem::replace(&mut self.on, to);
        let Body { stage, scale, ink, .. } = &mut self.body;
        if let Some(stage) = stage {
            let gone = stage.turn(painter, (from, to), *scale, ink)?;
            self.bin(gone);
        }
        self.tell(painter)?;
        self.light()
    }

    /// The other page: it comes from its side, and the one there leaves by the other.
    fn page(&mut self, painter: &Painter, all: bool) -> Result<()> {
        if all == self.all {
            return Ok(());
        }
        self.rest();
        self.all = all;
        let way = (44.0 * self.body.scale).round() * if all { 1.0 } else { -1.0 };
        let mut gone: Vec<Box<dyn Any>> = Vec::new();
        // The names, and the button at the left, which is another.
        for old in self.body.leaves.drain(SIDE..) {
            old.back.exit(-way / 2.0, 0.0)?;
            gone.push(Box::new(old));
        }
        if let Some(old) = self.body.stage.take() {
            old.back.exit(-way, 0.0)?;
            gone.push(Box::new(old));
        }
        if let Some(old) = self.body.list.take() {
            old.back.exit(-way, 0.0)?;
            gone.push(Box::new(old));
        }
        for n in SIDE..if all { STRIP } else { STRIP + 1 } {
            let leaf = self.body.leaf(painter, n, self.on, all)?;
            self.window.hold(leaf.back.visual())?;
            if moves() {
                leaf.back.enter(way / 2.0, 0.0)?;
            }
            self.body.leaves.push(leaf);
        }
        self.body.fill(painter, &self.window, self.on, all)?;
        let back = self.body.list.as_ref().map(|list| &list.back).or(self.body.stage.as_ref().map(|stage| &stage.back));
        if let Some(back) = back.filter(|_| moves()) {
            back.enter(way, 0.0)?;
        }
        self.bin(gone);
        if self.hot.is_some_and(|hot| hot.0 >= SIDE) {
            (self.hot, self.keyed) = (None, false);
        }
        self.tell(painter)?;
        self.light()
    }

    fn light(&mut self) -> Result<()> {
        self.hot = self.hot.filter(|(n, i)| self.body.leaves.get(*n).is_some_and(|leaf| *i < leaf.spots.len()));
        let pressed = self.hot.is_some_and(|hot| self.held == Some(Held::Thing(hot)));
        for (n, leaf) in self.body.leaves.iter_mut().enumerate() {
            let on = self.hot.filter(|hot| hot.0 == n).map(|hot| (leaf.spots[hot.1].0, pressed));
            leaf.light(on, self.body.scale, moves())?;
        }
        Ok(())
    }

    fn point(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        self.pointer = at;
        if moves() && let Some(puppet) = self.body.puppet() {
            puppet.watch(at.map(|at| self.body.local(at)))?;
        }
        (self.hot, self.keyed) = (at.and_then(|at| self.body.under(at)), false);
        self.light()
    }

    /// A click on that, or Enter.
    fn press(&mut self, painter: &Painter, (n, i): (usize, usize)) -> Result<Said> {
        let Some((_, Act::Latest(ask))) = self.body.leaves[n].spots.get(i) else { return Ok(Said::Nothing) };
        match *ask {
            Ask::Hot(to) => {
                self.rest();
                self.go(painter, to)?;
            }
            Ask::All(all) => self.page(painter, all)?,
            Ask::Page(page) => return Ok(Said::Look(page)),
            Ask::Web => return Ok(Said::Page(RELEASES)),
            Ask::Leave => return Ok(Said::Close),
            Ask::Open => {}
        }
        Ok(Said::Nothing)
    }

    /// Something happened in the window. What the loop has to do about it.
    pub fn hear(&mut self, e: &Event, painter: &Painter) -> Result<Said> {
        // (In a trial the clicks are posted: Windows holds no pointer for them.)
        let (h, trial) = (self.window.hwnd(), cfg!(test) || TRIAL.load(Relaxed));
        match *e {
            Event::Move(..) if self.held.is_some() && !trial && unsafe { GetCapture() } != h => self.let_go(painter)?,
            Event::Move(_, x, y) => {
                if let Some(Held::Window(from_x, from_y)) = self.held {
                    let at = self.window.at();
                    self.window.put(at.left + (x - from_x) as i32, at.top + (y - from_y) as i32);
                } else {
                    self.point(Some((x, y)))?;
                }
            }
            Event::Out(_) if !trial => self.point(None)?,
            Event::Press(_, x, y) => {
                self.point(Some((x, y)))?;
                let (a, b) = self.body.local((x, y));
                if moves() && self.hot.is_none() && tour::near(scene::stands(HOT[self.on], self.body.scale), a, b) && let Some(puppet) = self.body.puppet() {
                    Mood::patted(self.pats).say(puppet, 0)?;
                    self.pats += 1;
                }
                self.held = Some(self.hot.map_or(Held::Window(x, y), Held::Thing));
                if !trial {
                    unsafe { SetCapture(h) };
                }
                self.light()?;
            }
            Event::Click(_, x, y) => {
                let held = self.held;
                if !trial {
                    unsafe { _ = ReleaseCapture() };
                }
                self.let_go(painter)?;
                self.point(Some((x, y)))?;
                if let (Some(Held::Thing(down)), Some(up)) = (held, self.hot)
                    && down == up
                {
                    return self.press(painter, up);
                }
            }
            Event::Wheel(.., notches) => self.roll(painter, -notches * 96.0)?,
            Event::Key(_, ESC | CLOSE) => return Ok(Said::Close),
            Event::Key(_, code) => return self.key(painter, code),
            Event::Display(_) if self.held.is_none() && self.window.scale() != self.body.on => self.renew(painter)?,
            _ => {}
        }
        Ok(Said::Nothing)
    }

    /// The list goes that far down, at 100 %.
    fn roll(&mut self, painter: &Painter, by: f32) -> Result<()> {
        let Body { list, ink, scale, .. } = &mut self.body;
        list.as_mut().map_or(Ok(()), |list| list.go(painter, ink, list.roll.to() + by * *scale))
    }

    fn key(&mut self, painter: &Painter, code: usize) -> Result<Said> {
        let lit = self.hot.filter(|_| self.keyed);
        let page = STAGE.2 + 90.0;
        match code {
            // (With nothing lit, Enter is the lit button.)
            0x0D | 0x20 if lit.is_some() => return lit.map_or(Ok(Said::Nothing), |hot| self.press(painter, hot)),
            0x0D => return Ok(Said::Close),
            0x25 | 0x27 if !self.all => {
                self.rest();
                self.go(painter, (self.on + if code == 0x27 { 1 } else { HOT.len() - 1 }) % HOT.len())?;
            }
            0x21 | 0x22 | 0x26 | 0x28 | 0x23 | 0x24 if self.all => {
                self.roll(painter, match code { 0x21 => -page, 0x22 => page, 0x26 => -96.0, 0x28 => 96.0, 0x24 => -1e6, _ => 1e6 })?;
            }
            0x09 | 0x25..=0x28 => {
                let back = matches!(code, 0x25 | 0x26) || code == 0x09 && shifted();
                (self.hot, self.keyed) = (Some(turn(&self.body.leaves, lit, back)), true);
                self.light()?;
            }
            _ => {}
        }
        Ok(Said::Nothing)
    }

    /// The button came up, or the pointer is somebody else's.
    fn let_go(&mut self, painter: &Painter) -> Result<()> {
        // (Carried to a monitor of another scale, it takes its size there only now.)
        if matches!(self.held.take(), Some(Held::Window(..))) && self.window.scale() != self.body.on {
            return self.renew(painter);
        }
        self.light()
    }
}

impl Drop for Latest {
    fn drop(&mut self) {
        self.rest();
    }
}

#[cfg(test)]
mod tests;
