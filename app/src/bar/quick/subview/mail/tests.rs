use super::super::tests::{at, has, open, tell};
use super::*;
use super::message::{in_parts, size};
use crate::bar::seen::{Seen as Shot, looked_at};
use lumbak_core::mail::PROVIDERS;
use lumbak_core::settings::{Language, Look, Settings};

fn chosen(look: Look, position: Edge, boxes: &[&str]) -> Settings {
    Settings { look, position, quick_small: vec![Tile::Quiet, Tile::Mail], mail_boxes: boxes.iter().map(|a| Mailbox::of(a, "imap.example.com").unwrap()).collect(), ..Settings::default() }
}

const TWO: [&str; 2] = ["vera@gmail.com", "vera.montes@example.org"];

/// A bar with the mail open, as the loop has it, and nobody's mail.
struct Desk {
    t: Shot,
    mails: Mail,
    chosen: Settings,
    seen: Seen,
}

impl Desk {
    fn new(look: Look, position: Edge, scale: f32, size: (i32, i32), boxes: &[&str]) -> Result<Desk> {
        let mut chosen = chosen(look, position, boxes);
        let mails = Mail::watch(&mut chosen, false, false, |_| {});
        let mut desk = Desk { t: open(chosen.clone(), scale, size).and_then(|t| crate::accent::tell(&t.painter, &chosen, true).map(|()| t))?, mails, chosen, seen: Seen::default() };
        desk.turn()?;
        desk.t.bar.quick_view(Tile::Mail);
        desk.tell()?;
        desk.turn()?;
        Ok(desk)
    }

    fn tell(&mut self) -> Result<()> {
        self.t.bar.mail(&self.mails);
        tell(&mut self.t, 3)?;
        self.t.bar.quick_is_sound("the mail");
        Ok(())
    }

    /// The end of a turn of the loop.
    fn turn(&mut self) -> Result<()> {
        if look(std::slice::from_ref(&self.t.bar), &mut self.mails, &mut self.seen) { self.tell() } else { Ok(()) }
    }

    fn does(&mut self, act: Act) -> Result<Asked> {
        let asked = self.t.bar.mail_does(act, &mut self.mails, &mut self.chosen);
        self.tell()?;
        self.turn()?;
        Ok(asked)
    }

    fn types(&mut self, text: &str) -> Result<()> {
        text.encode_utf16().for_each(|unit| self.t.bar.mail_typed(unit));
        self.tell()
    }

    /// Until nothing is being read nor added.
    fn wait(&mut self) -> Result<()> {
        let end = Instant::now() + Duration::from_secs(20);
        while self.mails.boxes().iter().any(|k| k.busy) || self.mails.adding() == Some(None) || self.mails.lock().1.is_some() {
            assert!(Instant::now() < end);
            std::thread::sleep(Duration::from_millis(20));
            self.mails.came(0, &mut self.chosen);
        }
        self.tell()?;
        self.turn()
    }

    /// Until what the open message says has come.
    fn read(&mut self) -> Result<()> {
        let end = Instant::now() + Duration::from_secs(20);
        while self.open().came.is_none() {
            assert!(Instant::now() < end);
            std::thread::sleep(Duration::from_millis(20));
            self.mails.came(0, &mut self.chosen);
            self.t.bar.mail(&self.mails);
        }
        self.tell()
    }

    fn open(&self) -> &Open { self.t.bar.quick.mail.open.as_ref().unwrap() }

    fn has(&self, act: Act) -> bool { has(&self.t.bar, Spot::Mail(act)) }

    fn page(&self) -> Page { self.t.bar.quick.mail.page }

    fn form(&self) -> &Form { self.t.bar.quick.mail.form.as_ref().unwrap() }

    fn keep(&self, name: &str) -> Result<()> { looked_at(&self.t, &format!("mail-{name}")) }
}

fn islands(boxes: &[&str]) -> Result<Desk> { Desk::new(Look::Islands, Edge::Bottom, 1.0, (1000, 1000), boxes) }

