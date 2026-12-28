//! The passwords seen bigger: what is in each column, and what stays where it is.
use super::super::wide::{Cols, FIRST, LAST};
use super::*;
use lumbak_core::vault::find::Only;

const ROOMY: (f32, (i32, i32)) = (1.0, (1200, 1000));

fn arrow(p: &Trial) -> Shape { p.t.bar.quick_spot(Spot::Vault(Act::Wide)).expect("it can't be made bigger") }

fn cols(p: &Trial) -> Cols { p.t.bar.quick.vault.cols }

/// What makes it bigger makes it small again from the same point of the screen, on each edge.
#[test]
fn its_arrow_never_goes_from_under_the_pointer() -> Result<()> {
    for (edge, look) in [(Edge::Bottom, Look::Islands), (Edge::Top, Look::Islands), (Edge::Left, Look::Islands), (Edge::Right, Look::Islands), (Edge::Bottom, Look::Base)] {
        for page in [Act::Back, Act::Row(3), Act::Make] {
            let mut p = Trial::new(look, edge, (1.0, (1400, 1000)), Box::new(Fake::new("open", 40)), "")?;
            if page != Act::Back {
                p.does(page)?;
            }
            let was = arrow(&p);
            p.does(Act::Wide)?;
            assert_eq!((cols(&p), arrow(&p)), (Cols::Three, was), "{edge:?} {look:?} {page:?}");
            assert_eq!(p.t.bar.quick.size.0, 900.0);
            p.does(Act::Wide)?;
            assert_eq!((cols(&p), arrow(&p)), (Cols::One, was), "{edge:?} {look:?} {page:?}");
        }
    }
    Ok(())
}

/// As much as there is room for: the three, the shelves and one more, or no way to make it bigger.
#[test]
fn it_has_as_many_columns_as_there_is_room_for() -> Result<()> {
    for (scale, size, are) in [(1.0, (1366, 768), Cols::Three), (1.25, (1366, 768), Cols::Three), (1.5, (1366, 768), Cols::Two), (1.5, (1920, 1080), Cols::Three), (2.0, (1920, 1080), Cols::Three), (2.0, (1080, 1920), Cols::One)] {
        let mut p = Trial::new(Look::Islands, Edge::Bottom, (scale, size), Box::new(Fake::new("open", 40)), "")?;
        assert_eq!(p.has(Act::Wide), are != Cols::One, "{scale} {size:?}");
        if are != Cols::One {
            p.does(Act::Wide)?;
            assert_eq!(cols(&p), are, "{scale} {size:?}");
            let at = p.t.bar.panel_at(Panel::Quick);
            assert!(at.x >= 0.0 && at.x + at.w <= size.0 as f32, "{scale} {size:?} {at:?}");
        }
    }
    Ok(())
}

#[test]
fn what_is_on_a_shelf_is_listed_and_the_entry_is_seen_beside_it() -> Result<()> {
    let mut p = Trial::new(Look::Islands, Edge::Bottom, ROOMY, Box::new(Fake::new("open", 40)), "")?;
    let shelf = |p: &mut Trial, name: &str| {
        let desk = p.desk();
        *desk.shelves.iter().find(|shelf| shelf.at.is_some_and(|(vault, at)| desk.held(vault).unwrap().places()[at].name == name)).unwrap()
    };
    p.does(Act::Row(2))?;
    p.does(Act::Wide)?;
    // The entry stays, in its own column, with the list and the search beside it.
    let open = p.desk().open.map(|open| open.at.tag);
    assert!(p.page() == Page::Item && open.is_some() && p.has(Act::Row(0)) && p.has(Act::Slot(Slot::Search)) && p.has(Act::Copy(Field::Password)));
    let boats = shelf(&mut p, "Boats");
    p.does(Act::Shelf(boats.only))?;
    assert!(p.desk().found.len() == boats.many && boats.many > 0 && p.desk().open.map(|open| open.at.tag) == open);
    let desk = p.desk();
    assert!(desk.found.iter().all(|found| desk.entry(found.1).unwrap().places.contains(&5)));
    // Another one takes its place.
    p.does(Act::Row(1))?;
    assert!(p.page() == Page::Item && p.desk().open.map(|open| open.at.tag) != open);
    // What is typed goes to the search, within that shelf; and one with none says so.
    p.types("zz")?;
    assert!(p.page() == Page::List && p.desk().query.text() == "zz" && p.desk().found.is_empty());
    p.does(Act::Shelf(Only::All))?;
    p.types("\u{8}\u{8}")?;
    assert!(p.desk().found.len() == 40);
    let old = shelf(&mut p, "Old things");
    p.does(Act::Shelf(old.only))?;
    assert!(old.many == 0 && p.desk().found.is_empty());
    // Small again, it has them all.
    p.does(Act::Wide)?;
    assert!(p.desk().only == Only::All && p.desk().found.len() == 40 && p.t.bar.quick.sides.iter().all(Option::is_none));
    Ok(())
}

