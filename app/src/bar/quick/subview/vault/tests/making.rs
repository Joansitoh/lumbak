//! The page that makes a new password, a phrase or a name.
use super::super::making::{Count, Set, recipe};
use super::*;
use lumbak_core::vault::make::{BETWEEN, Name, Recipe, What};

fn made(p: &mut Trial) -> String { p.desk().made.as_ref().map_or(String::new(), |made| made.0.text().into()) }

fn sets(p: &mut Trial, set: Set) -> Result<String> {
    p.does(Act::Set(set))?;
    Ok(made(p))
}

#[test]
fn each_choice_makes_another_one_and_all_of_them_are_kept() -> Result<()> {
    let mut p = fake("open")?;
    p.does(Act::Make)?;
    let first = made(&mut p);
    assert!(first.len() == 20 && p.has(Act::CopyMade) && p.has(Act::Set(Set::Long)));
    p.does(Act::Another)?;
    assert!(made(&mut p) != first && made(&mut p).len() == 20);
    // The kinds; and the last one stays.
    for kind in [0, 1, 3] {
        sets(&mut p, Set::Kind(kind))?;
    }
    assert!(made(&mut p).bytes().all(|c| c.is_ascii_digit()) && !p.has(Act::Set(Set::More(Count::Symbols, true))));
    let digits = made(&mut p);
    assert_eq!(sets(&mut p, Set::Kind(2))?, digits);
    // One more and one less, by the keys too, and as far as the line goes.
    assert_eq!([sets(&mut p, Set::More(Count::Long, true))?.len(), sets(&mut p, Set::More(Count::Long, false))?.len()], [21, 20]);
    p.key(0x27)?;
    assert_eq!(made(&mut p).len(), 21);
    for (part, long) in [(0.0, 5), (1.0, 128)] {
        p.desk().slides(part);
        assert_eq!(made(&mut p).len(), long);
    }
    // Held with the pointer, it goes with it.
    let at = p.t.bar.quick_spot(Spot::Vault(Act::Set(Set::Long))).unwrap();
    p.t.bar.grab(at.x + 1.0, at.y + at.h / 2.0)?;
    assert_eq!(made(&mut p).len(), 5);
    p.t.bar.drag(at.x + at.w * 2.0, 0.0)?;
    assert!(made(&mut p).len() == 128 && p.t.bar.drop_slider()?);
    // What was copied is that one, and not the one after; and none is another till it is asked for.
    p.does(Act::CopyMade)?;
    let was = made(&mut p);
    assert!(p.desk().copied.is_some() && made(&mut p) == was);
    p.does(Act::Another)?;
    assert!(p.desk().copied.is_none());
    // What is remembered is how, once the page is left, and nothing of what came out.
    assert!(p.turn()?.recipe.is_none());
    p.does(Act::Back)?;
    p.does(Act::Make)?;
    sets(&mut p, Set::What(What::Phrase))?;
    p.t.bar.vault_does(Act::Back, &mut *p.vaults);
    let line = p.turn()?.recipe.unwrap();
    assert!(p.turn()?.recipe.is_none() && p.desk().made.is_none());
    assert!(Recipe::read(&line) == recipe() && recipe().long == 128 && recipe().what == What::Phrase && line.len() < 60, "{line}");
    Ok(())
}

#[test]
fn a_name_is_made_of_what_the_user_writes_and_that_is_not_remembered() -> Result<()> {
    let mut p = fake("open")?;
    p.does(Act::Make)?;
    let word = sets(&mut p, Set::What(What::Name))?;
    assert!(!word.is_empty() && p.desk().slots().is_empty());
    // With no address there is none to copy.
    sets(&mut p, Set::Name(Name::Plus))?;
    assert!(made(&mut p).is_empty() && !p.has(Act::CopyMade) && p.desk().slots() == [Slot::Address]);
    p.types("vera@example.com")?;
    assert!(made(&mut p).starts_with("vera+") && made(&mut p).ends_with("@example.com") && p.has(Act::CopyMade));
    sets(&mut p, Set::Name(Name::Any))?;
    p.types("example.org")?;
    assert!(made(&mut p).ends_with("@example.org"));
    p.does(Act::CopyMade)?;
    assert!(p.desk().copied.is_some_and(|copied| !copied.hides));
    assert!(!recipe().line().contains("example") && !recipe().line().contains('@'));
    p.desk().shut();
    assert!(p.desk().address.text().is_empty() && p.desk().domain.text().is_empty());
    Ok(())
}

/// For somebody to look at, in each look; and that no key goes from under the pointer as it gets longer, on a bar at the bottom.
#[test]
fn it_is_seen_in_each_way() -> Result<()> {
    for (look, edge, sized, named) in [(Look::Islands, Edge::Bottom, TALL, "make"), (Look::Base, Edge::Bottom, (1.5, (1366, 1100)), "make-base"), (Look::Islands, Edge::Left, (1.5, (1366, 768)), "make-small")] {
        remembered(Recipe::default());
        let mut p = Trial::new(look, edge, sized, Box::new(Fake::new("open", 40)), named)?;
        p.does(Act::Make)?;
        p.keep("1-password")?;
        let key = Spot::Vault(Act::Set(Set::More(Count::Long, true)));
        let at = p.t.bar.quick_spot(key).map(|at| at.y);
        p.desk().slides(1.0);
        p.tell()?;
        if edge == Edge::Bottom {
            assert_eq!(p.t.bar.quick_spot(key).map(|at| at.y), at);
        }
        p.keep("2-longest")?;
        p.desk().slides(0.0);
        sets(&mut p, Set::Kind(3))?;
        sets(&mut p, Set::Kind(0))?;
        p.keep("3-weak")?;
        sets(&mut p, Set::What(What::Phrase))?;
        p.keep("4-phrase")?;
        sets(&mut p, Set::Between(BETWEEN.len() - 1))?;
        (0..6).try_for_each(|_| sets(&mut p, Set::More(Count::Words, true)).map(drop))?;
        p.keep("5-long-phrase")?;
        sets(&mut p, Set::What(What::Name))?;
        p.keep("6-name")?;
        sets(&mut p, Set::Name(Name::Plus))?;
        p.keep("7-no-address")?;
        p.types("vera.montes@example.com")?;
        p.keep("8-plus")?;
        sets(&mut p, Set::Name(Name::Any))?;
        p.types("example.com")?;
        p.does(Act::CopyMade)?;
        p.keep("9-domain-copied")?;
    }
    Ok(())
}

fn remembered(recipe: Recipe) { super::super::making::remember(recipe); }
