//! Signing in through the user's company, and that the panel is found where it was: closed at any step, in both ways of signing in.
use super::super::stays;
use super::*;
use crate::bar::quick::subview::vault::Locked;

impl Trial {
    /// The panel goes, as with a click elsewhere, and is there again by its tile.
    fn closes(&mut self) -> Result<()> {
        self.t.bar.open(None)?;
        self.turn()?;
        self.t.bar.vaults(&*self.vaults);
        let form = &self.desk().form;
        assert!(form.email.text().is_empty() && form.master.text().is_empty() && form.step.text().is_empty() && form.key.text().is_empty(), "nothing is left in it");
        Ok(())
    }

    fn reopens(&mut self) -> Result<()> {
        self.t.bar.open(Some(Panel::Quick))?;
        self.t.bar.quick_view(Tile::Vault);
        self.desk().time = Some(Duration::from_secs(1_000_000_010));
        self.tell()?;
        self.turn().map(|_| ())
    }

    /// Closed and open again it is at that page, with whose it is.
    fn stays_at(&mut self, page: Page, who: &str) -> Result<()> {
        assert_eq!(self.page(), page);
        self.closes()?;
        self.reopens()?;
        assert!(self.page() == page && self.desk().form.email.text() == who, "{page:?}, not {:?}", self.page());
        Ok(())
    }

    /// Up to the browser, of an account whose server says that it comes in so.
    fn away(&mut self, email: &str) -> Result<()> {
        self.does(Act::Manager)?;
        self.types(email)?;
        self.does(Act::Go)?;
        self.comes()?;
        assert_eq!(self.page(), Page::Away);
        Ok(())
    }

    fn goes(&mut self, what: &str) -> Result<()> {
        self.types(what)?;
        self.does(Act::Go)?;
        self.comes()
    }
}

/// Every page of it.
fn pages(look: Look, position: Edge, sized: (f32, (i32, i32)), named: &'static str) -> Result<()> {
    let mut p = Trial::new(look, position, sized, Box::new(Fake::new("nothing", 40)), named)?;
    if named.ends_with("light") {
        let light = Settings { look, position, quick_small: vec![Tile::Quiet, Tile::Vault], accent: lumbak_core::accent::Accent::Fixed([255, 230, 0]), ..Settings::default() };
        crate::accent::tell(&p.t.painter, &light, true)?;
    }
    let anew = |p: &mut Trial| -> Result<()> {
        p.anew("nothing")?;
        p.does(Act::Manager).map(|_| ())
    };
    p.does(Act::Manager)?;
    p.types("vera@example.com")?;
    p.keep("50-account")?;
    p.does(Act::Go)?;
    p.keep("51-looking")?;
    p.comes()?;
    p.keep("52-both-ways")?;
    anew(&mut p)?;
    p.signs("refused@example.com", "demo")?;
    p.comes()?;
    p.keep("53-refused")?;
    p.does(Act::Company)?;
    p.keep("54-going")?;
    p.comes()?;
    p.keep("55-browser")?;
    p.comes()?;
    p.keep("56-master")?;
    p.goes("nope")?;
    p.keep("57-master-wrong")?;
    p.types("demo")?;
    p.does(Act::Go)?;
    p.keep("58-opening")?;
    p.comes()?;
    p.keep("59-connected")?;
    for (n, why) in ["another", "denied", "late", "devices", "connector", "unset"].iter().enumerate() {
        anew(&mut p)?;
        p.types(&format!("company.{why}@example.com"))?;
        p.does(Act::Go)?;
        p.comes()?;
        p.comes()?;
        p.keep(&format!("6{n}-{why}"))?;
    }
    // One that is open, and has to be signed in to again: before, and while the browser has it.
    anew(&mut p)?;
    p.types("company@example.com")?;
    p.does(Act::Go)?;
    p.comes()?;
    p.comes()?;
    p.goes("demo")?;
    for _ in 0..5 {
        p.does(Act::Sync)?;
        p.comes()?;
    }
    p.does(Act::Open(1))?;
    p.keep("66-again")?;
    p.does(Act::Company)?;
    p.keep("67-again-browser")
}

#[test]
fn its_pages_are_all_there_on_islands() -> Result<()> { pages(Look::Islands, Edge::Bottom, TALL, "company") }

#[test]
fn its_pages_are_all_there_on_the_flat_bar_bigger() -> Result<()> { pages(Look::Base, Edge::Bottom, (1.5, (1920, 1080)), "company-base") }

#[test]
fn its_pages_are_all_there_on_a_light_accent() -> Result<()> { pages(Look::Islands, Edge::Bottom, TALL, "company-light") }

#[test]
fn its_pages_are_all_there_in_spanish() -> Result<()> {
    crate::lang::choose(Language::Es);
    let all = pages(Look::Islands, Edge::Bottom, (1.5, (1920, 1080)), "company-es").and_then(|()| pages(Look::Base, Edge::Bottom, TALL, "company-base-es"));
    crate::lang::choose(Language::En);
    all
}

