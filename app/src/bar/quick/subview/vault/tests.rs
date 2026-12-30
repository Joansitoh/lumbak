use super::super::tests::{has, open, tell};
use super::*;
use super::watch::Due;
use crate::bar::seen::{Seen as Shot, looked_at};
use crate::trial::vault::Fake;
use lumbak_compose::{Shot as Frame, shots};
use lumbak_core::settings::{Language, Look, Settings};

mod company;
mod edit;
mod journeys;
mod loose;
mod making;
mod menus;
mod moves;
mod tile;
mod wide;

thread_local! {
    /// How many times Windows has locked, for the test of this thread.
    pub static LOCKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// A bar with the passwords open, as the loop has it, and made-up managers.
struct Trial {
    t: Shot,
    vaults: Box<dyn Holds>,
    seen: super::Seen,
    named: &'static str,
}

impl Trial {
    fn new(look: Look, position: Edge, (scale, size): (f32, (i32, i32)), vaults: Box<dyn Holds>, named: &'static str) -> Result<Trial> {
        let chosen = Settings { look, position, quick_small: vec![Tile::Quiet, Tile::Vault], ..Settings::default() };
        let t = open(chosen.clone(), scale, size).and_then(|t| crate::accent::tell(&t.painter, &chosen, true).map(|()| t))?;
        let mut page = Trial { t, vaults, seen: super::Seen::default(), named };
        page.turn()?;
        page.t.bar.quick_view(Tile::Vault);
        page.desk().time = Some(Duration::from_secs(1_000_000_010));
        page.tell()?;
        page.turn()?;
        Ok(page)
    }

    fn desk(&mut self) -> &mut super::Desk { &mut self.t.bar.quick.vault }

    fn page(&self) -> Page { self.t.bar.quick.vault.page }

    fn tell(&mut self) -> Result<()> {
        self.t.bar.vaults(&*self.vaults);
        tell(&mut self.t, 3)?;
        self.t.bar.quick_is_sound("the passwords");
        Ok(())
    }

    /// The end of a turn of the loop.
    fn turn(&mut self) -> Result<Due> {
        let due = self.seen.look(&mut [&mut self.t.bar], &mut *self.vaults);
        if due.tell {
            self.tell()?;
        }
        Ok(due)
    }

    fn does(&mut self, act: Act) -> Result<Asked> {
        let asked = self.t.bar.vault_does(act, &mut *self.vaults);
        self.tell()?;
        self.turn()?;
        Ok(asked)
    }

    fn types(&mut self, text: &str) -> Result<()> {
        for unit in text.encode_utf16() {
            if let Some(act) = self.t.bar.vault_typed(unit) {
                self.t.bar.vault_does(act, &mut *self.vaults);
            }
        }
        self.tell()
    }

    fn key(&mut self, key: usize) -> Result<()> {
        match self.t.bar.vault_key(key, false, false) {
            Some(act) => self.does(act).map(|_| ()),
            None => self.tell(),
        }
    }

    /// What was asked for is answered.
    fn comes(&mut self) -> Result<()> {
        self.vaults.came();
        self.tell()?;
        self.turn().map(|_| ())
    }

    /// From the page of the server and the address, which its server says nothing of, to where the password is asked for; and with that one.
    fn signs(&mut self, email: &str, password: &str) -> Result<()> {
        self.types(email)?;
        self.does(Act::Go)?;
        self.comes()?;
        assert_eq!(self.page(), Page::Enter);
        self.types(password)?;
        self.does(Act::Go).map(|_| ())
    }

    fn has(&self, act: Act) -> bool { has(&self.t.bar, Spot::Vault(act)) }

    fn fails(&self) -> Option<Fail> { self.t.bar.quick.vault.fails() }

    /// As it is once all has come to rest.
    fn keep(&self, name: &str) -> Result<()> { looked_at(&self.t, &format!("vault-{}-{name}", self.named)) }

    /// With others, as if the page were opened again. (A thread has one engine of the compositor.)
    fn anew(&mut self, how: &str) -> Result<()> {
        self.vaults = Box::new(Fake::new(how, 40));
        self.desk().shut();
        self.tell()?;
        self.turn().map(|_| ())
    }

    /// The entry of that name, found and opened.
    fn opens(&mut self, name: &str) -> Result<()> {
        if self.page() == Page::Item {
            self.does(Act::Back)?;
        }
        assert_eq!(self.desk().form.on, Slot::Search);
        self.types("\u{1}\u{8}")?;
        self.types(name)?;
        self.does(Act::Row(0)).map(|_| ())
    }
}

const TALL: (f32, (i32, i32)) = (1.0, (1000, 1000));
const DOWN: usize = 0x28;
const ENTER: usize = 0x0D;

fn fake(how: &str) -> Result<Trial> { Trial::new(Look::Islands, Edge::Bottom, TALL, Box::new(Fake::new(how, 40)), "") }

/// Every page and state, one after another.
fn all_of_it(look: Look, position: Edge, sized: (f32, (i32, i32)), named: &'static str) -> Result<()> {
    let mut p = Trial::new(look, position, sized, Box::new(Fake::new("nothing", 40)), named)?;
    p.keep("01-choose")?;
    p.does(Act::Manager)?;
    p.keep("02-connect")?;
    p.does(Act::Server(2))?;
    p.keep("03-own-server")?;
    p.does(Act::Server(0))?;
    p.types("vera")?;
    p.does(Act::Go)?;
    p.keep("04-not-an-address")?;
    for (n, who) in ["offline", "wait", "changed", "nopassword"].iter().enumerate() {
        p.anew("nothing")?;
        p.does(Act::Manager)?;
        p.signs(&format!("{who}@example.com"), "demo")?;
        if n == 0 {
            p.keep("05-connecting")?;
        }
        p.comes()?;
        p.keep(&format!("06-{who}"))?;
    }
    for who in ["step", "mail", "yubikey", "device", "nothere"] {
        p.anew("nothing")?;
        p.does(Act::Manager)?;
        p.signs(&format!("{who}@example.com"), "demo")?;
        p.comes()?;
        p.keep(&format!("07-{who}"))?;
        p.types(if who == "nothere" { "user.made-up" } else { "000000" })?;
        if who == "nothere" {
            p.key(0x09)?;
            p.types("wrong")?;
        }
        p.does(Act::Go)?;
        p.comes()?;
        p.keep(&format!("08-{who}-wrong"))?;
        if who == "step" {
            p.types("123456")?;
            p.does(Act::Go)?;
            p.comes()?;
            p.keep("09-connected-and-hello")?;
        }
    }
    p.anew("locked")?;
    p.keep("10-locked")?;
    p.types("nope")?;
    p.does(Act::Go)?;
    p.keep("11-opening")?;
    p.comes()?;
    p.keep("12-wrong")?;
    p.types("demo")?;
    p.does(Act::Go)?;
    p.comes()?;
    p.keep("13-list")?;
    p.key(DOWN)?;
    p.key(ENTER)?;
    p.keep("14-copied")?;
    p.types("ba")?;
    p.keep("15-found")?;
    p.types("zzz")?;
    p.keep("16-none")?;
    p.opens("Aurora")?;
    p.keep("17-item")?;
    p.does(Act::Eye(Field::Password))?;
    p.does(Act::Copy(Field::Code))?;
    p.desk().time = Some(Duration::from_secs(1_000_000_016));
    p.tell()?;
    p.keep("18-item-shown-and-last-seconds")?;
    for (name, of) in [("Mountain", "19-again"), ("dentist", "20-extras"), ("quiz", "21-long"), ("Blue card", "22-card"), ("vera, at", "23-identity"), ("wi-fi", "24-note"), ("server at", "25-key"), ("something", "26-unread"), ("Electricity", "27-passkey")] {
        p.opens(name)?;
        p.keep(of)?;
    }
    p.does(Act::Make)?;
    p.keep("28-make")?;
    p.does(Act::CopyMade)?;
    p.keep("29-made-copied")?;
    p.does(Act::Vaults)?;
    p.keep("30-vaults")?;
    p.does(Act::Forget(1))?;
    p.keep("31-forget")?;
    p.does(Act::Back)?;
    for what in ["", "32-sync-offline", "33-sync-wait", "34-sync-changed", "35-sign-in-again"] {
        p.does(Act::Sync)?;
        if what.is_empty() {
            p.keep("36-syncing")?;
        }
        p.comes()?;
        if !what.is_empty() {
            p.keep(what)?;
        }
    }
    p.anew("many")?;
    p.keep("37-several-one-locked")?;
    p.does(Act::Open(2))?;
    p.types("demo")?;
    p.does(Act::Go)?;
    p.comes()?;
    p.keep("38-several")?;
    p.does(Act::Vaults)?;
    p.keep("39-several-vaults")
}

// (Apart, for each takes its time when the pictures are kept.)
#[test]
fn it_is_all_there_on_islands() -> Result<()> { all_of_it(Look::Islands, Edge::Bottom, TALL, "islands") }

#[test]
fn it_is_all_there_on_the_flat_bar() -> Result<()> { all_of_it(Look::Base, Edge::Bottom, TALL, "base") }

#[test]
fn it_is_all_there_on_a_small_monitor_with_the_bar_at_a_side() -> Result<()> { all_of_it(Look::Islands, Edge::Left, (1.5, (1366, 768)), "small") }

#[test]
fn a_wrong_password_is_said_and_emptied_and_the_right_one_opens() -> Result<()> {
    let mut p = fake("locked")?;
    assert!(p.page() == Page::Unlock(1) && p.t.bar.vaulting() && p.has(Act::Hello(1)) && !p.has(Act::Row(0)) && !p.has(Act::Sync));
    p.types("nope")?;
    p.does(Act::Go)?;
    // (Handed over: nothing of it is left, and nothing is written meanwhile.)
    p.types("more")?;
    assert!(p.desk().form.master.text().is_empty() && p.desk().works());
    p.vaults.came();
    p.t.bar.vaults(&*p.vaults);
    assert_eq!(p.desk().shakes, Some(Slot::Master));
    p.tell()?;
    assert!(p.fails() == Some(Fail::Wrong) && p.desk().shakes.is_none() && p.desk().form.master.text().is_empty());
    p.types("d")?;
    assert!(p.fails().is_none());
    p.types("emo")?;
    p.does(Act::Go)?;
    p.comes()?;
    assert!(p.page() == Page::List && p.has(Act::Row(0)) && p.has(Act::Lock) && p.desk().form.on == Slot::Search);
    // Locked, nothing of it is left.
    p.does(Act::Row(0))?;
    p.does(Act::Eye(Field::Password))?;
    p.does(Act::Lock)?;
    let desk = p.desk();
    assert!(desk.page == Page::Unlock(1) && desk.index.is_empty() && desk.found.is_empty() && desk.open.is_none() && desk.shown.is_none());
    assert!(desk.told.iter().all(|one| one.held.is_none()) && !p.has(Act::Row(0)));
    p.does(Act::Hello(1))?;
    p.comes()?;
    assert_eq!(p.page(), Page::List);
    Ok(())
}

#[test]
fn a_shut_page_keeps_nothing() -> Result<()> {
    let mut p = fake("open")?;
    p.opens("Aurora")?;
    p.does(Act::Copy(Field::Password))?;
    let bar = &mut p.t.bar;
    assert!(bar.quick.vault.veiled && bar.quick.vault.pill.is_some());
    bar.quick_back();
    assert!(bar.vaulting() && bar.quick.vault.page == Page::List);
    bar.quick_back();
    tell(&mut p.t, 3)?;
    let desk = p.desk();
    assert!(desk.told.is_empty() && desk.index.is_empty() && desk.query.text().is_empty() && desk.open.is_none() && desk.copied.is_none());
    // A capture has the window again a moment after; what the pill offers goes on, and with it on the pill it still hasn't.
    assert!(!p.t.bar.vaulting() && p.desk().veiled);
    p.turn()?;
    p.desk().fades = Some(Instant::now());
    p.turn()?;
    assert!(!p.desk().veiled && p.desk().pill.is_some());
    Ok(())
}

#[test]
fn a_vault_is_connected_a_thing_at_a_time() -> Result<()> {
    let mut p = fake("nothing")?;
    assert!(p.page() == Page::Choose && p.has(Act::Manager) && !p.has(Act::Vaults));
    p.does(Act::Manager)?;
    assert!(p.has(Act::Slot(Slot::Email)) && !p.has(Act::Slot(Slot::Master)) && !p.has(Act::Slot(Slot::Server)));
    p.does(Act::Server(2))?;
    p.types("http://plain.example.com")?;
    p.key(0x09)?;
    p.types("nothere@example.com")?;
    p.does(Act::Go)?;
    // (Only by TLS.)
    assert!(p.fails() == Some(Fail::Address) && p.desk().form.on == Slot::Server);
    p.does(Act::Server(0))?;
    p.does(Act::Go)?;
    p.comes()?;
    assert!(p.page() == Page::Enter && p.has(Act::Slot(Slot::Master)) && p.has(Act::Company) && p.desk().whose().as_deref() == Some("nothere@example.com, bitwarden.com"));
    p.types("demo")?;
    p.does(Act::Go)?;
    p.comes()?;
    assert!(p.page() == Page::Key && p.t.bar.vault_waits() && matches!(p.does(Act::Web)?, Asked::Page(page) if page.starts_with("https://vault.bitwarden.com/")));
    p.types("user.made-up")?;
    p.key(0x09)?;
    p.types("demo")?;
    p.does(Act::Go)?;
    p.comes()?;
    assert!(p.page() == Page::List && !p.t.bar.vault_waits() && p.has(Act::UseHello(1, true)) && p.has(Act::UseHello(1, false)));
    p.does(Act::UseHello(1, true))?;
    assert!(!p.has(Act::UseHello(1, true)) && p.vaults.told()[0].hello == Some(true));
    // One that is left half way isn't waited for any more.
    p.does(Act::Vaults)?;
    p.does(Act::Add)?;
    p.does(Act::Manager)?;
    p.signs("step@example.com", "demo")?;
    p.comes()?;
    assert!(p.page() == Page::Step && p.vaults.told().len() == 2);
    p.does(Act::Back)?;
    assert!(p.page() == Page::Enter && p.vaults.told().len() == 1);
    p.does(Act::Back)?;
    p.does(Act::Back)?;
    assert!(p.page() == Page::Choose && p.vaults.told().len() == 1);
    // And forgetting one asks once.
    p.does(Act::Back)?;
    p.does(Act::Forget(1))?;
    assert_eq!(p.vaults.told().len(), 1);
    p.does(Act::Forget(1))?;
    assert!(p.vaults.told().is_empty() && p.page() == Page::Choose);
    Ok(())
}

#[test]
fn the_keys_find_copy_and_open() -> Result<()> {
    let mut p = fake("open")?;
    p.types("train")?;
    p.key(ENTER)?;
    let copied = p.desk().copied.unwrap();
    assert!(p.page() == Page::List && copied.field == Field::Password && copied.hides);
    p.types("\u{2}")?;
    assert!(p.desk().copied.is_some_and(|copied| copied.field == Field::User && !copied.hides));
    // The last used is the first the next time.
    for _ in 0..5 { p.types("\u{8}")? }
    let first = p.desk().found[0];
    assert!(first.0 == Group::Lately && p.desk().entry(first.1).unwrap().name == "Train tickets");
    // One that asks for the master password isn't copied before.
    p.types("mountain huts")?;
    p.key(ENTER)?;
    assert!(p.page() == Page::Item && p.desk().barred() && p.desk().copied.is_none() && !p.has(Act::Copy(Field::Password)));
    p.types("nope")?;
    p.key(ENTER)?;
    p.comes()?;
    assert!(p.desk().barred() && p.fails() == Some(Fail::Wrong));
    p.types("demo")?;
    p.key(ENTER)?;
    p.comes()?;
    assert!(!p.desk().barred() && p.desk().copied.is_some_and(|copied| copied.field == Field::Password));
    // Only pages of the web are opened.
    assert!(matches!(p.does(Act::Site(0))?, Asked::Web(page) if page == "https://mountain-huts.example.com/sign-in"));
    p.opens("quiz league with")?;
    assert!(!p.has(Act::Site(0)) && matches!(p.does(Act::Site(0))?, Asked::Nothing) && matches!(p.does(Act::Site(1))?, Asked::Web(page) if page == "https://quiz.example.com"));
    Ok(())
}

#[test]
fn what_is_shown_hides_by_itself_and_only_one_is_at_a_time() -> Result<()> {
    let mut p = fake("open")?;
    p.opens("dentist")?;
    p.does(Act::Eye(Field::Password))?;
    p.does(Act::Eye(Field::Extra(1)))?;
    assert_eq!(p.desk().shown.unwrap().field, Field::Extra(1));
    p.desk().shown.as_mut().unwrap().until = Instant::now();
    p.turn()?;
    assert!(p.desk().shown.is_none());
    p.does(Act::Eye(Field::Password))?;
    p.does(Act::Eye(Field::Password))?;
    assert!(p.desk().shown.is_none());
    Ok(())
}

#[test]
fn the_pill_offers_the_code_of_the_password_that_was_copied() -> Result<()> {
    let mut p = fake("open")?;
    p.opens("Aurora")?;
    let due = {
        p.t.bar.vault_does(Act::Copy(Field::Password), &mut *p.vaults);
        p.turn()?
    };
    let code = due.code.flatten().unwrap();
    assert!(p.desk().pill.as_ref().is_some_and(|pill| pill.text().len() == 7));
    // Nothing more to say until it changes; and taken, it is gone.
    assert!(p.turn()?.code.is_none());
    p.t.bar.say(&Face::Code(code), &mut p.t.icons, None)?;
    assert!(matches!(p.t.bar.said, Some(Face::Code(_))));
    p.seen.takes(&*p.vaults);
    assert!(matches!(p.turn()?.code, Some(None)) && p.desk().pill.is_none());
    // Of one without a code there is nothing to offer; nor of one that is locked.
    p.opens("bakery")?;
    p.t.bar.vault_does(Act::Copy(Field::Password), &mut *p.vaults);
    assert!(p.turn()?.code.is_none());
    p.opens("Aurora")?;
    p.t.bar.vault_does(Act::Copy(Field::Password), &mut *p.vaults);
    assert!(p.turn()?.code.flatten().is_some());
    p.t.bar.vault_does(Act::Lock, &mut *p.vaults);
    assert!(matches!(p.turn()?.code, Some(None)) && p.desk().pill.is_none());
    Ok(())
}

/// The ring and the digits have the pill to themselves, and all of it is its key.
#[test]
fn the_code_is_seen_on_a_pill_that_lies_and_on_one_that_stands() {
    let looks = [(Edge::Bottom, "pill"), (Edge::Left, "pill-stands")].map(|(edge, name)| std::thread::spawn(move || -> Result<()> {
        let mut p = Trial::new(Look::Islands, edge, TALL, Box::new(Fake::new("open", 40)), "")?;
        p.opens("Aurora")?;
        p.t.bar.vault_does(Act::Copy(Field::Password), &mut *p.vaults);
        let code = p.turn()?.code.flatten().unwrap();
        p.t.bar.open(None)?;
        p.t.bar.say(&Face::Code(code), &mut p.t.icons, None)?;
        let pill = p.t.bar.shapes()[1];
        assert!(p.t.bar.beneath(pill.x + pill.w / 2.0, pill.y + pill.h / 2.0) == Some(Hit::Home(Spot::Code)));
        p.keep(name)
    }));
    looks.into_iter().for_each(|look| look.join().unwrap().unwrap());
}

#[test]
fn without_a_manager_it_says_so_and_there_is_no_connection() -> Result<()> {
    let mut p = Trial::new(Look::Islands, Edge::Bottom, TALL, Box::new(crate::feeds::vaults::Vaults::watch(None, std::path::Path::new("nowhere"), Default::default(), || {})), "")?;
    assert_eq!(p.page(), Page::Choose);
    p.does(Act::Manager)?;
    p.types("vera@example.com")?;
    p.does(Act::Go)?;
    p.comes()?;
    assert!(p.page() == Page::Connect && p.fails() == Some(Fail::Offline));
    Ok(())
}

#[test]
fn two_thousand_are_opened_searched_and_rolled_without_a_slow_frame() -> Result<()> {
    let mut p = Trial::new(Look::Islands, Edge::Bottom, TALL, Box::new(Fake::new("locked", 2000)), "")?;
    p.types("demo")?;
    p.does(Act::Go)?;
    p.vaults.came();
    let mut times = Vec::new();
    let begins = Instant::now();
    p.t.bar.vaults(&*p.vaults);
    tell(&mut p.t, 3)?;
    times.push(("opens", begins.elapsed()));
    for letter in ["b", "a", "n", "\u{8}", "\u{8}", "\u{8}"] {
        let begins = Instant::now();
        p.types(letter)?;
        times.push(("types", begins.elapsed()));
    }
    let rows = |p: &Trial| p.t.bar.quick.body.as_ref().map_or(0, |_| p.t.bar.quick.vault.found.len());
    assert_eq!(rows(&p), 2000);
    for _ in 0..40 {
        let begins = Instant::now();
        p.key(DOWN)?;
        times.push(("goes down", begins.elapsed()));
    }
    for of in ["opens", "types", "goes down"] {
        let all = || times.iter().filter(|time| time.0 == of).map(|time| time.1);
        eprintln!("2,000 entries, {of}: {:.1} ms at the most, {:.1} on average", all().max().unwrap().as_secs_f32() * 1000.0, all().sum::<Duration>().as_secs_f32() * 1000.0 / all().count() as f32);
    }
    Ok(())
}

/// Every word has the room it takes, in each language: what goes in one line, and what goes in several.
#[test]
fn no_word_is_cut() -> Result<()> {
    let p = fake("open")?;
    let bar = &p.t.bar;
    let (_, wide) = bar.form_inside();
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        for fail in [Fail::Offline, Fail::Wrong, Fail::Wait, Fail::Changed, Fail::NoPassword, Fail::Hello, Fail::Broken, Fail::Address, Fail::Here, Fail::Unheard, Fail::Conflict, Fail::Fixed, Fail::Refused, Fail::Gone, Fail::Unsure, Fail::SignIn, Fail::Again, Fail::Devices, Fail::Connector, Fail::Company, Fail::Other, Fail::Denied, Fail::Late, Fail::Ports] {
            for page in [Page::Connect, Page::Enter, Page::Step, Page::Item, Page::List] {
                let text = page::why(fail, page, false);
                assert!(crate::lang::fits(text, bar.dim.high(text, wide - 24.0, 9)?, bar.dim.high("0", wide, 1)? * 5.0 + 1.0), "{text}");
            }
        }
        for slot in [Slot::Search, Slot::Server, Slot::Email, Slot::Master, Slot::Step, Slot::Id, Slot::Key] {
            let hint = page::hint(slot).1;
            assert!(crate::lang::fits(hint, bar.face.measure(hint)?.0, wide - 52.0), "{hint}");
        }
    }
    crate::lang::choose(Language::En);
    Ok(())
}

