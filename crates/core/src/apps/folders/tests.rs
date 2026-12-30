use super::*;
use crate::icon_look::IconLook;
use crate::own_icons;

fn keys(list: &[&str]) -> Vec<String> {
    list.iter().map(|x| x.to_string()).collect()
}

fn folder(id: u32, apps: &[&str]) -> Folder {
    Folder { id, apps: keys(apps), ..Folder::default() }
}

/// With the folders numbered from 1.
fn state(pins: &[&str], folders: &[&[&str]]) -> State {
    State { pins: keys(pins), folders: (1..).zip(folders).map(|(id, f)| folder(id, f)).collect(), ..State::default() }
}

/// Two folders, the second with all it can have of its own.
fn dressed() -> State {
    let mut s = state(&["a", "b", "c", "d", "e"], &[&["a", "b"], &["c", "d"]]);
    let key = s.folders[1].key();
    assert!(rename(&mut s, &key, " Work\n ") && sign(&mut s, &key, Some(SIGNS[1])));
    own_icons::choose(&mut s.icons, &key, Some("w.png"));
    own_icons::leave_out(&mut s.plain, &key, true);
    own_icons::give(&mut s.looks, &key, IconLook { glow: 30, ..IconLook::NONE });
    s
}

/// The second one is called and looks as it did.
fn is_dressed(s: &State) -> bool {
    let Some(f) = s.folders.iter().find(|f| f.id == 2) else { return false };
    let key = f.key();
    f.name == "Work" && f.sign == Some(SIGNS[1]) && own_icons::chosen(&s.icons, &key) == Some("w.png") && own_icons::is_plain(&s.plain, &key) && own_icons::own_look(&s.looks, &key).glow == 30
}

#[test]
fn what_is_a_folders_own_stays_as_apps_come_and_go() {
    let mut s = dressed();
    let key = s.folders[1].key();
    let bar = fold(&s.pins, &s.folders);
    put(&mut s, "e", &key, &bar);
    assert!(is_dressed(&s) && s.folders[1].apps == ["c", "d", "e"]);
    // (Also the first of them, whose place it has.)
    take_out(&mut s, "c");
    assert!(is_dressed(&s) && s.folders[1].apps == ["d", "e"]);
    assert_eq!(s.folders[0], folder(1, &["a", "b"]));
}

/// In rows: over its middle it waits, wherever it comes from; and it gives way once it is behind.
#[test]
fn among_rows_one_gives_way_once_it_has_been_passed() {
    assert_eq!([(0.2, 0.0), (-0.2, 0.2), (-0.4, 0.0), (0.4, 0.0), (0.1, 0.4)].map(|far| over_one(1, 2, far, (1.0, 0.0))), [Over::On(2), Over::On(2), Over::Place(1), Over::Place(2), Over::Place(2)]);
    assert_eq!([-0.4, 0.4].map(|x| over_one(3, 2, (x, 0.0), (-1.0, 0.0))), [Over::Place(2), Over::Place(3)]);
    // The first of the next row, for the last of this one: it comes from its other side.
    assert_eq!([(0.45, -0.3), (0.1, 0.0), (-0.4, 0.2)].map(|far| over_one(2, 3, far, (-2.0, 1.0))), [Over::Place(2), Over::On(3), Over::Place(3)]);
}

#[test]
fn an_app_is_put_in_order_inside_its_folder() {
    let mut s = state(&["x", "a", "b", "c"], &[&["a", "b", "c"]]);
    shift(&mut s, "a", 2);
    assert_eq!((s.pins.concat(), s.folders[0].apps.concat()), ("xbca".to_string(), "bca".to_string()));
    shift(&mut s, "x", 0);
    assert_eq!(s.pins.concat(), "xbca");
}

#[test]
fn nothing_is_left_of_one_undone_for_the_next() {
    let mut s = dressed();
    let key = s.folders[1].key();
    undo(&mut s, &key);
    assert_eq!(s, state(&["a", "b", "c", "d", "e"], &[&["a", "b"]]));
    let bar = fold(&s.pins, &s.folders);
    put(&mut s, "d", "e", &bar);
    assert_eq!(s.folders[1], folder(2, &["e", "d"]));
}