#[test]
fn it_goes_by_itself_to_the_browser_and_on_to_the_master_password() -> Result<()> {
    let mut p = fake("nothing")?;
    p.away("company@example.com")?;
    assert!(p.has(Act::Again) && p.has(Act::Back) && p.t.bar.vault_waits() && p.desk().slots().is_empty());
    p.does(Act::Again)?;
    assert_eq!(p.page(), Page::Away);
    p.comes()?;
    assert!(p.page() == Page::Master && p.t.bar.vault_waits() && p.desk().form.on == Slot::Master);
    p.goes("nope")?;
    assert!(p.page() == Page::Master && p.fails() == Some(Fail::Wrong));
    p.goes("demo")?;
    assert!(p.page() == Page::List && p.has(Act::Row(0)) && !p.t.bar.vault_waits());
    // Cancelled, both ways are there again, with whose it was.
    p.does(Act::Vaults)?;
    p.does(Act::Add)?;
    p.away("company.step@example.com")?;
    p.does(Act::Back)?;
    assert!(p.page() == Page::Enter && p.has(Act::Company) && p.vaults.told().len() == 1 && p.desk().form.email.text() == "company.step@example.com");
    p.does(Act::Company)?;
    p.comes()?;
    p.comes()?;
    assert_eq!(p.page(), Page::Step);
    p.goes("123456")?;
    assert_eq!(p.page(), Page::Master);
    Ok(())
}

#[test]
fn a_refused_password_offers_the_company_at_once() -> Result<()> {
    let mut p = fake("nothing")?;
    p.does(Act::Manager)?;
    p.does(Act::Server(2))?;
    p.types("vault.example.com")?;
    p.key(0x09)?;
    p.signs("refused@example.com", "demo")?;
    p.comes()?;
    assert!(p.page() == Page::Enter && p.fails() == Some(Fail::Company) && p.has(Act::Company));
    assert!(p.desk().whose().as_deref() == Some("refused@example.com, vault.example.com") && p.desk().form.master.text().is_empty());
    p.does(Act::Company)?;
    p.comes()?;
    assert_eq!(p.page(), Page::Away);
    Ok(())
}

/// At each step the panel closes and is found where it was; and what came meanwhile has been taken.
#[test]
fn it_waits_at_every_step() -> Result<()> {
    let who = "company.step@example.com";
    let mut p = fake("nothing")?;
    p.does(Act::Manager)?;
    p.does(Act::Server(2))?;
    p.types("vault.example.com")?;
    p.key(0x09)?;
    p.types(who)?;
    p.stays_at(Page::Connect, who)?;
    assert!(p.desk().form.server == 2 && p.desk().form.own.text() == "vault.example.com");
    p.does(Act::Go)?;
    p.comes()?;
    p.stays_at(Page::Away, who)?;
    // The browser came back with nobody looking, and its tile says that it is waited for.
    p.closes()?;
    p.vaults.came();
    p.t.bar.vaults(&*p.vaults);
    assert!(p.desk().lock == Some(Locked::Waits));
    p.reopens()?;
    p.stays_at(Page::Step, who)?;
    p.goes("123456")?;
    assert_eq!(p.page(), Page::Master);
    p.types("dem")?;
    // (Of the master password nothing is kept: rule 12.)
    p.stays_at(Page::Master, who)?;
    assert!(p.desk().form.master.text().is_empty());
    p.goes("nope")?;
    p.stays_at(Page::Master, who)?;
    // It opened while nobody looked: there is no step to go back to.
    p.types("demo")?;
    p.does(Act::Go)?;
    p.closes()?;
    p.vaults.came();
    p.reopens()?;
    assert!(p.page() == Page::List && p.has(Act::Row(0)) && p.vaults.told().len() == 1);
    p.closes()?;
    assert!(stays::left().is_none() && p.desk().lock == Some(Locked::No) && p.desk().told.is_empty());
    Ok(())
}

/// The same of what there was already: with a password, its second step and its API key.
#[test]
fn a_second_step_and_a_key_wait_too() -> Result<()> {
    for (who, page) in [("step@example.com", Page::Step), ("nothere@example.com", Page::Key)] {
        let mut p = fake("nothing")?;
        p.does(Act::Manager)?;
        p.types(who)?;
        p.does(Act::Go)?;
        p.comes()?;
        p.types("dem")?;
        p.stays_at(Page::Enter, who)?;
        assert!(p.desk().form.master.text().is_empty());
        p.types("demo")?;
        // (Closed right as it is asked.)
        p.does(Act::Go)?;
        p.closes()?;
        p.vaults.came();
        p.reopens()?;
        p.stays_at(page, who)?;
        // Left for good, nobody is waited for.
        p.does(Act::Back)?;
        p.does(Act::Back)?;
        p.does(Act::Back)?;
        assert!(p.page() == Page::Choose && p.vaults.told().is_empty());
        p.closes()?;
        p.reopens()?;
        assert!(p.page() == Page::Choose && stays::left().is_none());
    }
    Ok(())
}

