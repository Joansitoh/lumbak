//! The loop: one thread waits for a message, does what it asks for, and looks at what goes by itself. The state of it all is here (`App`),
//! and what is done with it in the files beside, by subject: `heard` says who has each message, and `events` who has what is done on a bar.
use crate::*;

/// What the switcher, the task view and others need of the loop.
macro_rules! room {
    ($app:expr) => {
        switch::Room { engine: &$app.engine, painter: &$app.painter, bars: &mut $app.bars, icons: &mut $app.icons }
    };
}

/// And what is dragged along the bar, or onto it.
macro_rules! hand_room {
    ($app:expr) => {
        hand::Room { engine: &$app.engine, painter: &$app.painter, bars: &mut $app.bars, icons: &mut $app.icons, apps: &mut $app.apps, pins: &mut $app.pins, chosen: &mut $app.chosen, data: $app.keep.as_deref(), trial: $app.args.trial }
    };
}

/// And the big player, free on the screen.
macro_rules! float_room {
    ($app:expr) => {
        float::Room { engine: &$app.engine, painter: &$app.painter, sound: &$app.sound, bars: &mut $app.bars, icons: &mut $app.icons, apps: &mut $app.apps, opened: &mut $app.opened, fake: $app.args.plays().fake, trial: $app.args.trial }
    };
}

/// And the passwords, there too.
macro_rules! pinned_room {
    ($app:expr) => {
        pinned::Room { engine: &$app.engine, painter: &$app.painter, sound: &$app.sound, bars: &mut $app.bars, mind: &mut $app.mind, vaults: &mut *$app.vaults, opened: &mut $app.opened, heard: $app.heard, tuned: &$app.tuned, trial: $app.args.trial }
    };
}

pub mod after;
pub mod apps;
pub mod args;
pub mod bars;
pub mod begin;
pub mod click;
pub mod clock;
pub mod events;
pub mod heard;
pub mod input;
pub mod menu;
pub mod messages;
pub mod mind;
pub mod music;
pub mod notices;
pub mod open;
pub mod options;
pub mod peeks;
pub mod place;
pub mod pointer;
pub mod sheets;
pub mod source;
pub mod start;
pub mod tuned;
pub mod typed;
pub mod wheel;

/// All the loop has. (Dropped in this order, the engine and the painter after all that is painted with them.)
pub struct App {
    /// What is dragged onto the bars from other programs; and the clicks on the tray's icons.
    pub dropped: drops::Drops,
    pub clicks: signs::Clicks,
    pub lumbi: lumbi::Lumbi,
    /// The program's own windows, while they are open: what is new, the film for who comes from the old lumbak, the welcome tour and the
    /// settings.
    pub latest: Option<Latest>,
    pub scene: Option<Scene>,
    pub opener: opener::Opener,
    pub welcome: Option<Welcome>,
    pub sheet: Option<Sheet>,
    pub explorer: Asker,
    pub administrators: admin::Admin,
    /// What the widgets tell of, and the status panel.
    pub loads: load::Loads,
    pub talks: talk::Talks,
    pub devices: devices::Devices,
    pub vault_seen: vault_view::Seen,
    pub vaults: Box<dyn vault_view::Holds>,
    pub mail_seen: mail_view::Seen,
    pub mails: mail::Mail,
    pub ais: ai::Ais,
    pub turned: turned::Turned,
    pub shortcuts: shortcuts::Shortcuts,
    pub cards: cards::Cards,
    /// The apps of the last session, which can be opened again.
    pub again: resume::Again,
    pub bars: Vec<Bar>,
    /// What the pill chooses from.
    pub mind: Mind,
    pub pull: pull::Pull,
    pub charms: switch::charms::Charms,
    pub view: switch::view::TaskView,
    pub switcher: switch::Switcher,
    pub updater: update::Updater,
    pub apps: Apps,
    pub start: Start,
    pub icons: Icons,
    pub sound: Sound,
    pub painter: Painter,
    pub engine: Engine,

    /// The page of the settings last looked at; those a file brought, until the loop makes them the ones there are; and whether what is new
    /// is still to be shown.
    pub tab: usize,
    pub carried: Option<Settings>,
    pub news: bool,
    /// The welcome tour comes by itself in this run.
    pub tour: bool,
    pub opened: Opened,
    /// That was for the box of a card that came by itself.
    pub replying: bool,
    /// The app the menu showing is about, as it was when it was asked for.
    pub about: Option<wins::Button>,
    pub peeks: Peeks,
    /// The button went down out of a menu that was over the Start menu: that click only puts the menu away.
    pub shut: bool,
    /// And out of a notification's box: on another card, that click is to answer there.
    pub unboxed: bool,

