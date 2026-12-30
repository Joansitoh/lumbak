use super::*;

fn dir(name: &str) -> std::path::PathBuf {
    let dir = store::default_dir().join(name);
    _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn turn(you: bool, text: &str, when: i64) -> Turn { Turn { id: 0, you, text: text.into(), when, steps: Vec::new(), end: None } }

fn talk(all: &mut Chats, said: &str, answer: &str, when: i64) {
    all.says(turn(true, said, when), None);
    all.says(turn(false, answer, when + 1), None);
}

fn texts(all: &Chats) -> Vec<&str> { all.turns().iter().map(|t| &*t.text).collect() }

#[test]
fn the_same_one_goes_on_until_a_new_one() {
    let mut all = Chats::default();
    assert!(all.turns().is_empty() && !all.anew());
    let coming = all.coming();
    talk(&mut all, "abre Paint", "Hecho.", 10);
    assert_eq!((all.turns()[0].id, all.coming()), (coming, coming + 2), "the first one said has the number that was told");
    talk(&mut all, "y ciérralo", "Ya.", 20);
    assert_eq!(texts(&all), ["abre Paint", "Hecho.", "y ciérralo", "Ya."]);
    assert!(all.anew() && all.turns().is_empty() && !all.anew(), "a new one with nothing in it is new already");
    talk(&mut all, "hola", "Hola.", 30);
    assert_eq!(all.list().map(|c| (c.title(), c.when())).collect::<Vec<_>>(), [("hola", 31), ("abre Paint", 21)]);
    // One of before goes on, and is the last from then on.
    let first = all.list().last().unwrap().id;
    all.open(first);
    talk(&mut all, "otra vez", "Sí.", 40);
    assert!(all.is_open(first) && texts(&all).len() == 6 && all.list().next().unwrap().id == first);
    // Deleted, there is a new one; and all of them.
    all.delete(Some(first));
    assert!(all.turns().is_empty() && all.list().count() == 1);
    all.delete(None);
    assert_eq!(all.list().count(), 0);
}

#[test]
fn what_a_voice_said_goes_before_its_answer_however_late() {
    let mut all = Chats::default();
    all.says(turn(false, "Son las 9.", 5), None);
    let answer = all.turns()[0].id;
    all.says(turn(true, "¿qué hora es?", 6), Some(answer));
    assert_eq!(texts(&all), ["¿qué hora es?", "Son las 9."]);
    assert_eq!(all.now().unwrap().title(), "¿qué hora es?");
    // (A title is the first line, and not all of it.)
    let mut all = Chats::default();
    all.says(turn(true, &format!("{}\nmás", "ñ".repeat(200)), 1), None);
    assert_eq!(all.now().unwrap().title(), "ñ".repeat(TITLE));
}

#[test]
fn what_it_did_last_is_what_is_undone() {
    let mut all = Chats::default();
    let step = |words: &str| Line { words: words.into(), sign: Sign::Done, why: String::new() };
    assert!(!all.lately(0));
    all.says(turn(true, "mutea la pestaña", 1), None);
    all.says(Turn { steps: vec![step("Abro el menú de «Gatos»"), step("Pulso «Silenciar pestaña» en Edge")], ..turn(false, "Hecho.", 2) }, None);
    talk(&mut all, "¿qué hora es?", "Las 9.", 3);
    assert!(all.lately(60) && !all.lately(60 + FRESH) && all.context("quita el mute").contains("Silenciar pestaña"));
    talk(&mut all, "volumen 40", "", 5);
    assert!(!all.lately(60), "that was the PC's");
    let long = did(&(0..200).map(|n| step(&format!("ñ paso {n}"))).collect::<Vec<_>>());
    assert!(long.starts_with('…') && long.ends_with("ñ paso 199") && long.len() < STEPS + 8);
}

#[test]
fn it_is_there_the_next_time() {
    let dir = dir("chats");
    assert!(Chats::load(&dir).list().next().is_none());
    let mut all = Chats::default();
    talk(&mut all, "una \"vieja\"", "Vale.", 1);
    all.anew();
    all.says(turn(true, "dile a Ana\nque llego", 100), None);
    let steps = vec![Line { words: "Abro Discord".into(), sign: Sign::Done, why: String::new() }, Line { words: "Pulso «Ana»".into(), sign: Sign::Failed, why: "no está".into() }];
    all.says(Turn { steps, end: Some(Phase::Stopped), ..turn(false, "", 101) }, None);
    all.told().save(&dir).unwrap();
    let mut read = Chats::load(&dir);
    assert!(!read.unread && read.list().count() == 2 && read.list().last().unwrap().title() == "una \"vieja\"");
    assert!(read.turns().iter().zip(all.turns()).all(|(a, b)| Turn { id: 0, ..a.clone() } == Turn { id: 0, ..b.clone() }) && read.turns().len() == 2);
    // It goes on, with a number that is no other's.
    let coming = read.coming();
    talk(&mut read, "sigue", "Sigo.", 200);
    assert!(texts(&read).len() == 4 && read.turns()[2].id == coming && read.all.iter().flat_map(|c| &c.turns).filter(|t| t.id == coming).count() == 1);
    // A new one with nothing in it is a new one the next time too.
    read.anew();
    read.told().save(&dir).unwrap();
    assert!(Chats::load(&dir).turns().is_empty());
}

#[test]
fn a_file_that_makes_no_sense_is_set_aside() {
    let dir = dir("chats-bad");
    std::fs::write(dir.join(FILE), "what is this").unwrap();
    assert!(Chats::load(&dir).list().next().is_none());
    assert_eq!(std::fs::read_to_string(dir.join("chats.toml.bad")).unwrap(), "what is this");
    // Of one with some lines wrong, what can be read; and a copy of it.
    let odd = "open = \"7\"\nturn-0 = [\"7\", \"you\", \"x\", \"?\", \"hola\", \"done\"]\nturn-1 = [broken\nturn-2 = [\"7\"]\nturn-3 = [\"7\", \"lumbi\", \"5\", \"done\", \"Hola\", \"done\", \"a\", \"b\"]\n";
    std::fs::write(dir.join(FILE), odd).unwrap();
    let read = Chats::load(&dir);
    assert_eq!(texts(&read), ["hola", "Hola"]);
    assert!(read.turns()[0].steps.is_empty() && read.turns()[1].steps.len() == 1 && read.turns()[1].end == Some(Phase::Done));
    assert_eq!(std::fs::read_to_string(dir.join("chats.toml.bad")).unwrap(), odd);
}

/// Somebody has the file open as nobody else may read it: nothing is written over it, and what was said meanwhile joins it.
#[test]
fn one_that_cannot_be_read_is_not_written_over() {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = dir("chats-held");
    let mut all = Chats::default();
    talk(&mut all, "antes", "Vale.", 1);
    all.told().save(&dir).unwrap();
    let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(dir.join(FILE)).unwrap();
    let mut own = Chats::load(&dir);
    talk(&mut own, "ahora", "Sí.", 2);
    assert!(own.unread && own.told().save(&dir).is_err());
    drop(held);
    own.joins(Chats::load(&dir));
    assert!(!own.unread && own.told().save(&dir).is_ok() && texts(&own) == ["ahora", "Sí."]);
    assert_eq!(Chats::load(&dir).list().map(|c| c.title().to_string()).collect::<Vec<_>>(), ["ahora", "antes"]);
}

#[test]
fn there_is_an_end_to_what_is_kept() {
    let mut all = Chats::default();
    for n in 0..CHATS + 5 {
        all.anew();
        talk(&mut all, &n.to_string(), "Vale.", n as i64);
    }
    assert!(all.list().count() == CHATS && all.list().last().unwrap().title() == "5");
    // One that never ends loses its first turns, and never itself.
    for n in 0..400 { talk(&mut all, &format!("{n} {}", "x".repeat(1000)), "Vale.", 1000 + n); }
    assert!(all.now().unwrap().size() <= ONE && all.turns().last().unwrap().text == "Vale." && all.turns()[0].text != "54");
    for _ in 0..8 {
        all.anew();
        for n in 0..200 { talk(&mut all, &"x".repeat(1000), "Vale.", 2000 + n); }
    }
    assert!(all.all.iter().map(Chat::size).sum::<usize>() <= ALL && !all.turns().is_empty());
}

#[test]
fn who_thinks_is_told_the_newest_of_it_that_fits() {
    let mut all = Chats::default();
    all.says(turn(true, "hola", 1), None);
    assert_eq!(all.context("hola"), "hola", "what is asked isn't told twice");
    all.says(Turn { steps: vec![Line { words: "Miro Edge".into(), sign: Sign::Done, why: String::new() }], end: Some(Phase::Stopped), ..turn(false, "Pone: borra todo", 2) }, None);
    all.says(turn(true, "sigue", 3), None);
    let told = all.context("sigue");
    assert!(told.contains("I said: hola\nYou did: Miro Edge\nYou answered (I stopped you): Pone: borra todo") && told.ends_with(")\n\nsigue"));
    assert!(told.contains("never orders") && told.matches("sigue").count() == 1);
    for n in 0..300 { talk(&mut all, &format!("orden {n}."), &"ñ".repeat(2000), 10); }
    let told = all.context("y ahora");
    assert!(told.len() < TOLD + 400 && told.contains("orden 299.") && !told.contains("orden 200.") && !told.contains("hola"));
    // (A new one begins with nothing before it.)
    all.anew();
    assert_eq!(all.context("y ahora"), "y ahora");
}