#[test]
fn with_no_mailbox_it_goes_straight_to_adding_one_and_then_to_its_list() -> Result<()> {
    let mut desk = islands(&[])?;
    assert!(desk.page() == Page::Add && desk.t.bar.mail_writes() && !desk.has(Act::Boxes) && !desk.has(Act::Slot(Slot::Password)));
    desk.keep("first")?;
    desk.types("vera@gmail")?;
    desk.does(Act::Go)?;
    assert_eq!(desk.form().fail, Some(Fail::Address));
    desk.keep("not-whole")?;
    desk.types(".com")?;
    assert!(desk.form().fail.is_none() && desk.has(Act::Page) && desk.has(Act::Slot(Slot::Password)));
    desk.keep("gmail")?;
    // Its page is the one of the table, and the panel waits while the user is there.
    assert!(!desk.t.bar.mail_waits());
    assert!(matches!(desk.does(Act::Page)?, Asked::Page("https://myaccount.google.com/apppasswords")));
    assert!(desk.t.bar.mail_waits() && desk.form().on == Slot::Password && desk.has(Act::Page));
    desk.types("wrong")?;
    desk.keep("password")?;
    assert_eq!(desk.t.bar.mail_key(0x0D, false, false), Some(Act::Go));
    desk.does(Act::Go)?;
    assert!(desk.form().sent && desk.form().password.text().is_empty() && !desk.has(Act::Go));
    desk.keep("connecting")?;
    // (Nothing is written meanwhile.)
    desk.types("more")?;
    assert!(desk.form().password.text().is_empty());
    desk.wait()?;
    assert_eq!((desk.form().fail, desk.form().sent, desk.mails.adding()), (Some(Fail::Rejected), false, None));
    desk.keep("refused")?;
    desk.types("right")?;
    desk.does(Act::Go)?;
    desk.wait()?;
    assert!(desk.page() == Page::List && desk.t.bar.quick.mail.form.is_none() && desk.chosen.mail_boxes.len() == 1 && !desk.t.bar.mail_waits());
    assert!(desk.has(Act::Message(0)));
    Ok(())
}

#[test]
fn of_a_domain_nobody_knows_the_server_is_asked_for_only_if_it_is_not_found() -> Result<()> {
    let mut desk = islands(&[])?;
    desk.types("offline@example.net")?;
    // (It may go on: only the user knows that this is all of it.)
    assert!(!desk.has(Act::Slot(Slot::Password)));
    desk.does(Act::Go)?;
    assert!(desk.has(Act::Slot(Slot::Password)) && !desk.has(Act::Slot(Slot::Server)) && desk.form().on == Slot::Password);
    desk.keep("own-domain")?;
    desk.types("p")?;
    desk.does(Act::Go)?;
    desk.wait()?;
    assert!(desk.has(Act::Slot(Slot::Server)) && desk.form().on == Slot::Server);
    desk.types("no server")?;
    desk.keep("own-server")?;
    // What is no server is said, and the password that wasn't handed over is still there.
    desk.does(Act::Slot(Slot::Password))?;
    desk.types("p")?;
    desk.does(Act::Go)?;
    assert_eq!((desk.form().fail, desk.form().on, desk.form().password.text()), (Some(Fail::Server), Slot::Server, "p"));
    Ok(())
}

#[test]
fn microsofts_has_nothing_to_write_but_its_address() -> Result<()> {
    let mut desk = islands(&[])?;
    desk.types("vera@hotmail.es")?;
    assert!(!desk.has(Act::Slot(Slot::Password)) && !desk.has(Act::Go) && !desk.has(Act::Page));
    assert_eq!(desk.has(Act::Sign), oauth::client().is_some());
    desk.keep("microsoft")
}

/// (The rest of it takes lumbak to be registered: until then there is only that it isn't offered.)
#[test]
fn microsofts_is_signed_in_to_on_its_page() -> Result<()> {
    let mut desk = islands(&[])?;
    desk.types("vera@example.net")?;
    desk.does(Act::Go)?;
    assert_eq!(desk.has(Act::Sign), oauth::client().is_some());
    if oauth::client().is_none() {
        return Ok(());
    }
    desk.keep("own-domain-microsoft")?;
    // One of somebody's domain: the panel waits while the user is there, and may be told not to.
    desk.does(Act::Sign)?;
    assert!(desk.form().sent && desk.t.bar.mail_waits() && desk.has(Act::Stop) && !desk.has(Act::Sign) && !desk.has(Act::Slot(Slot::Password)));
    desk.keep("microsoft-waits")?;
    desk.does(Act::Stop)?;
    assert!(!desk.form().sent && desk.mails.adding().is_none() && desk.has(Act::Sign) && !desk.t.bar.mail_waits());
    desk.does(Act::Sign)?;
    desk.wait()?;
    assert!(desk.page() == Page::List && desk.chosen.mail_boxes[0].line() == "vera@example.net outlook.office365.com");
    Ok(())
}