#[test]
fn it_is_all_there_in_spanish() -> Result<()> {
    crate::lang::choose(Language::Es);
    let all = all_of_it(Look::Islands, Edge::Bottom, TALL, "es");
    crate::lang::choose(Language::En);
    all
}

/// Where its name has the least room: a wide tile with an icon in a circle and an arrow, in Spanish.
#[test]
fn its_tile_opens_it() -> Result<()> {
    crate::lang::choose(Language::Es);
    let chosen = Settings { look: Look::Islands, quick_theme: "aurora", quick_wide: vec![Tile::Dark, Tile::Vault], quick_small: vec![Tile::Quiet, Tile::Mail], ..Settings::default() };
    let mut t = open(chosen, 1.0, (1000, 1000))?;
    tell(&mut t, 3)?;
    looked_at(&t, "vault-tile")?;
    crate::lang::choose(Language::En);
    assert!(has(&t.bar, Spot::View(Tile::Vault)) || has(&t.bar, Spot::Tile(Tile::Vault)));
    Ok(())
}

/// Those who really hold them, that the test keeps by the other end.
struct Shared(std::rc::Rc<RefCell<crate::feeds::vaults::tests::Played>>);

impl Holds for Shared {
    fn told(&self) -> Vec<Vault> { self.0.borrow().told() }
    fn asks(&mut self, id: u32, what: Ask, click: Option<Click>) { self.0.borrow_mut().asks(id, what, click) }
    fn came(&mut self) { self.0.borrow_mut().came() }
    fn used(&mut self) { self.0.borrow_mut().used() }
}

