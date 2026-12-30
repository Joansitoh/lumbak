//! Which of the trials this run is, and what each needs at the start. (`--fake-…`: only in the builds for trying the program, `cfg(trials)`.)
//!
//!   --fake-notes            a trial of the pill's panel: it opens by itself and shows made-up notifications
//!                           and songs that come and go, never the user's (see `pretend`)
//!   --fake-songs [panel]    made-up songs on the pill, with pictures and waves of a made-up sound, and then on the card of its
//!                           panel, which opens by itself (some 67 s; with `panel` only that, 35 s): nothing of the user's
//!                           music is read or listened to, and no button reaches it (see `songs`)
//!   --fake-player           three made-up sources on the card of the pill's panel, which goes from one to another by itself; and the big player with
//!                           made-up songs: it opens by clicks posted to itself, goes through what it can show and goes back (some 24 s; see `fake_player`). No player, no sound and no server is asked anything
//!   --fake-float            the big player with a made-up song leaves its bar by itself, is dragged about, shows its lyrics and goes back (some
//!                           13 s; see `fake_float`). As `--fake-player`, nothing real is asked anything
//!   --fake-panels [times]   (0: from one to the next with no rest, until the trial ends) with `--trial`: each panel of the first bar and the Start menu open and shut, calmly and then fast, and when each
//!                           did is said, for measuring (some 27 s a time; see `hand::pace`). No song and no notification is read
//!   --fake-quick            the same of the quick settings: a made-up PC, its tiles on and off, their lists and pages, and
//!                           the options that move them, one after another. Nothing in the panel reaches Windows (some
//!                           57 s; with `--settings 3` the page of its options follows it; see `quick::pretend`)
//!   --fake-load             the same of the load's pill: made-up numbers, and all it can show, one after another. It
//!                           opens and shuts its panel by clicks posted to itself, and at the end the widget is turned off and on
//!                           (some 62 s; with `--settings 4` its page follows it, its card unfolded; see `load::pretend`)
//!   --fake-ai               the same of the AI widget: made-up plans of many providers (some 57 s; with `--settings 9` the accounts' page follows it; see
//!                           `ai::pretend`). No sign-in is read and nobody is asked, as in any trial
//!   --fake-mail             the same of the mailboxes: made-up ones are read, added and taken away, how many messages there are is said on
//!                           stderr, the first bar shows them and opens two, and new ones tell of themselves (some 60 s). In any trial no real mailbox is read, nor its password
//!   --fake-vault [open|locked|many|company]  a trial of the passwords' subview: made-up managers, none yet, one open, one locked, two, or none and all through a
//!                           company's page, which take a moment to answer all that is asked of them (what is to be written is in
//!                           `fake_vault`). In any trial no real vault is opened, no browser either, and nothing is copied
//!   --fake-devices          the same of the peripherals' widget: made-up devices whose batteries change, its panel opened and shut (some
//!                           18 s, and it ends by itself; with `--settings 4` its page follows it; see `devices::pretend`). In any
//!                           trial no real device is asked
//!   --fake-lumbi            Lumbi tries commands on a made-up PC for 25 s. Needs --data.
//!   --fake-lumbi-job        the same of a whole job of a made-up AI, with its plan, its steps, what it asks, and the list of chats. Nothing is
//!                           opened, clicked, typed nor sent (25 s). Needs --data.
//!   --fake-lumbi-alive      the same of how Lumbi is seen: its eyes on a made-up pointer, asleep, hearing a made-up voice, and its
//!                           own pointer over made-up places. Nothing is heard, clicked nor typed (25 s). Needs --data.
//!   --fake-lumbi-live       the same of a conversation by voice: what is said, answered and asked for is made up, with no microphone,
//!                           no sound and no network (25 s). Needs --data.
//!   --fake-talk             the same of the calls' widget: a made-up somebody calls and is answered, the call's keys are pressed, two
//!                           more call, and its pill is clicked (some 15 s, and it ends by itself; see `talk::pretend`). In any
//!                           trial no real call is looked at, and nothing is muted nor answered
//!   --fake-switch           a trial of the window switcher, in the style the settings have (pictures, with none):
//!                           made-up keys move it over the real windows, and none is brought (see `fake_switch::pretend`)
//!   --fake-switch-options   the same with one of its options after another, over windows it makes itself (see
//!                           `fake_switch::options`)
//!   --fake-switch-docked    the same with it docked to the bar, in each of its kinds (some 21 s)
//!   --fake-switch-pace      the same in the style the settings have, to be measured (some 9 s); with --fake-switch, over the real windows
//!   --fake-note-pace        a made-up notification comes and goes, to be measured (some 12 s)
//!   --fake-switch-carousel  the same as the carousel: on and back, Tab held down over many windows, typing, out of the bar (some 15 s)
//!   --fake-task-view        a trial of our task view, whatever `win_tab` says: over twelve windows it makes itself it opens, moves, searches, has
//!                           one close, turns round halfway and chooses one, and when each was is said (some 15 s, and it ends by itself; see
//!                           `fake_task_view`). No real key is pressed, and no other window is shown nor touched
//!   --fake-charms           a trial of the charms (Win+C), whatever `charms` says: they come, a made-up pointer goes over them, and they go (some 8 s)
//!   --fake-tray             a trial of the tray's icons and their drawer: made-up ones, dragged in and out by themselves.
//!                           A click on one is only said, and nothing is written down (see `signs::pretend`)
//!   --fake-start            a trial of the Start menu: it opens by itself, looks through this PC's real apps and has
//!                           things typed in it, of the kind the settings have (`start_menu`: with `--fake-notes`, what the
//!                           pill's panel says is made up too). First, a right click on a pin, on an app and on something found, an entry
//!                           of its menu, and an Enter as administrator (see `bar::start_pretend`). Nothing is started: it is said; and a
//!                           pin is only kept in a `--data` folder (see `pretend_start`)
//!   --fake-start-options    the same menu with each of its options changed after another, with made-up apps as the most used:
//!                           the settings of the folder say of which kind (see `bar::start_steps`)
//!   --fake-blocks           a trial of the Start menu's blocks, in the menu the settings have (its own or the pill's): it opens by itself
//!                           with made-up pins, song, notifications, sounds and numbers, and its pencil is used: a ready-made
//!                           arrangement, blocks added, dragged, sized and taken out, undone, something typed, a timer and something
//!                           to do in their blocks, and as it comes again (some 59 s; see `blocks::pretend`). What is arranged is only written in a `--data` folder.
//!                           With `--wide`, only how wide the menu is: its right side is dragged out and in, a block is added there, undone,
//!                           and something typed; it ends by itself (some 28 s)
//!   --fake-arrange          a trial of putting the bar in order: apps and pills are dragged by themselves (see `hand::pretend`)
//!   --fake-drop             a trial of what is dragged onto the bar from another program: a document held over the app of a window
//!                           made here, which comes; and a made-up program held over the bar, that goes, comes again and is let go, and once
//!                           more at another place. It needs a `--data` folder, where that program (an empty file) and the pins are, and
//!                           it ends by itself (some 14 s; see `drops::pretend`)
//!   --fake-folders          a trial of the folders among the apps: made with made-up pins, opened, their apps' previews walked over
//!                           (with windows it makes itself), one named, given a sign and undone, by messages to the bar's own
//!                           window (see `folders::pretend`)
//!   --fake-flat             a trial of a flat look, when the settings have one (windows10, windows81, windows7, windowsvista): the pointer goes over all of the bar and opens
//!                           what comes out of it (see `bar::flat::pretend`)
//!   --fake-dock             a trial of macOS' look, when the settings have it: the pointer goes along the Dock and out of it (see `bar::pretend_dock`)
//!   --fake-flyouts          the same of what comes out of its right end: made-up sound, outputs and notifications, and
//!                           nothing done there reaches Windows (see `bar::flyout::pretend`). Windows 7's has the network's
//!                           and the battery's too. With the islands, the pill's panel
//!                           opens, for the buttons and the boxes to answer in of made-up notifications
//!   --fake-icons            a trial of the user's own icons: made-up pictures for some apps, one by one and as a pack, put on
//!                           and taken off; then the look of them all, and one's own, step by step (some 36 s). It needs a `--data`
//!                           folder, where it draws them. With `--settings 2` their page is open meanwhile, in a higher window,
//!                           with the first app chosen, and a made-up hand picks a colour there (see `bar::own_icons::pretend`)
//!   --fake-accent           a trial of the accent: it goes by itself through lumbak's own, Windows', two ready ones and one picked
//!                           by hand, and to a light one, with the status pill's panel open in between (made up, as `--fake-quick`'s).
//!                           Nothing is written down (some 17 s; with `--settings 1` its row follows it; see `accent::pretend`)
//!   --fake-update <folder>  the way of an update with nothing real: the feed, the file and the key are read from that folder
//!                           and verified, what would be put in place is said, and it ends (see `update::rehearse`)
//!   --fake-new-version      a trial of all that is told of a new version, made up: looking, its file coming, ready, being put in
//!                           place, what can go wrong, in the settings (which open on their page) and in the quick settings. Nothing
//!                           is asked of the network, and it ends by itself (some 24 s; see `update::pretend`)
//!   --fake-windows          a trial of what the bar does with an app's windows: it makes some of its own, clicks on
//!                           them and drags their pictures about, and touches no other (see `fake_windows`)
//!   --fake-monitors         a trial of each bar with only the windows of its monitor (`apps_by_monitor`): windows of its own
//!                           go from one to another, are minimised and pinned. With one monitor, half of them are said to be on
//!                           a second made-up one; what each bar shows is said at each step (see `fake_windows::monitors`)
//!   --fake-own              a trial of the settings' Performance page: it opens there, with three hours of made-up points and
//!                           made-up numbers that move (see `own`)
//!   --fake-overflow         a trial of a bar wider than its monitor: made-up apps, widgets and song, more and more of them; it
//!                           compresses, then scrolls by the wheel to both ends (36 s; see `overflow`). In a flat
//!                           look, its rows and their arrows (18 s)
//!   --fake-side             a trial of a bar at a side of the screen, in the look and at the edge the settings have: the same made-up
//!                           bar, all that opens from it and then more apps than fit, by clicks posted to itself (49 s; in
//!                           Windows 10's look, 41; see `overflow`)
//!   --fake-welcome          a trial of the welcome tour: it opens and goes through its steps by itself, choosing on the way (some 39 s; see
//!                           `bar::sheet::welcome`). It needs a `--data` folder, where what it chooses is written
//!   --fake-news             a trial of the window with what is new in this version, which comes by itself once after an update (see
//!                           `bar::sheet::latest`)
//!   --fake-moved            a trial of what somebody who comes from the old lumbak sees first: a made-up old bar becomes the new one, and it
//!                           asks whether to bring the old settings; it chooses to by itself, a made-up old lumbak's are brought and the bar changes, the
//!                           tour comes, and then the film again as from the settings. Each step on stderr with its time (see
//!                           `bar::sheet::moved`); some 17 s, and it ends by itself. It needs a `--data` folder, best an empty one: there
//!                           is that old lumbak written, in `made-up old lumbak`, or read if there is one; how much of it would be deleted is only said
//!   --fake-calls            a trial of what apps say on their buttons: made-up ones get badges of every kind, get on with something,
//!                           stop and fail, and ask for the user, in the look the settings have (some 20 s, and it ends by itself; see
//!                           `fake_calls`). No program is heard and Explorer isn't asked
//!   --fake-previews         a trial of what a window can be asked from its card among the previews: windows of its own, one with
//!                           buttons its program put and one with a made-up sound; mutes it, slides its volume, uses its player, presses Space over a card and closes them (see `fake_windows::previews`)
//!   --fake-pill             a trial of what the main pill tells of: a made-up song, an app's volume, notifications on their card, an answer that
//!                           writes itself, a code and a call (some 18 s, and it ends by itself; see `fake_pill`). Nothing of the user's is read, and nothing reaches Windows
//!   --fake-resume           a trial of the main pill asking whether to open the apps of the last session: made-up ones, with a notification over the
//!                           question, Yes, and No (some 12 s, and it ends by itself; see `resume`). Nothing is opened, moved nor kept
//!   --fake-admin            a trial of working with administrators' windows: the main pill offers it, Yes and No, and its switch in the settings goes
//!                           through all it can say (some 12 s, and it ends by itself; see `admin`). Windows is asked nothing, and nothing is put anywhere
//!   --fake-messages         a trial of the notifications out of the main pill: made-up ones come and go in a pill of their own, which opens, and
//!                           then with the clock, whose mark counts them (some 15 s, and it ends by itself; see `fake_messages`)
//!   --fake-stacks           a trial of the notifications of one app together, of their menu and of the key that quiets them: made-up ones, in a pill of
//!                           their own, with the clock, in the main pill's panel and on their card, by clicks posted to the bar (some 50 s, and it
//!                           ends by itself; see `fake_stacks`). Nothing is turned off nor opened, and Windows hears of nothing
//!   --fake-fullscreen-notice  a trial of the notifications over a full-screen app, made up both: the card alone, the bar that comes under it with the
//!                           pointer, one that goes by itself, two, a call, and an app that takes the screen from under a card (some 33 s, and it ends
//!                           by itself; see `fake_full`). No real app, pointer nor notification has a part in it
//!   --fake-joined           a trial of the clock in the status pill: it goes in, the panel opens with the month under made-up quick settings, which
//!                           folds and turns, and it comes out again; then in and out once more, and twice fast (some 21 s, and it ends by
//!                           itself; see `fake_joined`). With `--slow <times>` the two pills join and part so many times slower
use super::{calls, float, full, messages, notes, pill, player, stacks, switch};
use crate::*;