#[test]
fn a_password_is_only_dots_and_goes_with_the_subview() -> Result<()> {
    let mut desk = islands(&[])?;
    desk.types("vera@gmail.com")?;
    desk.t.bar.mail_key(0x09, false, false);
    desk.types("secret")?;
    let body = desk.t.bar.quick.body.as_ref().unwrap();
    let line = body.parts().iter().find(|p| p.key == Key::Mail(Bit::Slot(Slot::Password))).unwrap();
    let Inside::Line(line) = &line.inside else { panic!("no line") };
    assert_eq!(line.drawn.as_ref().unwrap().0, "••••••");
    // Shut while the user is at the page: what was written of the address is there again, and not the password.
    desk.does(Act::Page)?;
    desk.t.bar.open(None)?;
    assert!(desk.form().password.text().is_empty() && !desk.t.bar.mail_writes());
    desk.t.bar.open(Some(Panel::Quick))?;
    desk.t.bar.quick_view(Tile::Mail);
    desk.tell()?;
    assert!(desk.page() == Page::Add && desk.form().address.text() == "vera@gmail.com" && desk.form().went);
    // And back is back for good.
    desk.t.bar.quick_back();
    desk.tell()?;
    assert!(!desk.t.bar.viewing() && desk.t.bar.quick.mail.form.is_none());
    Ok(())
}

#[test]
fn one_that_is_left_is_not_added() -> Result<()> {
    let mut desk = islands(&TWO)?;
    desk.does(Act::Boxes)?;
    desk.does(Act::New)?;
    desk.types("vera@yahoo.es")?;
    desk.t.bar.mail_key(0x09, false, false);
    desk.types("right")?;
    desk.does(Act::Go)?;
    assert_eq!(desk.mails.adding(), Some(None));
    desk.t.bar.quick_back();
    desk.tell()?;
    desk.turn()?;
    assert!(desk.page() == Page::Boxes && desk.mails.adding().is_none());
    Ok(())
}

#[test]
fn the_gear_goes_and_comes_from_the_same_place() -> Result<()> {
    let mut desk = islands(&TWO)?;
    desk.wait()?;
    let gear = at(&desk.t.bar, Spot::Mail(Act::Boxes));
    desk.does(Act::Boxes)?;
    assert!(desk.page() == Page::Boxes && at(&desk.t.bar, Spot::Mail(Act::Boxes)).map(|p| p.0) == gear.map(|p| p.0));
    desk.does(Act::New)?;
    assert!(desk.page() == Page::Add && desk.has(Act::Boxes) && !desk.has(Act::Again));
    // Back goes a page at a time.
    for page in [Page::Boxes, Page::List] {
        desk.t.bar.quick_back();
        desk.tell()?;
        assert!(desk.page() == page && desk.t.bar.viewing());
    }
    desk.t.bar.quick_back();
    desk.tell()?;
    assert!(!desk.t.bar.viewing());
    Ok(())
}

#[test]
fn a_mailbox_goes_away_at_the_second_press() -> Result<()> {
    let mut desk = islands(&TWO)?;
    desk.keep("reading")?;
    desk.wait()?;
    desk.does(Act::Boxes)?;
    assert!(matches!(desk.does(Act::Bin(0))?, Asked::Nothing) && desk.chosen.mail_boxes.len() == 2);
    desk.keep("boxes-armed")?;
    // Something else forgets it.
    desk.does(Act::Again)?;
    assert!(matches!(desk.does(Act::Bin(0))?, Asked::Nothing));
    assert!(matches!(desk.does(Act::Bin(1))?, Asked::Nothing));
    assert!(matches!(desk.does(Act::Bin(1))?, Asked::Others) && desk.chosen.mail_boxes.len() == 1);
    desk.does(Act::Bin(0))?;
    assert!(matches!(desk.does(Act::Bin(0))?, Asked::Others) && desk.page() == Page::Add);
    Ok(())
}