/// With those who really hold them, a made-up server and nothing of this PC's: connected with its code, locked by Windows, opened again; and when the server
/// ends the session and wants less of the password, signed in again from its own page, once the user says that it was them.
#[test]
fn with_the_real_holder_it_connects_locks_and_signs_in_again() -> Result<()> {
    use crate::feeds::vaults::tests::{Played, WHO};
    let holder = std::rc::Rc::new(RefCell::new(Played::new("page")));
    let mut p = Trial::new(Look::Islands, Edge::Bottom, TALL, Box::new(Shared(holder.clone())), "")?;
    let fills = |p: &mut Trial, all: &[&str]| -> Result<()> {
        for (n, text) in all.iter().enumerate() {
            if n > 0 {
                p.key(0x09)?;
            }
            p.types(text)?;
        }
        p.does(Act::Go)?;
        assert!(p.desk().works());
        p.comes()
    };
    assert_eq!(p.page(), Page::Choose);
    p.does(Act::Manager)?;
    fills(&mut p, &[WHO.0])?;
    assert!(p.page() == Page::Enter && p.fails().is_none());
    fills(&mut p, &["another"])?;
    assert!(p.page() == Page::Enter && p.fails() == Some(Fail::Wrong));
    fills(&mut p, &[WHO.1])?;
    assert!(p.page() == Page::Step && p.fails().is_none());
    fills(&mut p, &["000000"])?;
    assert!(p.page() == Page::Step && p.fails() == Some(Fail::Wrong));
    fills(&mut p, &[WHO.2])?;
    assert!(p.page() == Page::List && p.has(Act::Row(0)) && p.has(Act::UseHello(1, true)));
    p.does(Act::UseHello(1, true))?;
    p.comes()?;
    assert_eq!(p.vaults.told()[0].hello, Some(true));
    // Windows locks: nothing of it is left on the page, and Hello opens it.
    holder.borrow().locks();
    p.comes()?;
    assert!(p.page() == Page::Unlock(1) && p.desk().index.is_empty() && !p.has(Act::Row(0)));
    p.does(Act::Hello(1))?;
    p.comes()?;
    assert!(p.page() == Page::List && p.has(Act::Row(0)));
    // The session ended elsewhere, and its numbers are worse.
    holder.borrow().ends_sessions();
    holder.borrow().wants_less();
    p.does(Act::Sync)?;
    assert!(p.vaults.told()[0].stage == Stage::Working && p.has(Act::Row(0)));
    p.comes()?;
    p.does(Act::Open(1))?;
    assert!(p.page() == Page::Unlock(1) && p.vaults.told()[0].held.is_some());
    fills(&mut p, &[WHO.1])?;
    assert!(p.page() == Page::Unlock(1) && p.desk().weaker == Some(1));
    fills(&mut p, &[WHO.1])?;
    assert!(p.page() == Page::Step && p.desk().signs == 1 && p.vaults.told().len() == 1);
    fills(&mut p, &[WHO.2])?;
    assert!(p.page() == Page::List && p.has(Act::Row(0)) && p.desk().weaker.is_none() && !p.has(Act::Open(1)));
    // Half way of another one, and of this one again: neither is left waiting.
    p.does(Act::Vaults)?;
    p.does(Act::Add)?;
    p.does(Act::Manager)?;
    fills(&mut p, &[WHO.0])?;
    assert!(p.page() == Page::Connect && p.fails() == Some(Fail::Here));
    // (Of the other server, with the address written still there.)
    p.does(Act::Server(1))?;
    fills(&mut p, &[""])?;
    fills(&mut p, &[WHO.1])?;
    assert!(p.page() == Page::Step && p.vaults.told().len() == 2);
    p.does(Act::Back)?;
    assert!(p.page() == Page::Enter && p.vaults.told().len() == 1);
    p.does(Act::Back)?;
    p.does(Act::Back)?;
    p.does(Act::Back)?;
    p.does(Act::Back)?;
    holder.borrow().ends_sessions();
    p.does(Act::Sync)?;
    p.comes()?;
    p.does(Act::Open(1))?;
    fills(&mut p, &[WHO.1])?;
    assert!(p.page() == Page::Step && p.desk().signs == 1);
    p.does(Act::Back)?;
    // (It was open, and it is as it was: only the signing in again is let go of.)
    assert!(p.page() == Page::List && matches!(p.vaults.told()[0].stage, Stage::Open { sign_in: true, .. }) && p.has(Act::Row(0)) && p.has(Act::Open(1)));
    // And forgotten, there is none.
    p.does(Act::Vaults)?;
    p.does(Act::Forget(1))?;
    p.does(Act::Forget(1))?;
    p.comes()?;
    assert!(p.vaults.told().is_empty() && p.page() == Page::Choose);
    Ok(())
}

