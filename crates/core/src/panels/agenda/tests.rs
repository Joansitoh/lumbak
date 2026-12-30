use super::*;

fn d(year: i32, month: u8, day: u8) -> Date {
    Date { year, month, day }
}

/// A Wednesday.
const TODAY: Date = Date { year: 2026, month: 12, day: 9 };

/// A line: what is left of it, how many days from today, and its time.
type Said<'a> = (&'a str, &'a str, Option<i64>, Option<(u16, u16)>);

fn all(of: &[Said]) {
    for (line, text, day, time) in of {
        let read = read(line, TODAY);
        let days = read.day.map(|day| month::days(day) - month::days(TODAY));
        assert_eq!((read.text.as_str(), days, read.minute), (*text, *day, time.map(|(h, m)| h * 60 + m)), "{line}");
    }
}

#[test]
fn days_by_what_they_are_from_today() {
    all(&[
        ("Dentist tomorrow 15:00", "Dentist", Some(1), Some((15, 0))),
        ("Call today", "Call", Some(0), None),
        ("Hoy llamar a Maya", "llamar a Maya", Some(0), None),
        ("Comprar pan para mañana", "Comprar pan", Some(1), None),
        ("Reunião amanhã às 15", "Reunião", Some(1), Some((15, 0))),
        ("Pasado mañana, dentista", "dentista", Some(2), None),
        ("Dentista depois de amanhã 9h30", "Dentista", Some(2), Some((9, 30))),
        ("Trip the day after tomorrow", "Trip", Some(2), None),
    ]);
}

#[test]
fn the_morning_is_not_tomorrow() {
    all(&[
        ("Correr por la mañana", "Correr por la mañana", None, None),
        ("Mañana por la mañana correr", "por la mañana correr", Some(1), None),
        ("Médico a las 9 de la mañana", "Médico", None, Some((9, 0))),
        ("Correr de manhã", "Correr de manhã", None, None),
    ]);
}

#[test]
fn a_day_of_the_week_is_the_next_there_is() {
    all(&[
        ("Cena con Maya viernes 20:00", "Cena con Maya", Some(2), Some((20, 0))),
        ("Dinner next Friday", "Dinner", Some(2), None),
        // Today's own is the one of next week.
        ("Gym wed", "Gym", Some(7), None),
        ("Futbol el lunes que viene a las 7 de la tarde", "Futbol", Some(5), Some((19, 0))),
        ("Reunião segunda-feira 10h", "Reunião", Some(5), Some((10, 0))),
        ("Reunião segunda feira", "Reunião", Some(5), None),
        ("Almoço no domingo", "Almoço", Some(4), None),
        ("Médico próxima terça", "Médico", Some(6), None),
        ("Cena a las 21:00 del viernes", "Cena", Some(2), Some((21, 0))),
    ]);
}

#[test]
fn a_short_name_that_is_a_word_needs_its_time_or_its_lead() {
    all(&[
        ("Jantar sex 20h", "Jantar", Some(2), Some((20, 0))),
        ("Party on sat", "Party", Some(3), None),
        ("Reunião na quinta com Maya", "Reunião com Maya", Some(1), None),
        ("Viaje a ver el mar", "Viaje a ver el mar", None, None),
        ("Read in the sun", "Read in the sun", None, None),
        ("Segunda capa de pintura", "Segunda capa de pintura", None, None),
    ]);
}

#[test]
fn every_week_and_what_is_of_a_day_stay_whole() {
    all(&[
        ("Yoga every monday 19:00", "Yoga every monday", None, Some((19, 0))),
        ("Yoga todos los lunes", "Yoga todos los lunes", None, None),
        ("Notas de la reunión del viernes", "Notas de la reunión del viernes", None, None),
        ("Black Friday", "Black Friday", None, None),
        ("Domingo Santo", "Domingo Santo", None, None),
    ]);
}

#[test]
fn a_number_that_is_a_day() {
    all(&[
        ("Dentist the 25th", "Dentist", Some(16), None),
        ("Dentist on the 25th at 3", "Dentist", Some(16), Some((15, 0))),
        ("El 25 comida", "comida", Some(16), None),
        ("Comida el 5", "Comida", Some(27), None),
        ("Pagar no dia 20", "Pagar", Some(11), None),
        ("Dentist 25 15:00", "Dentist", Some(16), Some((15, 0))),
        ("Dinner friday 25", "Dinner", Some(16), None),
        ("Cena viernes 11 a las 21", "Cena", Some(2), Some((21, 0))),
        ("Bill on 9", "Bill", Some(0), None),
    ]);
}

#[test]
fn a_day_with_its_month() {
    all(&[
        ("Dentist 25/12", "Dentist", Some(16), None),
        ("Dentist 12/25", "Dentist", Some(16), None),
        ("Dentist 25/12/2026 9:15", "Dentist", Some(16), Some((9, 15))),
        ("Fiesta 25 dec", "Fiesta", Some(16), None),
        ("Fiesta el 25 de diciembre", "Fiesta", Some(16), None),
        ("Fiesta 1 de enero de 2027", "Fiesta", Some(23), None),
        ("Dentista 10 de dez", "Dentista", Some(1), None),
        ("December 25th lunch", "lunch", Some(16), None),
        ("Friday 25 december lunch", "lunch", Some(16), None),
        // It was yesterday: next year's.
        ("Fiesta 8/12", "Fiesta", Some(364), None),
        // The next there is.
        ("Leap 29 feb", "Leap", Some(month::days(d(2028, 2, 29)) - month::days(TODAY)), None),
        ("Nada 31/2", "Nada 31/2", None, None),
    ]);
}