#[test]
fn nor_of_one_left_with_one_app() {
    let mut s = dressed();
    take_out(&mut s, "d");
    assert_eq!(s, state(&["a", "b", "c", "d", "e"], &[&["a", "b"]]));
}

#[test]
fn the_first_undone_the_second_is_as_it_was() {
    let mut s = dressed();
    let key = s.folders[0].key();
    undo(&mut s, &key);
    assert!(is_dressed(&s) && s.folders.len() == 1);
    // (And the next has another number.)
    let bar = fold(&s.pins, &s.folders);
    put(&mut s, "a", "b", &bar);
    assert!(is_dressed(&s) && s.folders[1].id == 3);
}

#[test]
fn a_name_is_only_text_and_of_a_length() {
    assert_eq!([" a\tb\n", "   ", "a|b"].map(named), ["ab", "", "a|b"]);
    let long = named(&"ñ".repeat(50));
    assert_eq!(long, "ñ".repeat(NAME / 2));
}

#[test]
fn a_folder_is_written_in_a_line_and_read_back() {
    let one = Folder { id: 7, name: "a|b \"c\"".into(), sign: Some(SIGNS[3]), apps: keys(&["x"]) };
    assert_eq!(Folder::from_line(&one.line(), one.apps.clone()), one);
    for odd in ["", "x|y|", "-1", "4294967295||", "0|41"] {
        assert_eq!(Folder::from_line(odd, Vec::new()), Folder::default(), "{odd}");
    }
}

#[test]
fn which_one_it_is_does_not_depend_on_what_it_holds() {
    let all = [folder(1, &["a", "b"]), folder(12, &["c"])];
    assert_eq!([own(&all[1].key()), own("a")], ["folder:12", "a"]);
    assert_eq!([of(&all, "folder:12\nother"), of(&all, "folder:2"), of(&all, "a")], [Some(&all[1]), None, None]);
}

#[test]
fn a_folder_stands_where_the_first_of_its_apps_is() {
    let bar = fold(&keys(&["a", "b", "x", "C", "d"]), &[folder(1, &["b", "c"])]);
    assert_eq!(bar, ["a", "folder:1\nb\nc", "x", "d"]);
}

#[test]
fn a_folder_with_none_of_its_apps_there_does_not_show() {
    assert_eq!(fold(&keys(&["a"]), &[folder(1, &["b", "c"])]), ["a"]);
}

#[test]
fn unfolded_the_apps_are_in_the_folders_place() {
    let bar = [String::from("a"), folder(1, &["b", "c"]).key(), String::from("d")];
    assert_eq!(unfold(&bar), ["a", "b", "c", "d"]);
}

#[test]
fn two_apps_make_a_folder_where_the_one_below_was() {
    let mut s = state(&["a", "b", "c"], &[]);
    put(&mut s, "a", "c", &keys(&["a", "b", "c"]));
    assert_eq!(s, state(&["b", "c", "a"], &[&["c", "a"]]));
}

#[test]
fn an_app_goes_last_in_the_folder_it_is_let_go_over() {
    let mut s = state(&["a", "b", "c", "d"], &[&["b", "c"]]);
    let folder = s.folders[0].key();
    put(&mut s, "a", &folder, &["a".into(), folder.clone(), "d".into()]);
    assert_eq!(s, state(&["b", "c", "a", "d"], &[&["b", "c", "a"]]));
}

#[test]
fn open_apps_that_are_not_pinned_are_pinned_by_the_folder() {
    let mut s = state(&["a", "b"], &[]);
    put(&mut s, "y", "x", &keys(&["a", "x", "b", "y"]));
    assert_eq!(s, state(&["a", "x", "y", "b"], &[&["x", "y"]]));
}

#[test]
fn the_pins_before_it_are_counted_inside_the_folders_too() {
    let mut s = state(&["a", "b", "c"], &[&["a", "b"]]);
    let bar = fold(&keys(&["a", "b", "x", "c"]), &s.folders);
    put(&mut s, "c", "x", &bar);
    assert_eq!(s.pins, ["a", "b", "x", "c"]);
}

#[test]
fn one_taken_out_goes_after_its_folder() {
    let mut s = state(&["a", "b", "c", "d"], &[&["a", "b", "c"]]);
    take_out(&mut s, "A");
    assert_eq!(s, state(&["b", "c", "A", "d"], &[&["b", "c"]]));
}