/// Locked, nothing is left of the shelves nor of what they were called, and there is only what opens it; opened again, it is as big as it was.
#[test]
fn a_vault_that_locks_takes_its_shelves() -> Result<()> {
    let mut p = Trial::new(Look::Islands, Edge::Bottom, ROOMY, Box::new(Fake::new("open", 40)), "")?;
    p.does(Act::Wide)?;
    let favourites = p.desk().shelves[1].only;
    p.does(Act::Shelf(favourites))?;
    p.does(Act::Row(0))?;
    p.does(Act::Lock)?;
    p.comes()?;
    assert!(matches!(p.page(), Page::Unlock(_)) && cols(&p) == Cols::One && p.t.bar.quick.sides.iter().all(Option::is_none) && !p.has(Act::Wide));
    assert!(p.desk().shelves.iter().all(|shelf| shelf.at.is_none() && shelf.many == 0) && p.desk().only == Only::All);
    p.types("demo")?;
    p.does(Act::Go)?;
    p.comes()?;
    assert!(p.page() == Page::List && cols(&p) == Cols::Three && p.desk().found.len() == 40);
    // And with the panel shut, nothing.
    p.desk().shut();
    assert!(p.desk().shelves.is_empty() && cols(&p) == Cols::One);
    Ok(())
}

/// Each column rolls by itself, and the panel stays as high as it was.
#[test]
fn each_column_rolls_under_the_pointer() -> Result<()> {
    let mut p = Trial::new(Look::Islands, Edge::Bottom, (1.0, (1200, 560)), Box::new(Fake::new("open", 40)), "")?;
    p.does(Act::Wide)?;
    p.does(Act::Row(0))?;
    let (at, high) = (p.t.bar.panel_at(Panel::Quick), p.t.bar.quick.size.1);
    let list = |p: &Trial| p.t.bar.quick.body.as_ref().unwrap().roll.to();
    let down = |p: &Trial| [p.t.bar.quick.body.as_ref().unwrap().roll.to(), p.t.bar.quick.sides[FIRST].as_ref().unwrap().roll.to(), p.t.bar.quick.sides[LAST].as_ref().unwrap().roll.to()];
    for (x, n) in [(100.0, 1), (400.0, 0), (750.0, 2)] {
        let was = down(&p);
        assert!(p.t.bar.quick_rolls(&p.t.painter, (at.x + x, at.y + 300.0), -1.0)?, "{n}");
        let is = down(&p);
        assert!((0..3).all(|i| (is[i] != was[i]) == (i == n)), "{n}: {was:?} {is:?}");
    }
    p.tell()?;
    assert_eq!(p.t.bar.quick.size.1, high);
    // Small, with the entry open, and big again: the list is where it was, and so it is as one goes back.
    let was = list(&p);
    p.does(Act::Wide)?;
    p.does(Act::Wide)?;
    assert!(was > 0.0 && list(&p) == was, "{was} {}", list(&p));
    p.does(Act::Wide)?;
    p.does(Act::Back)?;
    assert_eq!(list(&p), was);
    Ok(())
}

/// For somebody to look at, still and on its way.
#[test]
fn it_is_seen_bigger() -> Result<()> {
    for (look, edge, sized, named) in [(Look::Islands, Edge::Bottom, ROOMY, "wide"), (Look::Islands, Edge::Bottom, (1.5, (1600, 1000)), "wide-150"), (Look::Islands, Edge::Bottom, (1.5, (1366, 768)), "wide-two"), (Look::Base, Edge::Left, (1.25, (1500, 900)), "wide-side")] {
        let mut p = Trial::new(look, edge, sized, Box::new(Fake::new("open", 40)), named)?;
        p.keep("0-small")?;
        p.does(Act::Wide)?;
        if named == "wide" {
            strip(&p, "opens")?;
        }
        p.keep("1-list")?;
        p.does(Act::Row(1))?;
        p.keep("2-item")?;
        let folder = p.desk().shelves.iter().find(|shelf| shelf.at.is_some()).unwrap().only;
        p.does(Act::Shelf(folder))?;
        p.keep("3-folder")?;
        p.does(Act::Make)?;
        p.keep("4-make")?;
        p.does(Act::Vaults)?;
        p.keep("5-vaults")?;
        p.does(Act::Back)?;
        p.does(Act::Row(0))?;
        p.does(Act::Wide)?;
        if named == "wide" {
            strip(&p, "shuts")?;
        }
        p.keep("6-small-again")?;
    }
    Ok(())
}

fn strip(p: &Trial, way: &str) -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() {
        return Ok(());
    }
    let times = [0, 60, 120, 200, 300, 500];
    for (frame, ms) in shots(&p.t.painter, &[&p.t.bar.screen], &times)?.iter().zip(times) {
        frame.keep(&format!("vault-wide-{way}-{ms:03}")).unwrap();
    }
    Ok(())
}