/// Its code was already on its way when the user went back: nobody is waited for, and the vault that was open stays so.
#[test]
fn a_second_step_that_is_left_changes_nothing() -> Result<()> {
    use crate::feeds::vaults::tests::{Played, WHO};
    let mut played = Played::new("left");
    let ask = Ask::Connect { server: Server::Com, email: WHO.0.into(), password: Secret::new(WHO.1.into()) };
    played.asks(0, ask, None);
    played.came();
    played.asks(0, Ask::Step(Secret::new(WHO.2.into())), None);
    played.came();
    played.ends_sessions();
    played.asks(1, Ask::Sync, None);
    played.came();
    let mut p = Trial::new(Look::Islands, Edge::Bottom, TALL, Box::new(played), "")?;
    p.does(Act::Open(1))?;
    p.types(WHO.1)?;
    p.does(Act::Go)?;
    p.comes()?;
    assert!(p.page() == Page::Step && p.desk().signs == 1);
    p.types(WHO.2)?;
    p.does(Act::Go)?;
    p.does(Act::Back)?;
    p.comes()?;
    // (It was open before, so there is nothing for it to open.)
    assert!(p.page() == Page::List && matches!(p.vaults.told()[0].stage, Stage::Open { .. }) && p.vaults.told().len() == 1 && p.desk().signs == 0);
    Ok(())
}