#[test]
fn times_as_they_are_said() {
    all(&[
        ("Call 3pm", "Call", None, Some((15, 0))),
        ("Call 3:30 pm", "Call", None, Some((15, 30))),
        ("Call 12am", "Call", None, Some((0, 0))),
        ("Call at 3", "Call", None, Some((15, 0))),
        ("Call at 3 tomorrow", "Call", Some(1), Some((15, 0))),
        ("Call at 9 with Maya", "Call with Maya", None, Some((9, 0))),
        ("Bus 03:10", "Bus", None, Some((3, 10))),
        ("Llamar a las 3 y media", "Llamar", None, Some((15, 30))),
        ("Ligar às 15h", "Ligar", None, Some((15, 0))),
        ("Ligar 15h", "Ligar", None, Some((15, 0))),
        ("Run in the park at 7 in the morning", "Run in the park", None, Some((7, 0))),
    ]);
}

#[test]
fn numbers_that_are_neither_stay_in_the_text() {
    for line in ["Buy 2 tickets", "Comprar 25 globos", "Look at 3 houses", "Estudiar 2h", "Sleep 8 hours", "Add 1/2 cup", "Open 24/7", "The 3rd floor", "El tren de las 25:00", "Meet 15:00-16:00", "Turno 9:00 a 11:00",
        "A las 3 menos cuarto", "Bus 12", "Flat 4b", "Pi 3.14", "They may 3 times", "Version 10:75", "ñ€ 1€ 2ñ:€", "3 days ago", ""] {
        assert!(read(line, TODAY) == Read { text: line.into(), day: None, minute: None }, "{line}");
    }
}

/// With nothing but when, it is called that.
#[test]
fn a_line_is_never_left_empty() {
    all(&[(" tomorrow 15:00 ", "tomorrow 15:00", Some(1), Some((15, 0))), ("Dentist - friday", "Dentist", Some(2), None)]);
}

// ---- The file

fn dir(name: &str) -> std::path::PathBuf {
    let dir = store::default_dir().join(name);
    _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn what_is_written_is_there_the_next_time() {
    let dir = dir("agenda");
    assert!(Agenda::load(&dir).things.is_empty());
    let mut agenda = Agenda::default();
    let a = agenda.add(TODAY, Some(900), "  Ñandú \"x\"\n two ", true).unwrap();
    let b = agenda.add(d(2027, 1, 5), None, "b", false).unwrap();
    assert!(agenda.add(TODAY, None, " \n", true).is_none());
    agenda.turn(b);
    agenda.save(&dir).unwrap();
    let mut read = Agenda::load(&dir);
    assert!(!read.unread && read.things == agenda.things && read.things[0].text == "Ñandú \"x\" two");
    assert!(![a, b].contains(&read.add(TODAY, None, &"ñ".repeat(999), false).unwrap()));
    assert_eq!(read.things[2].text.chars().count(), LONG);
    read.drop(a);
    assert!(read.things.iter().all(|t| t.id != a));
    (0..MOST).for_each(|_| _ = read.add(TODAY, None, "x", false));
    assert_eq!(read.things.len(), MOST);
}

#[test]
fn a_file_that_makes_no_sense_is_set_aside() {
    let dir = dir("agenda-bad");
    let odd = "thing-0 = [\"3\", \"2026-12-25\", \"9999\", \"x\", \"\", \"one\"]\nthing-1 = [\"x\"]\nthing-2 = [broken\nthing-3 = [\"3\", \"2026-02-31\", \"60\", \"\", \"x\", \"two\"]\n";
    std::fs::write(dir.join(FILE), odd).unwrap();
    let all = Agenda::load(&dir).things;
    assert!(all.iter().map(|t| (t.id, t.day, t.minute, t.done, t.remind, t.text.as_str())).eq([
        (3, d(2026, 12, 25), None, true, false, "one"), (4, d(1970, 1, 1), None, false, false, "x"), (5, d(1970, 1, 1), Some(60), false, true, "two")]));
    assert_eq!(std::fs::read_to_string(dir.join("agenda.toml.bad")).unwrap(), odd);
}

/// Somebody has the file open as nobody else may read it.
#[test]
fn what_is_written_while_the_file_cannot_be_read_joins_it() {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = dir("agenda-held");
    let mut agenda = Agenda::default();
    agenda.add(TODAY, None, "a", false);
    agenda.save(&dir).unwrap();
    let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(dir.join(FILE)).unwrap();
    let mut own = Agenda::load(&dir);
    own.add(TODAY, None, "b", false);
    assert!(own.unread && own.save(&dir).is_err());
    drop(held);
    own.joins(Agenda::load(&dir));
    own.save(&dir).unwrap();
    assert!(!own.unread && Agenda::load(&dir).things.iter().map(|t| (t.id, t.text.as_str())).eq([(1, "a"), (2, "b")]));
}

#[test]
fn what_is_due_is_told_once_and_what_is_done_is_not() {
    let mut agenda = Agenda::default();
    agenda.add(TODAY, Some(900), "a", true);
    agenda.add(TODAY, None, "b", true);
    agenda.add(TODAY, Some(60), "no bell", false);
    let done = agenda.add(TODAY, Some(60), "done", true).unwrap();
    agenda.turn(done);
    let mut due = |minute| agenda.due((TODAY, minute)).iter().map(|t| t.text.clone()).collect::<Vec<_>>();
    assert_eq!([due(539), due(540), due(899), due(2000), due(2000)], [vec![], vec!["b".to_string()], vec![], vec!["a".to_string()], vec![]]);
}