/// What is made up in this run. In what ships it is always [`Plays::NONE`], a constant: `Args::plays`.
#[derive(Clone, Copy)]
pub struct Plays {
    /// Lumbi: any of its trials, and which.
    pub demo: bool,
    pub alive: bool,
    pub job: bool,
    pub converses: bool,
    pub songs: bool,
    pub previews: bool,
    pub player: bool,
    pub flyouts: bool,
    pub messages: bool,
    pub stacks: bool,
    /// The main pill tells of made-up things.
    pub pill: bool,
    pub resume: bool,
    pub admin: bool,
    pub update: bool,
    /// The notifications and the songs are made up, any of those.
    pub fake: bool,
    pub accents: bool,
    pub blocks: bool,
    pub joined: bool,
    /// And so are the quick settings and the signs.
    pub made_up: bool,
    pub side: bool,
    pub too_wide: bool,
    /// The Start menu is played.
    pub start: bool,
    /// Nothing is read, for measuring.
    pub panels: bool,
}

impl Plays {
    pub const NONE: Plays = Plays { demo: false, alive: false, job: false, converses: false, songs: false, previews: false, player: false, flyouts: false, messages: false, stacks: false, pill: false, resume: false, admin: false, update: false, fake: false, accents: false, blocks: false, joined: false, made_up: false, side: false, too_wide: false, start: false, panels: false };