#[test]
fn a_folder_left_with_one_app_is_that_app() {
    let mut s = state(&["x", "a", "b"], &[&["a", "b"]]);
    take_out(&mut s, "a");
    assert_eq!(s, state(&["x", "b", "a"], &[]));
}

#[test]
fn one_unpinned_leaves_its_folder() {
    let mut s = state(&["a", "b", "c"], &[&["a", "b", "c"]]);
    state::unpin(&mut s, "b");
    assert_eq!(s, state(&["a", "c"], &[&["a", "c"]]));
}

#[test]
fn undone_its_apps_are_where_it_was() {
    let mut s = state(&["x", "a", "b", "c", "d"], &[&["a", "b"], &["c", "d"]]);
    undo(&mut s, "folder:1");
    assert_eq!(s, State { folders: vec![folder(2, &["c", "d"])], ..state(&["x", "a", "b", "c", "d"], &[]) });
}

#[test]
fn what_a_hand_wrote_is_put_in_order() {
    // Apart among the pins, not pinned, in two folders, and a folder of one.
    let mut s = state(&["a", "b", "c", "d"], &[&["b", "d", "new"], &["D", "c"]]);
    tidy(&mut s);
    assert_eq!(s, state(&["a", "b", "d", "new", "c"], &[&["b", "d", "new"]]));
}

#[test]
fn two_that_say_the_same_number_are_told_apart() {
    let mut s = State { folders: vec![folder(4, &["a", "b"]), folder(0, &["c", "d"]), folder(4, &["e", "f"])], ..State::default() };
    tidy(&mut s);
    assert_eq!(s.folders.iter().map(|f| f.id).collect::<Vec<_>>(), [4, 5, 6]);
}

#[test]
fn a_folder_goes_into_nothing_nor_does_what_cannot_be_started() {
    let folder = folder(1, &["a", "b"]).key();
    assert!(joins("c", &folder) && joins("c", "d"));
    assert!(![(&*folder, "c"), ("proc:x.exe", "c"), ("c", "hwnd:7"), ("a", &*folder)].into_iter().any(|(app, onto)| joins(app, onto)));
}


#[test]
fn one_in_the_hand_is_over_another_near_its_middle_and_past_it_beyond() {
    let from = |at| over(at, 1, 4, |_| true);
    assert_eq!([1.4, 1.6, 1.8, 2.2, 2.3].map(from), [Over::Place(1), Over::Place(1), Over::On(2), Over::On(2), Over::Place(2)]);
    assert_eq!([0.4, 0.2, -0.2, -0.3].map(from), [Over::Place(1), Over::On(0), Over::On(0), Over::Place(0)]);
}

#[test]
fn one_taken_fast_goes_past_those_on_the_way() {
    assert_eq!(over(2.6, 0, 4, |_| true), Over::Place(2));
    assert_eq!(over(1.4, 3, 4, |_| true), Over::Place(2));
}

#[test]
fn past_the_ends_is_the_last_place() {
    assert_eq!([over(9.0, 0, 3, |_| true), over(-9.0, 2, 3, |_| true)], [Over::Place(2), Over::Place(0)]);
}

#[test]
fn what_it_does_not_join_gives_way_at_half() {
    assert_eq!([0.4, 0.6, 1.0].map(|at| over(at, 0, 3, |_| false)), [Over::Place(0), Over::Place(1), Over::Place(1)]);
}

#[test]
fn an_open_one_is_about_square() {
    assert_eq!([2, 3, 4, 6, 9, 10, 30].map(grid), [(2, 1), (3, 1), (3, 2), (3, 2), (3, 3), (4, 3), (5, 6)]);
}

#[test]
fn a_cell_is_found_and_an_empty_one_is_nothing() {
    let at = |x, y| cell_at(x, y, (10.0, 20.0), 4); // three and one
    assert_eq!([at(5.0, 5.0), at(29.0, 19.0), at(5.0, 21.0), at(15.0, 21.0), at(31.0, 5.0), at(-1.0, 5.0)], [Some(0), Some(2), Some(3), None, None, None]);
}