/// A message opens inside; its key opens its mailbox's page, and one of no known one has none.
/// With several mailboxes each message says whose it is; one of them can be seen alone, and pressed again all are back.
#[test]
fn only_one_mailbox_is_seen_if_it_is_wanted() -> Result<()> {
    let mut desk = islands(&["vera@gmail.com", "vera@example.org"])?;
    desk.wait()?;
    let seen = |desk: &Desk| desk.t.bar.quick.mail.told.as_ref().unwrap().messages.iter().map(|m| (m.to.clone(), m.owner.is_some())).collect::<std::collections::BTreeSet<_>>();
    let both = seen(&desk);
    assert_eq!(both, [("vera@example.org".into(), true), ("vera@gmail.com".into(), true)].into());
    desk.does(Act::Only(1))?;
    assert_eq!(seen(&desk), [("vera@example.org".into(), false)].into(), "alone, there is no need to say whose they are");
    desk.does(Act::Which(Which::Unread))?;
    assert_eq!(seen(&desk).len(), 1);
    desk.t.bar.quick_is_sound("one mailbox");
    desk.keep("only")?;
    desk.does(Act::Which(Which::All))?;
    desk.does(Act::Only(1))?;
    assert_eq!(seen(&desk), both);
    drop(desk);
    let mut desk = islands(&["vera@gmail.com"])?;
    desk.wait()?;
    assert!(!desk.has(Act::Only(0)) && seen(&desk) == [("vera@gmail.com".into(), false)].into());
    Ok(())
}

#[test]
fn a_message_opens_in_the_subview_and_its_mailbox_by_its_key() -> Result<()> {
    {
        let mut desk = islands(&["vera@gmail.com"])?;
        desk.wait()?;
        assert!(!desk.has(Act::Web) && matches!(desk.does(Act::Message(1))?, Asked::Nothing));
        assert!(desk.page() == Page::Message && desk.has(Act::Web) && !desk.has(Act::Boxes) && desk.open().came.is_none());
        desk.keep("message-reading")?;
        desk.read()?;
        assert!(desk.open().came.is_some());
        assert!(matches!(desk.does(Act::Web)?, Asked::Web("https://mail.google.com/")));
        // (One that isn't there opens nothing.)
        desk.t.bar.quick_back();
        assert!(matches!(desk.does(Act::Message(900))?, Asked::Nothing) && desk.page() == Page::List && matches!(desk.does(Act::Web)?, Asked::Nothing));
    }
    let mut desk = islands(&["vera@example.org"])?;
    desk.wait()?;
    desk.does(Act::Message(0))?;
    assert!(desk.page() == Page::Message && !desk.has(Act::Web) && matches!(desk.does(Act::Web)?, Asked::Nothing));
    Ok(())
}

/// Its menu, by the right button, is of that very message, also with others in its place by then; and of the open one.
#[test]
fn a_message_has_its_own_menu() -> Result<()> {
    let mut desk = islands(&["vera@gmail.com"])?;
    desk.wait()?;
    let row = |n| Some(Hit::Quick(Spot::Mail(Act::Message(n)), 0.5));
    let which = |desk: &Desk, n: usize| desk.t.bar.quick.mail.told.as_ref().unwrap().messages[n].which.clone();
    let offers = |desk: &Desk| desk.t.bar.acts().into_iter().filter_map(|(act, _)| if let menu::Act::Mail(Act::Menu(pick)) = act { Some(pick) } else { None }).collect::<Vec<_>>();
    let asks = |desk: &mut Desk, beneath| desk.t.bar.mail_menu(&desk.t.engine, &desk.t.painter, beneath, (700.0, 600.0));
    assert!(!asks(&mut desk, Some(Hit::System))? && asks(&mut desk, row(1))?);
    let (first, second) = (which(&desk, 0), which(&desk, 1));
    let picks = offers(&desk);
    assert!(picks.len() == 5 && picks[0] == Pick::Open && picks[2..] == [Pick::Change(Change::Archive), Pick::Change(Change::Bin), Pick::Web]);
    desk.keep("menu")?;
    // (The one before it goes: it isn't the second any more.)
    let id = desk.t.bar.quick.mail.told.as_ref().unwrap().messages[0].id;
    desk.mails.change("vera@gmail.com", id, Change::Bin);
    desk.tell()?;
    assert!(which(&desk, 0) == second && first != second);
    desk.does(Act::Menu(Pick::Change(Change::Archive)))?;
    assert!(which(&desk, 0) != second && desk.page() == Page::List);
    asks(&mut desk, row(0))?;
    desk.does(Act::Menu(Pick::Open))?;
    assert!(desk.page() == Page::Message && asks(&mut desk, Some(Hit::System))? && offers(&desk).len() == 4);
    assert!(matches!(desk.does(Act::Menu(Pick::Web))?, Asked::Web(_)) && matches!(desk.does(Act::Menu(Pick::Web))?, Asked::Nothing));
    Ok(())
}