    pub fn of(args: &Args) -> Plays {
        let is = |flag| args.fake(flag);
        let (alive, job, converses) = (is("--fake-lumbi-alive"), is("--fake-lumbi-job"), is("--fake-lumbi-live"));
        let (songs, flyouts, player) = (is("--fake-songs"), is("--fake-flyouts"), is("--fake-player") || is("--fake-float"));
        let (messages, stacks, resume, admin, update) = (is("--fake-messages"), is("--fake-stacks"), is("--fake-resume"), is("--fake-admin"), is("--fake-new-version"));
        let pill = is("--fake-pill") || is("--fake-note-pace") || messages || stacks || is("--fake-fullscreen-notice");
        let (accents, blocks, joined, side) = (is("--fake-accent"), is("--fake-blocks"), is("--fake-joined"), is("--fake-side"));
        Plays {
            demo: is("--fake-lumbi") || alive || job || converses,
            fake: is("--fake-notes") || songs || flyouts || player || pill || resume || admin,
            made_up: joined || is("--fake-quick") || flyouts || accents || side || blocks || update,
            too_wide: side || is("--fake-overflow"),
            start: is("--fake-start") || is("--fake-start-options") || blocks,
            previews: is("--fake-previews"),
            panels: is("--fake-panels"),
            alive, job, converses, songs, player, flyouts, messages, stacks, pill, resume, admin, update, accents, blocks, joined, side,
        }
    }

