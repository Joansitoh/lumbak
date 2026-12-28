//! The menu of an entry: what it has and nothing else, and what each thing does.
use super::*;
use crate::bar::{Act as Item, Hit};

/// What the menu there offers.
fn asked(p: &mut Trial, beneath: Option<Hit>, point: Option<(f32, f32)>) -> Result<Vec<Act>> {
    p.t.bar.menu_away()?;
    p.t.bar.vault_menu(&p.t.engine, &p.t.painter, beneath, point)?;
    p.tell()?;
    Ok(p.t.bar.acts().into_iter().filter_map(|(act, _)| if let Item::Vault(act) = act { Some(act) } else { None }).collect())
}

fn row(p: &mut Trial, name: &str) -> Hit {
    let desk = p.desk();
    let n = desk.found.iter().position(|found| desk.entry(found.1).unwrap().name.starts_with(name)).unwrap();
    Hit::Quick(Spot::Vault(Act::Row(n)), 0.5)
}

/// It is chosen as the loop does it.
fn chooses(p: &mut Trial, act: Act) -> Result<Asked> {
    p.t.bar.menu_away()?;
    p.does(act)
}

const THERE: Option<(f32, f32)> = Some((700.0, 700.0));

#[test]
fn the_menu_has_what_the_entry_has() -> Result<()> {
    let mut p = Trial::new(Look::Islands, Edge::Bottom, TALL, Box::new(Fake::new("open", 40)), "menu")?;
    let fields = |acts: &[Act]| acts.iter().filter_map(|act| if let Act::Take(_, field) = act { Some(*field) } else { None }).collect::<Vec<_>>();
    let sites = |acts: &[Act]| acts.iter().filter(|act| matches!(act, Act::Visit(..))).count();
    let sees = |acts: &[Act]| acts.iter().any(|act| matches!(act, Act::See(_)));
    let on = row(&mut p, "Aurora");
    let acts = asked(&mut p, Some(on), THERE)?;
    assert!(fields(&acts) == [Field::User, Field::Password, Field::Code, Field::Notes] && sites(&acts) == 1 && sees(&acts));
    p.keep("row")?;
    // Chosen, it does that to that entry, wherever the list is by now; and the panel is where it was.
    p.types("garden")?;
    chooses(&mut p, acts[1])?;
    assert!(p.desk().copied.is_some_and(|copied| copied.field == Field::Password && matches!(acts[1], Act::Take(at, _) if copied.tag == Some(at.tag))) && p.page() == Page::List);
    assert!(matches!(chooses(&mut p, *acts.iter().find(|act| matches!(act, Act::Visit(..))).unwrap())?, Asked::Web(page) if page.starts_with("https://aurora-bank.example.com")));
    while !p.desk().query.text().is_empty() {
        p.types("\u{8}")?;
    }
    // One with things of its own, hidden or not; one that isn't of a website; and one that can't be read has only its page.
    let on = row(&mut p, "Dentist");
    assert_eq!(fields(&asked(&mut p, Some(on), THERE)?)[2..], [Field::Extra(0), Field::Extra(1)]);
    p.keep("extras")?;
    let on = row(&mut p, "Blue card");
    let acts = asked(&mut p, Some(on), THERE)?;
    assert!(fields(&acts) == [0, 1, 2].map(Field::Extra) && sites(&acts) == 0);
    let on = row(&mut p, "Something newer");
    let acts = asked(&mut p, Some(on), THERE)?;
    assert!(matches!(acts[..], [Act::See(_)]));
    // On its own page, anywhere in it, and with the keyboard; there it is seen already.
    chooses(&mut p, acts[0])?;
    p.opens("Aurora")?;
    for (beneath, point) in [(Some(Hit::System), THERE), (None, None)] {
        let acts = asked(&mut p, beneath, point)?;
        assert!(fields(&acts).len() == 4 && !sees(&acts));
    }
    p.keep("page")?;
    // Between two rows, and on a page that isn't of one, it isn't ours.
    p.t.bar.menu_away()?;
    p.does(Act::Back)?;
    assert!(!p.t.bar.vault_menu(&p.t.engine, &p.t.painter, Some(Hit::System), THERE)?);
    p.does(Act::Make)?;
    assert!(!p.t.bar.vault_menu(&p.t.engine, &p.t.painter, None, None)?);
    Ok(())
}

#[test]
fn the_menu_asks_for_the_master_password_as_the_page_does() -> Result<()> {
    let mut p = fake("open")?;
    let on = row(&mut p, "Mountain");
    let acts = asked(&mut p, Some(on), THERE)?;
    let password = *acts.iter().find(|act| matches!(act, Act::Take(_, Field::Password))).unwrap();
    // (What it has of its own isn't told before.)
    assert!(acts.iter().all(|act| !matches!(act, Act::Take(_, Field::Extra(_) | Field::Notes))));
    chooses(&mut p, password)?;
    assert!(p.page() == Page::Item && p.desk().barred() && p.desk().copied.is_none());
    // From its own page too; and once it is that, it is copied.
    let acts = asked(&mut p, Some(Hit::System), THERE)?;
    chooses(&mut p, *acts.iter().find(|act| matches!(act, Act::Take(_, Field::Password))).unwrap())?;
    assert!(p.desk().barred() && p.desk().copied.is_none());
    p.types("demo")?;
    p.does(Act::Go)?;
    p.comes()?;
    assert!(!p.desk().barred() && p.desk().copied.is_some_and(|copied| copied.field == Field::Password));
    Ok(())
}

#[test]
fn a_vault_that_locks_takes_its_menu() -> Result<()> {
    let mut p = fake("open")?;
    let on = row(&mut p, "Aurora");
    let acts = asked(&mut p, Some(on), THERE)?;
    assert!(p.t.bar.menu_shown());
    p.vaults.asks(1, Ask::Lock, None);
    p.tell()?;
    assert!(!p.t.bar.menu_shown());
    // And one chosen in the last moment does nothing.
    assert!(matches!(p.does(acts[1])?, Asked::Nothing) && p.desk().copied.is_none() && p.desk().open.is_none());
    Ok(())
}