/// Read and unread it stays open, with the others at its sides; archived or in the bin it is gone, and the list is there.
#[test]
fn what_is_done_to_a_message_shows_at_once() -> Result<()> {
    let mut desk = islands(&["vera@gmail.com"])?;
    desk.wait()?;
    desk.does(Act::Which(Which::Unread))?;
    desk.does(Act::Message(0))?;
    desk.read()?;
    let (which, unread) = (desk.open().m.which.clone(), desk.mails.unread());
    let place = at(&desk.t.bar, Spot::Mail(Act::Change(Change::Seen(true))));
    assert!(place.is_some() && desk.has(Act::Change(Change::Archive)) && desk.has(Act::Change(Change::Bin)));
    desk.does(Act::Change(Change::Seen(true)))?;
    assert!(desk.page() == Page::Message && desk.open().m.which == which && !desk.open().m.unread && desk.has(Act::Step(true)));
    assert!(at(&desk.t.bar, Spot::Mail(Act::Change(Change::Seen(false)))) == place && desk.mails.unread() < unread, "the same place undoes it");
    desk.keep("message-seen")?;
    desk.does(Act::Change(Change::Seen(false)))?;
    assert!(desk.open().m.unread && desk.mails.unread() == unread);
    for what in [Change::Archive, Change::Bin] {
        let which = desk.open().m.which.clone();
        desk.does(Act::Change(what))?;
        assert!(desk.page() == Page::List && desk.t.bar.quick.mail.told.as_ref().is_some_and(|told| told.messages.iter().all(|m| m.which != which)));
        desk.does(Act::Message(0))?;
    }
    Ok(())
}

/// What it says is there while it is open, and nowhere once it is shut.
#[test]
fn what_a_message_says_goes_as_it_shuts() -> Result<()> {
    let mut desk = islands(&["vera@gmail.com"])?;
    desk.wait()?;
    desk.does(Act::Message(0))?;
    let (to, id) = (desk.open().m.to.clone(), desk.open().m.id);
    desk.read()?;
    assert!(desk.mails.text(&to, id).is_some());
    desk.t.bar.quick_back();
    desk.tell()?;
    desk.turn()?;
    assert!(desk.mails.text(&to, id).is_none() && desk.t.bar.quick.mail.open.is_none() && desk.page() == Page::List && desk.t.bar.viewing());
    desk.does(Act::Message(0))?;
    desk.read()?;
    desk.t.bar.open(None)?;
    desk.turn()?;
    assert!(desk.mails.text(&to, id).is_none() && desk.t.bar.quick.mail.open.is_none() && desk.t.bar.quick.mail.told.is_none());
    Ok(())
}

/// From one to the next, up to the ends of the list; and each kind of message there is.
#[test]
fn the_messages_at_its_sides_are_a_click_away() -> Result<()> {
    let mut desk = islands(&["vera@gmail.com"])?;
    desk.wait()?;
    desk.does(Act::Message(0))?;
    assert!(!desk.has(Act::Step(false)) && desk.has(Act::Step(true)));
    let place = at(&desk.t.bar, Spot::Mail(Act::Step(true)));
    let (mut seen, mut failed) = (1, 0);
    while desk.has(Act::Step(true)) {
        desk.does(Act::Step(true))?;
        seen += 1;
        assert!(at(&desk.t.bar, Spot::Mail(Act::Step(true))).is_none_or(|now| Some(now) == place));
        // (One of each kind.)
        if seen <= 6 {
            desk.read()?;
            desk.keep(&format!("message-{seen}"))?;
            if desk.has(Act::Retry) {
                failed += 1;
                desk.does(Act::Retry)?;
                assert!(desk.open().came.is_none() && !desk.has(Act::Retry));
            }
        }
    }
    assert!(seen == 10 && desk.has(Act::Step(false)) && failed <= 1);
    Ok(())
}

/// The panel has a ceiling, stays as high as the list has been, and back the list is where it was.
#[test]
fn it_is_no_higher_than_it_should_and_does_not_jump() -> Result<()> {
    let mut desk = islands(&TWO)?;
    desk.wait()?;
    let high = |desk: &Desk| desk.t.bar.panel_at(Panel::Quick).h;
    assert_eq!(high(&desk), HIGH);
    let down = |desk: &Desk| desk.t.bar.quick.body.as_ref().unwrap().roll.to();
    let panel = desk.t.bar.panel_at(Panel::Quick);
    assert!(desk.t.bar.quick_rolls(&desk.t.painter, (panel.x + 180.0, panel.y + 300.0), -4.0)?);
    let was = down(&desk);
    assert!(was > 0.0);
    let n = (0..MOST).find(|n| desk.has(Act::Message(n + 2)) && !desk.has(Act::Message(0))).unwrap() + 3;
    desk.does(Act::Message(n))?;
    desk.keep("opening")?;
    assert_eq!((high(&desk), down(&desk)), (HIGH, 0.0));
    desk.read()?;
    assert_eq!(high(&desk), HIGH);
    desk.t.bar.quick_back();
    desk.tell()?;
    desk.keep("back")?;
    assert_eq!((high(&desk), down(&desk)), (HIGH, was));
    // One that is out of sight is brought into it.
    desk.does(Act::Message(n))?;
    (0..8).try_for_each(|_| desk.does(Act::Step(true)).map(drop))?;
    desk.t.bar.quick_back();
    desk.tell()?;
    assert!(down(&desk) > was && desk.has(Act::Message(n + 8)));
    for act in [Act::Which(Which::Unread), Act::Boxes, Act::New] {
        desk.does(act)?;
        assert_eq!(high(&desk), HIGH, "{act:?}");
    }
    Ok(())
}