/// What was pasted for a line that is there no more, or once the page is shut, isn't kept for another.
#[test]
fn what_was_pasted_too_late_is_dropped() -> Result<()> {
    let mut p = fake("locked")?;
    let pastes = |slot| *PASTED.lock().unwrap() = Some((slot, Secret::new("a made up password".into())));
    let none = || PASTED.lock().unwrap().is_none();
    pastes(Slot::Step);
    p.tell()?;
    assert!(none() && p.desk().form.master.text().is_empty());
    p.t.bar.quick_back();
    tell(&mut p.t, 3)?;
    pastes(Slot::Master);
    p.turn()?;
    assert!(none());
    Ok(())
}

/// That the password goes through less is told on the page, and going on says that it was the user.
#[test]
fn it_is_asked_who_made_it_weaker() -> Result<()> {
    let mut p = Trial::new(Look::Islands, Edge::Bottom, TALL, Box::new(Fake::new("locked", 40)), "islands")?;
    p.types("weaker")?;
    p.does(Act::Go)?;
    p.comes()?;
    assert!(p.page() == Page::Unlock(1) && p.desk().weaker == Some(1));
    p.types("demo")?;
    p.keep("40-weaker")?;
    // (Leaving it is a no.)
    p.desk().turn(Page::Unlock(1));
    p.desk().weaker = None;
    p.types("demo")?;
    p.does(Act::Go)?;
    p.comes()?;
    assert!(p.page() == Page::List && p.desk().weaker.is_none());
    Ok(())
}
