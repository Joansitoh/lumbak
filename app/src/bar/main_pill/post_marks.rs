//! For tests: new mail with the mark of its provider, everywhere a notification has its sender's icon.
use crate::bar::seen::{Seen, looked_at};
use crate::bar::*;
use lumbak_core::mail::marks;
use lumbak_core::month::Date;
use lumbak_core::pill::{Greeting, Notification};
use lumbak_core::settings::{Look, News, Settings};
use lumbak_core::toast::{Button, Extra, Go, Tone};
use lumbak_platform::notes::Note;
use std::time::{Duration, Instant, SystemTime};

const SENDERS: [&str; 5] = ["mail:Gmail", "mail:Outlook", "mail:iCloud", "mail:Yahoo", marks::ANY];
const REST: [&str; 6] = ["mail:AOL", "mail:Fastmail", "mail:Zoho", "mail:GMX", "mail:WEB.DE", "mail:mail.com"];
const SCREEN: (i32, i32) = (1400, 1000);

/// What was asked for is read, as the loop does.
fn fetched(t: &mut Seen) {
    t.icons.fetch(|| {});
    let until = Instant::now() + Duration::from_secs(20);
    while !t.icons.asked.is_empty() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(2));
        t.icons.arrived();
    }
    assert!(t.icons.asked.is_empty());
}

fn extra() -> Extra {
    Extra { buttons: crate::feeds::mail::keys().map(|label| Button { label: label.into(), go: Go::App(String::new()), tone: Tone::Plain }).into(), ..Extra::default() }
}

fn held(senders: &[&str], apart: bool) -> Vec<Note> {
    let note = |(n, app): (usize, &&str)| Note { id: 90 - n as u32, app: app.to_string(), app_name: if apart { format!("Mail {n}") } else { "Mail".into() }, title: "Vera Montes".into(), text: "Lunch on Friday?".into(), when: SystemTime::now(), extra: Arc::new(extra()) };
    senders.iter().enumerate().map(note).collect()
}

/// In the panel of the notifications, its own.
fn list(t: &mut Seen, notes: &[Note]) -> Result<()> {
    let all: Vec<home::Noted> = notes.iter().map(|n| (n.id, &n.app[..], &n.title[..], &n.text[..], &*n.extra, n.sender(), n.when)).collect();
    let from: Vec<&str> = notes.iter().map(|n| &n.app[..]).collect();
    t.bar.heard(&t.painter, &mut t.icons, &from, notes.len())?;
    let home = Home { among: None, greeting: "Hello", date: "Today", time: "12:34", today: Date { year: 2026, month: 12, day: 29 }, shown: (2026, 12), month: "December 2026", days: ["M", "T", "W", "T", "F", "S", "S"], track: None, cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &all, quiet: Some(false), off: None, volume: None };
    t.bar.aside(&t.painter, Panel::Widget(Widget::Notes), &home, &mut t.icons)
}

/// They are read as an app's icon is, whole and at the size asked, and each is its own.
#[test]
fn a_mark_is_read_as_an_icon() -> Result<()> {
    let mut t = Seen::on(Settings::default(), 1.0, SCREEN)?;
    for sender in SENDERS.iter().chain(&REST) {
        t.icons.get(sender, 16);
        t.icons.get(sender, 44);
    }
    fetched(&mut t);
    for sender in SENDERS.iter().chain(&REST) {
        for side in [16, 44] {
            let icon = t.icons.get(sender, side).unwrap();
            assert!((icon.w, icon.h) == (side, side) && icon.bgra.chunks(4).filter(|px| px[3] == 255).count() as u32 > side * side / 4, "{sender} {side}");
        }
    }
    assert!(!own_icons::same(t.icons.have[&(SENDERS[0].into(), 44, false)].as_ref(), t.icons.have[&(marks::ANY.into(), 44, false)].as_ref()));
    Ok(())
}

#[test]
fn pictures_of_new_mail_at_100() -> Result<()> { pictures(1.0, 100) }

#[test]
fn pictures_of_new_mail_at_150() -> Result<()> { pictures(1.5, 150) }

/// To be looked at (`LUMBAK_SHOTS`).
fn pictures(scale: f32, percent: u32) -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    for (n, sender) in SENDERS.iter().enumerate() {
        let chosen = Settings { notifications: News::Own, ..Settings::default() };
        let mut t = Seen::on(chosen, scale, SCREEN)?;
        t.bar.say(&Face::Idle(Greeting::Morning), &mut t.icons, None)?;
        t.bar.know(sender, &mut t.icons);
        fetched(&mut t);
        let mut one = Notification { id: 7, title: "Vera Montes".into(), text: "Lunch on Friday?".into(), sender: sender.to_string(), call: false, code: None };
        t.bar.say(&Face::Notification(one.clone()), &mut t.icons, None)?;
        looked_at(&t, &format!("mark-{percent}-pill-{n}"))?;
        for code in [None, Some("482913".to_string())] {
            let name = if code.is_some() { "code" } else { "card" };
            one.code = code;
            t.bar.notice(&t.painter, Some(&Notice { note: &one, name: "Mail", extra: Some(&extra()), more: 0, until: None }), &mut t.icons)?;
            looked_at(&t, &format!("mark-{percent}-{name}-{n}"))?;
        }
    }
    for (name, senders, apart) in [("list", &SENDERS[..], true), ("rest", &REST[..], true), ("stack", &SENDERS[..], false)] {
        for look in [Look::Islands, Look::Base] {
            let mut t = Seen::on(Settings { look, notifications: News::Own, ..Settings::default() }, scale, SCREEN)?;
            t.bar.say(&Face::Idle(Greeting::Morning), &mut t.icons, None)?;
            let notes = held(senders, apart);
            list(&mut t, &notes)?;
            fetched(&mut t);
            list(&mut t, &notes)?;
            t.bar.open(Some(Panel::Widget(Widget::Notes)))?;
            list(&mut t, &notes)?;
            fetched(&mut t);
            list(&mut t, &notes)?;
            looked_at(&t, &format!("mark-{percent}-{name}-{look:?}"))?;
            if name == "stack" {
                t.bar.unfold_app(notes[0].id);
                list(&mut t, &notes)?;
                looked_at(&t, &format!("mark-{percent}-unfolded-{look:?}"))?;
            }
        }
        for look in [Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista] {
            let mut t = Seen::on(Settings { look, ..Settings::default() }, scale, SCREEN)?;
            let notes = held(senders, apart);
            t.bar.open(Some(Panel::Notes))?;
            t.bar.notes(&t.painter, &notes, &mut t.icons)?;
            fetched(&mut t);
            t.bar.notes(&t.painter, &notes, &mut t.icons)?;
            looked_at(&t, &format!("mark-{percent}-{name}-{look:?}"))?;
        }
    }
    Ok(())
}