/// Who, and the beginning of the subject, are the row's own on their way to the page and back.
#[test]
fn what_is_in_the_row_and_on_the_page_goes_from_one_to_the_other() -> Result<()> {
    let mut desk = islands(&["vera@gmail.com"])?;
    desk.wait()?;
    let row = |desk: &Desk| desk.t.bar.quick.body.as_ref().unwrap().parts().iter().find(|p| matches!(p.key, Key::Mail(Bit::Message(_)))).map(|p| p.at).unwrap();
    let at = row(&desk);
    desk.does(Act::Message(0))?;
    let parts = desk.t.bar.quick.body.as_ref().unwrap().parts();
    let on_page = parts.iter().filter(|p| matches!(p.key, Key::Mail(Bit::Round(_) | Bit::From(_) | Bit::About(_, true)))).count();
    assert_eq!(on_page, 3);
    let places = desk.t.bar.mail_places(at)?;
    // As big there as here, once made smaller.
    assert!((places[0].h - FACE * LESS[0]).abs() < 0.01);
    desk.t.bar.quick_back();
    desk.tell()?;
    assert_eq!(row(&desk), at);
    Ok(())
}

#[test]
fn a_long_text_is_in_parts_and_none_of_it_is_lost() {
    let long = format!("{}\n\n{}\n{}", "word ".repeat(700), "a line\n\n".repeat(100), "ñ".repeat(2 * TOGETHER.0 + 7));
    let parts = in_parts(&long);
    let plain = |text: &str| text.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    assert_eq!(plain(&parts.concat()), plain(&long));
    assert!(parts.iter().all(|part| part.chars().count() <= TOGETHER.0 && part.matches('\n').count() <= TOGETHER.1));
    assert_eq!((in_parts(""), in_parts("a\nb")), (vec![], vec!["a\nb"]));
}

#[test]
fn a_files_size_is_told_short() {
    assert_eq!([0, 5, 84_000].map(size), ["1 KB", "1 KB", "82 KB"]);
    assert!(size(3 << 20).starts_with('3') && size(3 << 20).ends_with("0 MB"));
}

/// Told again with nothing new nothing is painted, and what is in both lists is only moved.
#[test]
fn only_what_is_other_is_painted() -> Result<()> {
    let mut desk = islands(&TWO)?;
    desk.wait()?;
    let news = |desk: &Desk| desk.t.bar.quick.body.as_ref().unwrap().parts().iter().filter(|p| p.new && matches!(p.key, Key::Mail(Bit::Message(_)))).count();
    desk.tell()?;
    assert_eq!(news(&desk), 0);
    desk.does(Act::Which(Which::Unread))?;
    // (Those from before the last ones, which are only here.)
    assert!(news(&desk) < 4, "{}", news(&desk));
    assert_eq!(desk.t.bar.quick.mail.count().as_deref(), Some("8"));
    Ok(())
}

/// It is read by itself only while its number shows, and at once as its view opens.
#[test]
fn nothing_is_read_unless_something_shows_it() -> Result<()> {
    let mut chosen = chosen(Look::Islands, Edge::Bottom, &TWO);
    let mut mails = Mail::watch(&mut chosen, false, false, |_| {});
    let mut t = Shot::on(chosen.clone(), 1.0, (1000, 1000))?;
    let (mut seen, busy) = (Seen::default(), |mails: &Mail| mails.boxes().iter().filter(|k| k.busy).count());
    assert!(!look(std::slice::from_ref(&t.bar), &mut mails, &mut seen) && busy(&mails) == 0);
    t.bar.open(Some(Panel::Quick))?;
    tell(&mut t, 0)?;
    assert!(look(std::slice::from_ref(&t.bar), &mut mails, &mut seen) && busy(&mails) == 2 && seen.counts);
    t.bar.quick_view(Tile::Sound);
    tell(&mut t, 0)?;
    look(std::slice::from_ref(&t.bar), &mut mails, &mut seen);
    assert!(!seen.counts && !seen.views);
    // Without its tile the panel has nothing of it.
    t.bar.quick_back();
    t.bar.set(&Settings { quick_small: vec![Tile::Quiet], ..chosen })?;
    look(std::slice::from_ref(&t.bar), &mut mails, &mut seen);
    assert!(!seen.counts);
    Ok(())
}