    /// Who is asked for the signs of the bar and the quick settings in place of Windows, if anybody is: here nobody.
    #[inline(always)]
    pub fn status(self) -> Option<fn()> {
        self.made_up.then_some(nobody)
    }

    /// And for the notifications.
    #[inline(always)]
    pub fn notes(self, args: &Args) -> Option<fn()> {
        if self.songs || self.flyouts || self.side || self.blocks || self.player || self.panels {
            Some(nobody)
        } else if self.messages {
            Some(messages::begin)
        } else if self.stacks {
            Some(stacks::begin)
        } else if args.fake("--fake-fullscreen-notice") {
            Some(full::begin)
        } else if args.fake("--fake-note-pace") {
            Some(pill::pace)
        } else if self.pill {
            Some(pill::begin)
        } else if self.resume {
            Some(resume::pretend)
        } else if self.admin {
            Some(admin::pretend)
        } else {
            self.fake.then_some(notes::pretend)
        }
    }

    /// And for what is playing.
    #[inline(always)]
    pub fn media(self, args: &Args) -> Option<fn()> {
        if self.songs {
            Some(songs::pretend)
        } else if args.fake("--fake-float") {
            Some(float::pretend)
        } else if self.player {
            Some(player::pretend)
        } else {
            (self.fake || self.previews || self.too_wide || self.blocks || self.panels).then_some(nobody)
        }
    }