    pub chosen: Settings,
    pub pins: State,
    pub proof: proof::Proof,
    /// The tray's icons as shown.
    pub tray_keys: Vec<signs::Known>,
    /// What is read off the loop: the signs of the bar, the notifications, and what is playing.
    pub system: Source,
    pub noted: Source,
    pub playing: Source,
    /// The sound as last heard (for the wheel).
    pub heard: Option<status::Sound>,
    /// What the quick settings show, their reader, and whether their foot offers the ways of leaving.
    pub tuned: Tuned,
    pub tuning: Source,
    pub leaving: bool,
    /// Whether what sounds is being listened to, for the waves.
    pub listening: bool,
    /// Whether Windows' banners were to be off when last looked at (see `hush`).
    pub hushed: Option<bool>,
    /// When Windows' own Start menu was last asked to give back what it has.
    pub rested: Option<Instant>,
    /// Explorer's taskbar, the keys the bar has, and the strips of the second bar.
    pub tray: Option<isize>,
    pub wanting: Wants,
    pub far_was: Vec<Strip>,

    // Timers of the thread, 0 while they don't run.
    pub quit: usize,
    pub minute: usize,
    /// Runs while the monitors are changing.
    pub settling: usize,
    /// That of the bars that wait to go or to come (see `settle`), and when it rings.
    pub hiding: (usize, Option<Instant>),
    pub resting: usize,

    /// What failed is made anew: everything, `afresh`. The bars that went and still have their strip; and when it failed. And how many times
    /// more it is to, in a trial of that.
    pub afresh: bool,
    pub stale: Vec<isize>,
    pub failed: Vec<Instant>,
    pub fails: u32,

    /// How far from the edge the bar floats.
    pub lift: f32,
    /// Where what is chosen, pinned and seen is written down, if anywhere.
    pub keep: Option<PathBuf>,
    pub args: Args,
}

pub fn run() -> Result<()> {
    let Some(args) = Args::read() else { return Ok(()) };
    let mut app = App::begin(args)?;
    let mut m = MSG::default();
    while unsafe { GetMessageW(&mut m, None, 0, 0) }.as_bool() {
        let begun = app.args.timing.then(Instant::now);
        lumbak_core::spring::turn_begins();
        let turned = app.turn(&m);
        lumbak_core::spring::turn_ends();
        if let Some(took) = begun.map(|at| at.elapsed()).filter(|took| took.as_millis() >= 8) {
            eprintln!("a turn of {:.1} ms, for message {:#x}", took.as_secs_f32() * 1000.0, m.message);
        }
        match turned {
            Ok(true) => {}
            Ok(false) => break,
            Err(e) => app.fell(e, m.message)?,
        }
        if app.settling == 0 {
            app.settling = none(&app.bars);
        }
    }
    app.ends();
    Ok(())
}

impl App {
    /// One message. False: that was the last.
    fn turn(&mut self, m: &MSG) -> Result<bool> {
        match self.hears(m)? {
            Left::TheEnd => return Ok(false),
            Left::Nothing => {}
            Left::All => self.window_hears(m)?,
        }
        self.hooked()?;
        self.far_strips();
        if self.opened.is_some() && self.open_on().is_none() {
            self.opened = None;
        }
        Ok(true)
    }

    /// Windows' part of a message, which writes down what is done on a bar; that; and the end of the turn.
    fn window_hears(&mut self, m: &MSG) -> Result<()> {
        // Enter held down to skip the film must never answer the offer too, nor go through the tour that comes after it.
        if m.message == WM_KEYDOWN && m.wParam.0 == 0x0D && m.lParam.0 & (1 << 30) != 0 && (self.scene.as_ref().is_some_and(|s| s.is(m.hwnd)) || self.welcome.as_ref().is_some_and(|w| w.is(m.hwnd))) {
            return Ok(());
        }
        // (What a key types comes as a message of its own, for a panel that has the keyboard.)
        unsafe {
            _ = TranslateMessage(m);
            DispatchMessageW(m);
        }
        for e in EVENTS.take() {
            self.event(e, m)?;
        }
        self.turn_ends()
    }

    /// The program ends: what is written is kept, and all that is Windows' goes back to it.
    fn ends(mut self) {
        self.proof.over();
        // (Ended under the tour, it was closed too.)
        if self.welcome.is_some() {
            welcomed(&mut self.pins, self.keep.as_deref());
        }
        let App { dropped, clicks, lumbi, latest, scene, welcome, sheet, vaults, cards, talks, mut pins, keep, .. } = self;
        drop((dropped, clicks, lumbi, latest, scene, welcome, sheet));
        desk::end();
        lumbi::chat::flush();
        vaults::hears(Sign::ProgramEnds);
        drop(vaults);
        drop(cards); // (Space is everybody's before giving back the taskbar, which may take a while)
        keys::stop();
        talks.end(&mut pins, keep.as_deref());
        give_back();
    }
}

/// What starts the program has it all on the main thread's stack, more than once, and that is 1 MB: whole bars in it, not in a box, and
/// what ships fell as it started.
const _: () = assert!(size_of::<App>() < 64 << 10);