/// What says why it didn't go is there too, though nobody saw it come.
#[test]
fn a_no_that_came_meanwhile_is_told() -> Result<()> {
    for (who, fail) in [("company.another@example.com", Fail::Other), ("company.late@example.com", Fail::Late), ("company.denied@example.com", Fail::Denied)] {
        let mut p = fake("nothing")?;
        p.away(who)?;
        p.closes()?;
        p.vaults.came();
        p.reopens()?;
        assert!(p.page() == Page::Enter && p.fails() == Some(fail) && p.desk().form.email.text() == who && p.has(Act::Company));
    }
    Ok(())
}

/// Windows locks, and nothing of who was signing in is left, seen or not. (With those who really hold them, that hear it.)
#[test]
fn a_lock_takes_it_away() -> Result<()> {
    use crate::feeds::vaults::tests::{Played, WHO};
    for seen in [true, false] {
        let holder = std::rc::Rc::new(RefCell::new(Played::new(if seen { "stays-seen" } else { "stays" })));
        let mut p = Trial::new(Look::Islands, Edge::Bottom, TALL, Box::new(Shared(holder.clone())), "")?;
        p.does(Act::Manager)?;
        p.goes(WHO.0)?;
        p.goes(WHO.1)?;
        assert_eq!(p.page(), Page::Step);
        if !seen {
            p.closes()?;
            assert!(stays::left().is_some() && p.desk().lock == Some(Locked::Waits));
        }
        holder.borrow().locks();
        LOCKED.set(LOCKED.get() + 1);
        p.comes()?;
        assert!(p.vaults.told().is_empty() && stays::left().is_none() && p.desk().lock == Some(Locked::None));
        if !seen {
            p.reopens()?;
        }
        assert!(p.page() == Page::Choose && p.desk().form.email.text().is_empty());
    }
    Ok(())
}

/// One that was open says that its session is over: there is no password to write, and it goes on being there meanwhile.
#[test]
fn it_is_signed_in_to_again_without_a_password() -> Result<()> {
    let mut p = fake("company")?;
    p.away("vera@example.com")?;
    p.comes()?;
    p.goes("demo")?;
    for _ in 0..5 {
        p.does(Act::Sync)?;
        p.comes()?;
    }
    assert!(p.has(Act::Open(1)));
    p.does(Act::Open(1))?;
    assert!(p.page() == Page::Unlock(1) && p.has(Act::Company) && !p.has(Act::Slot(Slot::Master)));
    p.does(Act::Company)?;
    assert!(p.page() == Page::Away && p.desk().signs == 1 && p.vaults.told()[0].held.is_some());
    p.closes()?;
    p.reopens()?;
    assert!(p.page() == Page::Away && p.desk().signs == 1);
    p.does(Act::Back)?;
    assert!(p.page() == Page::Unlock(1) && p.has(Act::Company) && matches!(p.vaults.told()[0].stage, Stage::Open { sign_in: true, .. }));
    p.does(Act::Back)?;
    assert!(p.page() == Page::List && p.has(Act::Row(0)) && p.has(Act::Open(1)));
    p.does(Act::Open(1))?;
    // (Enter is for the only thing there is.)
    p.key(ENTER)?;
    p.comes()?;
    assert!(p.page() == Page::List && !p.has(Act::Open(1)));
    Ok(())
}

/// Another tile isn't sent there, and what waits still does.
#[test]
fn only_its_own_tile_goes_back_to_it() -> Result<()> {
    let mut p = fake("nothing")?;
    p.away("company@example.com")?;
    p.closes()?;
    p.t.bar.open(Some(Panel::Quick))?;
    p.t.bar.quick_view(Tile::Network);
    p.tell()?;
    p.turn()?;
    assert!(!p.t.bar.vaulting() && !p.t.bar.vault_waits());
    p.closes()?;
    p.reopens()?;
    assert_eq!(p.page(), Page::Away);
    Ok(())
}

/// What turns while the browser has it is the compositor's: the page is told again and nothing of it is painted.
#[test]
fn waiting_paints_nothing() -> Result<()> {
    let mut p = fake("nothing")?;
    p.away("company@example.com")?;
    let made = |p: &Trial| match &p.t.bar.quick.body.as_ref().unwrap().content {
        Content::Rows(_, parts) => parts.iter().map(|p| p.new).collect::<Vec<_>>(),
        _ => panic!(),
    };
    p.tell()?;
    let parts = made(&p);
    assert!(parts.len() >= 5 && parts.iter().all(|new| !new), "{parts:?}");
    let frames = shots(&p.t.painter, &[&p.t.bar.screen], &[400, 700])?;
    assert!(frames[0].px != frames[1].px, "it turns by itself");
    Ok(())
}