    /// What the waves are of.
    pub fn waves(self) -> levels::Source {
        if self.songs || self.previews || self.too_wide || self.pill { levels::Source::MadeUp } else { levels::Source::Sound }
    }

    /// The page the settings open on, if this is a trial of one.
    #[inline(always)]
    pub fn page(self, args: &Args) -> Option<usize> {
        if args.fake("--fake-own") { Some(Sheet::PAGES - 1) } else { (args.fake("--fake-languages") || self.admin || self.update).then_some(Sheet::SYSTEM) }
    }
}

fn nobody() {}

/// The pins a trial needs. (On a folder with none, some that every Windows has: in the menu, or on the bar.)
pub fn pins(args: &Args, pins: &mut State) {
    if (args.fake("--fake-arrange") || args.fake("--fake-drop") || args.fake("--fake-icons") || args.fake("--fake-monitors")) && pins.pins.is_empty() {
        pins.pins = made_up_pins();
    }
    if args.plays().start && pins.start_pins().is_empty() {
        pins.start = Some(made_up_pins());
    }
    if args.fake("--fake-folders") {
        *pins = State { pins: made_up_pins(), ..State::default() };
    }
}

/// And the options.
pub fn settings(args: &Args, chosen: &mut Settings) {
    if args.plays().too_wide {
        overflow::begin(chosen, args.plays().side);
    }
    if args.fake("--fake-calls") {
        calls::begin();
    }
    if (args.fake("--fake-switch") || run_of(args).is_some()) && chosen.alt_tab == settings::AltTab::Windows {
        chosen.alt_tab = settings::AltTab::Pictures;
    }
}