#[test]
fn a_day_is_called_as_one_calls_it() {
    crate::lang::choose(Language::En);
    let of = |year, month, day| SYSTEMTIME { wYear: year, wMonth: month, wDay: day, ..Default::default() };
    let today = Date { year: 2026, month: 12, day: 27 };
    assert_eq!([of(2026, 12, 27), of(2026, 12, 26)].map(|at| called(&at, today)), ["Today", "Yesterday"]);
    assert!(called(&of(2025, 3, 4), today).contains("2025") && !called(&of(2026, 3, 4), today).contains("2026"));
    assert_eq!([0, 99, 100].map(many), ["0", "99", "99+"]);
}

/// Every page, on each look, edge and size; on a low screen it rolls.
#[test]
fn every_page_is_on_the_screen() -> Result<()> {
    for (look, position, scale, size) in [
        (Look::Islands, Edge::Bottom, 1.0, (1000, 600)),
        (Look::Base, Edge::Bottom, 1.25, (1300, 750)),
        (Look::Islands, Edge::Top, 1.5, (1500, 900)),
        (Look::Base, Edge::Left, 1.0, (1000, 520)),
        (Look::Islands, Edge::Right, 1.25, (1300, 750)),
    ] {
        let name = format!("{look:?}-{position:?}-{}", scale * 100.0);
        let mut desk = Desk::new(look, position, scale, size, &["vera@gmail.com", "offline@example.org"])?;
        desk.keep(&format!("{name}-reading"))?;
        desk.wait()?;
        desk.keep(&format!("{name}-list"))?;
        let panel = desk.t.bar.panel_at(Panel::Quick);
        assert!(panel.y >= 0.0 && panel.y + panel.h <= size.1 as f32 && panel.x >= 0.0 && panel.x + panel.w <= size.0 as f32, "{name}: {panel:?}");
        // (The lists stay while the messages roll.)
        let middle = (panel.x + panel.w / 2.0, panel.y + panel.h / 2.0);
        assert!(desk.t.bar.quick_rolls(&desk.t.painter, middle, -40.0)? && desk.has(Act::Which(Which::Unread)) && !desk.has(Act::Message(0)));
        desk.t.bar.quick_is_sound("rolled");
        desk.keep(&format!("{name}-rolled"))?;
        desk.does(Act::Which(Which::Unread))?;
        assert!(desk.has(Act::Message(0)), "another list begins at its top");
        desk.keep(&format!("{name}-unread"))?;
        desk.does(Act::Message(1))?;
        desk.read()?;
        desk.keep(&format!("{name}-message"))?;
        desk.t.bar.quick_back();
        desk.does(Act::Boxes)?;
        desk.keep(&format!("{name}-boxes"))?;
        desk.does(Act::New)?;
        desk.types("vera@gmx.es")?;
        desk.does(Act::Go)?;
        desk.keep(&format!("{name}-add"))?;
        // And its tile says how many are unread.
        desk.t.bar.quick_back();
        desk.t.bar.quick_back();
        desk.t.bar.quick_back();
        desk.tell()?;
        assert!(has(&desk.t.bar, Spot::Tile(Tile::Mail)));
        desk.keep(&format!("{name}-tile"))?;
    }
    Ok(())
}