/// And what there is to do.
pub fn to_do(args: &Args, mind: &mut Mind) {
    if args.plays().blocks {
        mind.todo = Todo::default();
        blocks::THINGS.iter().for_each(|text| _ = mind.todo.add(text));
    }
}

/// Which of the switcher's own trials.
fn run_of(args: &Args) -> Option<switch::Run> {
    let runs = [("--fake-switch-docked", switch::Run::Docked), ("--fake-switch-carousel", switch::Run::Carousel), ("--fake-switch-pace", switch::Run::Pace), ("--fake-switch-options", switch::Run::Options)];
    runs.into_iter().find(|(flag, _)| args.fake(flag)).map(|(_, run)| run)
}

/// Pins that every Windows has, for a trial on a folder with none.
pub fn made_up_pins() -> Vec<String> {
    let some = ["Microsoft.Windows.Explorer", "MSEdge", "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Microsoft.Paint_8wekyb3d8bbwe!App", "Microsoft.WindowsStore_8wekyb3d8bbwe!App", "windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel"];
    some.map(|id| format!("shell:AppsFolder\\{id}")).to_vec()
}

impl App {
    /// Each trial begins, with the bars there.
    pub fn plays(&mut self) -> Result<()> {
        self.plays_sheet()?;
        if let (true, Some(bar)) = (self.args.plays().fake && !self.args.plays().songs && !self.args.plays().start && !self.args.plays().pill && !self.args.plays().resume && !self.args.plays().admin, self.bars.first_mut().filter(|bar| !self.args.plays().flyouts || !bar.flat())) {
            home(bar, &self.engine, &self.painter, &mut self.start, &self.pins, &mut self.mind, &mut self.icons)?;
        }
        if self.args.plays().joined {
            trial::joined::begin();
        }
        if let (true, Some(bar)) = (self.args.plays().flyouts, self.bars.first()) {
            bar::flyout::pretend(bar.screen.input(), || post(WM_PLACES), bar.flat(), bar.aero());
        }
        if let (true, Some(bar)) = (self.args.plays().made_up && !self.args.plays().flyouts && !self.args.plays().accents && !self.args.plays().side && !self.args.plays().blocks && !self.args.plays().joined && !self.args.plays().update, self.bars.first_mut()) {
            quick::play(0, quick::Stage { bar, tuned: &mut self.tuned, leaving: &mut self.leaving, chosen: &mut self.chosen })?;
            tune_one(bar, &self.painter, self.heard, &self.tuned, self.leaving)?;
            bar.open(Some(Panel::Quick))?;
            self.opened = Some((bar.screen.input(), in_front())); // (as a click would: a click on its foot puts it away)
            quick::pretend();
        }
        let (fake_switch, fake_run) = (self.args.fake("--fake-switch"), run_of(&self.args));
        if fake_switch {
            trial::switch::pretend(Takes::new(&self.chosen), switch_asked, self.args.has("--fake-switch-pace"));
        }
        if let Some(run) = fake_run.filter(|_| !fake_switch) {
            trial::switch::options(self.chosen.clone(), self.bars.iter().map(|b| b.screen.rect).collect(), run, switch_asked);
        }
        if self.args.fake("--fake-task-view") && self.args.trial && !self.bars.is_empty() {
            trial::task_view::begin(self.bars.iter().map(|b| (b.screen.input().0 as isize, b.screen.rect)).collect());
        }
        if let (true, Some(bar)) = (self.args.fake("--fake-charms") && self.args.trial, self.bars.first()) {
            trial::task_view::charms(bar.screen.input().0 as isize, bar.screen.rect);
        }
        if let (true, Some(bar)) = (self.args.fake("--fake-windows"), self.bars.first()) {
            trial::windows::play(bar.screen.input());
        }
        if let (true, Some(bar)) = (self.args.plays().previews, self.bars.first()) {
            trial::windows::previews(bar.screen.input());
        }
        if let (true, Some(bar)) = (self.args.fake("--fake-monitors"), self.bars.first()) {
            trial::windows::monitors(bar.screen.input());
        }
        if self.args.plays().start && !self.bars.is_empty() {
            let i = bar::with_apps(&self.bars, |_| true);
            if !own_start(&self.chosen) {
                eprintln!("Start is Windows' own: there is nothing of ours to play");
            } else if self.start_asked(i)? {
                self.start_menu(i)?;
                // (Windows 10's has a play of its own, after what both have.)
                let bar = self.bars[i].screen.input().0 as isize;
                let first = move || bar::start_pretend(HWND(bar as _), [|| post(WM_PLACES), || post(WM_START_RAISE)]);
                if self.args.plays().blocks {
                    blocks::pretend(self.bars[i].screen.input(), self.bars[i].screen.scale, self.args.has("--wide"));
                } else if !self.bars[i].flat() && self.args.fake("--fake-start-options") {
                    trial::start::pretend_start_options(self.chosen.start_menu);
                } else if !self.bars[i].pretend_ten(first) {
                    trial::start::pretend_start(self.bars[i].screen.input(), self.bars[i].start_in_pill(), first);
                }
            }
        }
        if let (true, Some(bar)) = (self.args.fake("--fake-arrange"), self.bars.first()) {
            hand::pretend(bar.screen.input());
        }
        if let (true, Some(bar)) = (self.args.fake("--fake-drop"), self.bars.first()) {
            drops::pretend(&bar.screen, self.args.has("--data").then(|| self.args.data.clone()));
        }
        if let (true, true, Some(bar)) = (self.args.fake("--fake-panels"), self.args.trial, self.bars.first()) {
            hand::pace(bar.screen.input(), self.args.faked("--fake-panels").and_then(|n| n.parse().ok()).unwrap_or(1));
        }
        if self.args.plays().update {
            update::pretend();
        }
        if self.args.fake("--fake-languages") {
            Sheet::pretend_languages();
        }
        if self.args.plays().accents {
            accent::pretend();
        }
        if self.args.fake("--fake-icons") {
            bar::own_icons::pretend(self.pins.pins.clone());
        }
        match self.bars.first() {
            Some(bar) if self.args.fake("--fake-folders") => folders::pretend(bar.screen.input()),
            _ => {}
        }
        if let (true, Some(bar)) = (self.args.fake("--fake-tray"), self.bars.first()) {
            signs::pretend(bar.screen.input());
        }
        if let (true, Some(bar)) = (self.args.fake("--fake-flat"), self.bars.first().filter(|bar| bar.flat())) {
            bar::flat::pretend(bar.screen.input(), bar.screen.edge, || post(WM_PLACES));
        }
        if let (true, Some(bar)) = (self.args.fake("--fake-dock"), self.bars.iter().find(|bar| bar.is_dock())) {
            bar::pretend_dock(bar);
        }
        Ok(())
    }

    /// Those of a page of the settings, which is open.
    fn plays_sheet(&mut self) -> Result<()> {
        let Some(open) = &mut self.sheet else { return Ok(()) };
        let tab = self.tab;
        if let (true, Some(first)) = (self.args.fake("--fake-icons") && tab == Sheet::ICONS, self.pins.pins.first()) {
            open.pick(&self.painter, &self.chosen, first)?;
        }
        if self.args.fake("--fake-quick") && tab == Sheet::CLOCK {
            open.quick(&self.painter, &self.chosen)?;
        }
        let played = [("--fake-load", Widget::Load), ("--fake-ai", Widget::Ai), ("--fake-devices", Widget::Devices), ("--fake-talk", Widget::Talk)];
        if let Some((_, widget)) = played.into_iter().find(|(flag, _)| self.args.fake(flag) && tab == Sheet::WIDGETS) {
            open.widget(&self.painter, &self.chosen, widget)?;
        }
        Ok(())
    }
}