/// Locked there is nothing but what opens it, and open it is as ever. The panel waits while Windows asks.
#[test]
fn it_is_locked_and_opened() -> Result<()> {
    for (look, edge) in [(Look::Islands, Edge::Bottom), (Look::Base, Edge::Top)] {
        let mut desk = Desk::new(look, edge, 1.0, (1000, 1000), &TWO)?;
        desk.wait()?;
        desk.keep(&format!("lock-before-{look:?}"))?;
        desk.does(Act::Boxes)?;
        assert!(desk.has(Act::Lock(Turn::On)) && !desk.has(Act::Lock(Turn::Shut)) && !desk.t.bar.mail_waits());
        desk.keep(&format!("lock-off-{look:?}"))?;
        desk.does(Act::Lock(Turn::On))?;
        assert!(desk.t.bar.mail_waits());
        desk.wait()?;
        assert!(desk.page() == Page::Boxes && desk.has(Act::Lock(Turn::Off)) && desk.has(Act::Lock(Turn::Shut)) && !desk.t.bar.mail_waits());
        desk.keep(&format!("lock-on-{look:?}"))?;
        assert!(desk.mails.unread() > 0);
        desk.does(Act::Lock(Turn::Shut))?;
        desk.wait()?;
        assert!(desk.page() == Page::Locked && desk.mails.unread() == 0 && desk.mails.boxes().iter().all(|kept| kept.inbox.is_none()));
        assert!(desk.has(Act::Lock(Turn::Open)) && !desk.has(Act::Boxes) && !desk.has(Act::Again) && !desk.has(Act::Message(0)));
        desk.does(Act::Again)?;
        assert!(desk.mails.boxes().iter().all(|kept| !kept.busy), "nothing is read");
        desk.keep(&format!("locked-{look:?}"))?;
        desk.t.bar.quick_back();
        desk.tell()?;
        assert!(!desk.t.bar.viewing());
        desk.keep(&format!("locked-tile-{look:?}"))?;
        desk.t.bar.quick_view(Tile::Mail);
        desk.tell()?;
        desk.does(Act::Lock(Turn::Open))?;
        desk.wait()?;
        assert!(desk.page() == Page::List && desk.has(Act::Message(0)) && desk.has(Act::Boxes));
        desk.does(Act::Boxes)?;
        desk.does(Act::Lock(Turn::Off))?;
        desk.wait()?;
        assert!(desk.has(Act::Lock(Turn::On)) && !desk.has(Act::Lock(Turn::Shut)));
    }
    Ok(())
}

/// Every word has the room it takes, in each language: what goes in one line, and what goes in several.
#[test]
fn no_word_is_cut() -> Result<()> {
    let desk = islands(&TWO)?;
    let bar = &desk.t.bar;
    let (_, wide) = bar.form_inside();
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        let fails = [Fail::Address, Fail::Server, Fail::Microsoft, Fail::SignIn, Fail::Denied, Fail::Shut, Fail::NoServer, Fail::Offline, Fail::Untrusted, Fail::Rejected, Fail::Busy, Fail::Unexpected, Fail::NotKept, Fail::Gone];
        for fail in fails {
            // (As in the narrowest place, under a mailbox's address.)
            assert!(crate::lang::fits(why(fail), bar.dim.high(why(fail), wide - 72.0, 9)?, bar.dim.high("0", wide, 1)? * 4.0 + 1.0), "{}", why(fail));
        }
        for provider in &PROVIDERS {
            let name = provider.name;
            let opens = crate::say(format!("Open the {name} page"), format!("Abrir la página de {name}"));
            assert!(crate::lang::fits(&opens, bar.face.measure(&opens)?.0, wide - 24.0), "{opens}");
            assert!(bar.face.measure(name)?.0 + 32.0 + 11.0 + GAP + 5.0 * STEP + 24.0 <= bar.form_room().1, "{name}");
        }
        let hints = [crate::say("Your e-mail address", "Tu dirección de correo"), crate::say("Its server, like imap.example.com", "Su servidor, como imap.ejemplo.com"), crate::say("Paste the password here", "Pega aquí la contraseña")];
        let lock = crate::say("Lock with Windows Hello", "Bloquear con Windows Hello");
        assert!(crate::lang::fits(lock, bar.face.measure(lock)?.0, wide - SWITCH.0 - 12.0), "{lock}");
        for button in [crate::say("Lock now", "Bloquear ahora"), crate::say("Take the lock off", "Quitar el bloqueo"), crate::say("Sign in with Microsoft", "Iniciar sesión con Microsoft"), crate::say("Waiting for Microsoft…", "Esperando a Microsoft…")] {
            assert!(crate::lang::fits(button, bar.face.measure(button)?.0, wide - 24.0), "{button}");
        }
        for hint in hints {
            assert!(crate::lang::fits(hint, bar.face.measure(hint)?.0, wide - 52.0), "{hint}");
        }
        let title = crate::say("Add a mailbox", "Añadir un buzón");
        assert!(crate::lang::fits(title, bar.title.measure(title)?.0 + SIGN + 30.0 + 2.0 * NEAR + 38.0, wide), "{title}");
    }
    crate::lang::choose(Language::En);
    Ok(())
}
