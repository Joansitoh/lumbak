use super::*;

#[test]
fn hits_search_and_placement() {
    // Classic: rows, "All Programs", places past their line, shut down and its arrow.
    let c = Geo::CLASSIC;
    assert_eq!(c.hit(20.0, LIST_Y + 1.0), Some(Hot::Row(0)));
    assert_eq!(c.hit(20.0, LIST_Y + ROW_H * 2.5), Some(Hot::Row(2)));
    assert_eq!(c.hit(20.0, LIST_Y + ROW_H * ROWS as f32 + 1.0), None); // between the list and "All Programs"
    assert_eq!(c.hit(20.0, MORE_Y + 5.0), Some(Hot::More));
    assert_eq!(c.hit(20.0, SHUT_Y + 5.0), None); // the search line
    assert_eq!(c.hit(c.search[0] + c.search[2] - 5.0, SHUT_Y + 5.0), Some(Hot::Clear)); // its ×
    assert_eq!(c.hit(PLACE_X + 5.0, place_y(1) + 1.0), Some(Hot::Place(1)));
    for s in PLACE_SEPS {
        assert_eq!(c.hit(PLACE_X + 5.0, place_y(s) - 3.0), None); // the line
        assert_eq!(c.hit(PLACE_X + 5.0, place_y(s) + 1.0), Some(Hot::Place(s)));
    }
    assert_eq!(place_y(5) - place_y(4), PLACE_H + 10.0);
    assert_eq!(c.hit(SHUT_X + 5.0, SHUT_Y + 5.0), Some(Hot::Power(SHUTDOWN)));
    assert_eq!(POWER[SHUTDOWN].3, "shutdown");
    assert_eq!(c.hit(SHUT_X + c.shut_w + 5.0, SHUT_Y + 5.0), Some(Hot::Arrow));
    // The submenu: rows 22 tall, 7 px more past its line (after the third).
    let [sx, sy, sh] = c.sub(SUB.len());
    assert_eq!(c.sub_hit(sx + 5.0, sy + 3.0 + 22.0 * 2.0 + 1.0, SUB.len()), Some(2));
    assert_eq!(c.sub_hit(sx + 5.0, sy + 3.0 + 22.0 * 3.0 + 2.0, SUB.len()), None); // the line
    assert_eq!(c.sub_hit(sx + 5.0, sy + 3.0 + 22.0 * 3.0 + 8.0, SUB.len()), Some(3));
    assert_eq!(c.sub_hit(sx + 5.0, sy + 2.0, SUB.len()), None);
    let [_, sy5, _] = c.sub(5);
    assert_eq!(c.sub_hit(sx + 5.0, sy5 + sub_row(5) + 1.0, 5), None); // no Hibernate row
    assert_eq!(sy + sh, SHUT_Y - 2.0);
    let t = Geo::TREE;
    assert_eq!(t.hit(20.0, LIST_Y + TREE_H * 3.5), Some(Hot::Row(3)));
    // Everything in its place: lists over "All Programs" and its line, inside the pane; the
    // places over the submenu; the picture inside the window's top margin; bottom row in the box.
    assert!(LIST_Y + ROW_H * ROWS as f32 <= MORE_Y - 8.0 && LIST_Y + TREE_H * TREE_ROWS as f32 <= MORE_Y - 8.0);
    assert!(MORE_Y + MORE_H <= PANE[1] + PANE[3] && LIST_X + CELL_W + 7.0 <= RIGHT_X);
    assert!(place_y(PLACES.len() - 1) + PLACE_H <= sy && sx >= 0.0);
    assert!(c.pad_y + FRAME[1] >= 0.0 && FRAME[0] + 56.0 <= BOX_W);
    assert!(SHUT_Y > PANE[1] + PANE[3] && SHUT_Y + 24.0 <= BOX_H && SHUT_X + c.shut_w + ARROW_W <= BOX_W - 6.0);
    // The right column by keyboard.
    let last = PLACES.len() - 1;
    assert_eq!(column(None, VK_RIGHT), Some(Some(Hot::Place(0))));
    assert_eq!(column(Some(Hot::Row(3)), VK_DOWN), None); // the list's
    assert_eq!(column(Some(Hot::Place(0)), VK_UP), Some(Some(Hot::Place(0))));
    assert_eq!(column(Some(Hot::Place(last)), VK_DOWN), Some(Some(Hot::Power(SHUTDOWN))));
    assert_eq!(column(Some(Hot::Power(SHUTDOWN)), VK_RIGHT), Some(Some(Hot::Arrow)));
    assert_eq!(column(Some(Hot::Arrow), VK_UP), Some(Some(Hot::Place(last))));
    assert_eq!(column(Some(Hot::Place(2)), VK_LEFT), Some(None));
    assert_eq!(column(Some(Hot::Place(2)), VK_RIGHT), Some(Some(Hot::Place(2))));
    // Grid: the list on the left, the user over it, power at the strip's end, the folders in a
    // row at the panel's bottom; the flyout under power, inside the box.
    let g = Geo::GRID;
    assert_eq!(g.hit(g.list_x + 5.0, g.list_y + g.cell_h * 2.5), Some(Hot::Row(2)));
    assert_eq!(g.hit(G_LEFT + 40.0, g.list_y + 1.0), None); // the panel isn't the list
    assert_eq!(g.hit(g.user[0] + 5.0, g.user[1] + 5.0), Some(Hot::User));
    assert_eq!(g.hit(g.power_x + 5.0, g.power_y + 5.0), Some(Hot::Arrow));
    assert_eq!(g.hit(g_places_x() + G_PLACE * 6.0 + 5.0, G_PLACES_Y + 5.0), Some(Hot::Rail(6)));
    assert_eq!(g.hit(g_places_x() + G_PLACE + 38.0, G_PLACES_Y + 5.0), None); // between two
    assert!(g.list_y + g.rows as f32 * g.cell_h <= g.h && g.list_x + g.cell_w <= G_LEFT && g.user[0] + 38.0 + g.user[2] <= g.search[0]);
    assert!(g_places_x() >= G_PANEL[0] && G_PLACES_Y + 36.0 <= G_PANEL[1] + G_PANEL[3] && G_PANEL[0] + G_PANEL[2] <= G_W);
    assert!(G_GEO.x + 5.0 * G_GEO.w <= G_PANEL[0] + G_PANEL[2] && g.search[0] + g.search[2] < g.power_x);
    let ([fx, fy, fw, fh], _) = g.tsub();
    assert!(fx >= 0.0 && fx + fw <= G_W && fy + fh <= G_H && fy >= g.power_y + 36.0);
    assert_eq!((g.tsub_hit(fx + 5.0, fy + 5.0), g.tsub_hit(fx + 5.0, fy + fh - 5.0), g.tsub_hit(fx + 5.0, fy + 1.0)), (Some(0), Some(POWER.len() - 1), None));
    // Full: as many columns as fit, centred; the user beside the power row.
    let f = Geo::full(1920.0, 1000.0, 80.0);
    assert_eq!((f.cols, f.rows, f.list_x), (15, 7, 60.0));
    assert_eq!(f.hit(60.0 + 120.0 * 14.0 + 1.0, 129.0), Some(Hot::Row(14)));
    assert_eq!(f.hit(59.0, 129.0), None);
    assert_eq!(f.hit(f.power_x + 1.0, f.power_y + 1.0), Some(Hot::Power(0)));
    assert!(f.user[0] + 38.0 + f.user[2] < f.power_x && f.search[1] > f.power_y + 32.0);
    assert_eq!(fold("Música ÑU"), "musica nu");
    assert_eq!(url("a b&ñ"), "a%20b%26%C3%B1");
    let mon = RECT { left: 0, top: 0, right: 1000, bottom: 800 };
    let bar = RECT { left: 0, top: 740, right: 1000, bottom: 790 };
    let at = |kind, up, bar| {
        let (_, p, s) = layout(kind, "", 0, bar, up, mon, 1.0, 80.0);
        (p.x, p.y, s.cx, s.cy)
    };
    // Classic: 412 + 2 × 14 wide; 535 + 30 (the picture's overhang) + 14 tall.
    assert_eq!(at(Kind::Classic, true, bar), (-6, 740 - 6 - 579 + 14, 440, 579)); // tile at the left edge: box 8 px in, above the bar
    let x = |kind, place, tile| layout(kind, place, tile, bar, true, mon, 1.0, 80.0).1.x;
    assert_eq!(x(Kind::Classic, "", 300), 300 - 14); // box's left edge on the tile's
    assert_eq!(x(Kind::Classic, "", 990), 1000 - 440 + 14 - 8); // clamped at the right
    // The user's place wins over the button; the grid's own is the centre.
    assert_eq!(x(Kind::Classic, "left", 300), 8 - 14);
    assert_eq!(x(Kind::Classic, "center", 300), (1000 - 440) / 2);
    assert_eq!(x(Kind::Classic, "right", 300), 1000 - 440 + 14 - 8);
    assert_eq!(x(Kind::Grid, "button", 100), 100 - 14);
    assert_eq!(at(Kind::Grid, true, bar), ((1000 - 788) / 2, 740 - 6 - 668 + 14, 788, 668)); // centred
    assert_eq!(at(Kind::Full, true, bar), (0, 0, 1000, 740)); // all but the dock
    let top = RECT { left: 0, top: 10, right: 1000, bottom: 60 };
    assert_eq!(at(Kind::Full, false, top), (0, 60, 1000, 740));
    // Beside a bar at the left edge: its box next to the bar, its top on the Start tile's.
    let side = RECT { left: 10, top: 0, right: 60, bottom: 800 };
    let (_, p, s) = layout_at(Kind::Classic, "", 100, side, Position::Left, mon, 1.0, 80.0);
    assert_eq!((p.x + 14, p.y + Geo::CLASSIC.pad_y.round() as i32), (60 + 6, 100));
    assert!(p.y + s.cy - 14 <= 800 - 8);
    // ...at the right edge, left of it; full: the monitor but the bar's side.
    let side = RECT { left: 940, top: 0, right: 990, bottom: 800 };
    let (_, p, s) = layout_at(Kind::Classic, "", 100, side, Position::Right, mon, 1.0, 80.0);
    assert_eq!(p.x + s.cx - 14, 940 - 6);
    let (_, p, s) = layout_at(Kind::Full, "", 100, side, Position::Right, mon, 1.0, 80.0);
    assert_eq!((p.x, p.y, s.cx, s.cy), (0, 0, 940, 800));
    assert_eq!(at(Kind::Grid, false, top), ((1000 - 788) / 2, 60 + 6 - 14, 788, 668));
    // Under a top bar, the classic picture's top clears the bar.
    let (_, y, _, _) = at(Kind::Classic, false, top);
    assert!(y as f32 + Geo::CLASSIC.pad_y + FRAME[1] >= 60.0 + 4.0);
}

#[test]
fn windows10_menu() {
    let p = |n: &str| Prog { name: n.into(), key: format!("k:{n}") };
    // The rail, bottom-aligned: user, three launchers, power; nothing over it (the hamburger).
    let g = Geo::TILES;
    assert_eq!(g.rail_hit(10.0, rail_y(0) + 1.0), Some(Hot::User));
    assert_eq!(g.rail_hit(10.0, rail_y(3) + 1.0), Some(Hot::Rail(2)));
    assert_eq!(g.rail_hit(10.0, T_H - 1.0), Some(Hot::Arrow));
    assert_eq!(g.rail_hit(10.0, 20.0), None);
    assert_eq!(g.rail_hit(T_RAIL + 1.0, T_H - 1.0), None);
    // The list is right of the rail, under the search strip; the flyout over the power button.
    assert_eq!(g.hit(T_LIST_X + 5.0, T_LIST_Y + 1.0), Some(Hot::Row(0)));
    assert_eq!(g.hit(T_LIST_X + 5.0, 10.0), None);
    let ([_, sy, _, sh], _) = g.tsub();
    assert_eq!(sy + sh, T_H - 48.0);
    assert_eq!((g.tsub_hit(5.0, sy + 1.0), g.tsub_hit(5.0, sy + 85.0), g.tsub_hit(T_SUB_W + 1.0, sy + 1.0)), (Some(0), Some(2), None));
    assert!(T_LIST_Y + T_ROWS as f32 * T_ROW <= T_H && T_LIST_X + T_CELL_W <= T_X && T_X + 3.0 * T_TILE + 2.0 * T_GAP <= T_W);
    // Letters: one heading per initial, "#" for the rest; folders among the programs A–Z, an
    // open one's programs under it.
    let app = |n: &str| Node::Item(Prog { name: n.into(), key: format!("k:{n}") });
    let tree = [Node::Folder { name: "Bits".into(), kids: vec![app("Verifier")] }, app("Alarmas"), app("Ápice"), app("Calc"), app("7-Zip")];
    let l = lettered(&tree, &HashSet::new(), &[], "New");
    assert_eq!(l.iter().map(|x| (x.name.as_str(), x.head)).collect::<Vec<_>>(), [("#", true), ("7-Zip", false), ("A", true), ("Alarmas", false), ("Ápice", false), ("B", true), ("Bits", false), ("C", true), ("Calc", false)]);
    let l = lettered(&tree, &HashSet::from(["\\Bits".to_string()]), &[], "New");
    assert_eq!(l.iter().filter(|x| !x.head).map(|x| (x.name.as_str(), x.depth)).collect::<Vec<_>>(), [("7-Zip", 0), ("Alarmas", 0), ("Ápice", 0), ("Bits", 0), ("Verifier", 1), ("Calc", 0)]);
    // Recently added: their own group first.
    let l = lettered(&tree, &HashSet::new(), &[Prog { name: "Calc".into(), key: "k:Calc".into() }], "New");
    assert_eq!(l.iter().take(4).map(|x| (x.name.as_str(), x.head)).collect::<Vec<_>>(), [("New", true), ("Calc", false), ("#", true), ("7-Zip", false)]);
    // Tiles: 3 columns 104 apart, a heading per group, the used ones minus the pinned.
    let (t, h) = tile_cells(&T_GEO, &[p("a"), p("b"), p("c"), p("d")], &[p("B"), p("x")], "Pinned", "Used");
    assert_eq!(t.iter().map(|c| (c.name.as_str(), c.x, c.y)).collect::<Vec<_>>(), [("a", T_X, 50.0), ("b", T_X + 104.0, 50.0), ("c", T_X + 208.0, 50.0), ("d", T_X, 154.0), ("x", T_X, 50.0 + 2.0 * 104.0 + 4.0 + T_HEAD)]);
    assert_eq!(h.iter().map(|(y, l)| (*y, l.as_str())).collect::<Vec<_>>(), [(14.0, "Pinned"), (50.0 + 2.0 * 104.0 + 4.0, "Used")]);
    assert!(tile_cells(&T_GEO, &[], &[], "a", "b").0.is_empty());
    assert!(t.iter().all(|c| c.y + T_TILE <= T_H));
}

#[test]
fn windows81_screen() {
    let p = |n: &str| Prog { name: n.into(), key: format!("k:{n}") };
    // Rows of medium tiles: Microsoft's rule, 6 at most, 2 at least.
    assert_eq!((w8_rows(768.0), w8_rows(1032.0), w8_rows(2000.0), w8_rows(300.0)), (3, 5, 6, 2));
    // Sizes in units; unknown ones are medium.
    assert_eq!((w8_span("small"), w8_span("medium"), w8_span("wide"), w8_span("large"), w8_span("huge")), ((1, 1), (2, 2), (4, 2), (4, 4), (2, 2)));
    // Four smalls make a medium's square; mediums go two to a row, down the column, then the next one.
    assert_eq!(w8_pack(&[(1, 1); 4], 6), (vec![(0, 0), (1, 0), (0, 1), (1, 1)], 2));
    assert_eq!(w8_pack(&[(1, 1); 5], 6).0[4], (2, 0)); // the fifth: the next medium's square
    assert_eq!(w8_pack(&[(2, 2); 4], 6), (vec![(0, 0), (2, 0), (0, 2), (2, 2)], 4));
    assert_eq!(w8_pack(&[(2, 2); 7], 6).0[6], (4, 0));
    // A wide one first: the smalls under it, the medium beside them.
    assert_eq!(w8_pack(&[(4, 2), (1, 1), (1, 1), (2, 2)], 6), (vec![(0, 0), (0, 2), (1, 2), (2, 2)], 4));
    // A large one needs 4 rows; the next one goes beside it; with 4 rows (2 mediums) it still fits.
    assert_eq!(w8_pack(&[(4, 4), (4, 4)], 6), (vec![(0, 0), (4, 0)], 8));
    assert_eq!(w8_pack(&[(4, 4)], 4), (vec![(0, 0)], 4));
    assert_eq!(w8_pack(&[(4, 4), (2, 2)], 4).0, vec![(0, 0), (4, 0)]);
    assert_eq!(w8_pack(&[], 6), (Vec::new(), 0));
    // The screen: 1366 × 768 minus nothing here.
    let g = Geo::win8(1366.0, 768.0, 80.0);
    let sizes: BTreeMap<String, String> = [("k:a", "wide"), ("k:b", "small"), ("k:c", "small")].map(|(k, v)| (k.to_string(), v.to_string())).into_iter().collect();
    let (t, h, right) = w8_cells(&g, &[p("a"), p("b"), p("c"), p("d")], &[p("B"), p("x")], &sizes, "Pinned", "Used");
    let cells = t.iter().map(|c| (c.name.as_str(), c.x, c.y, c.w, c.h)).collect::<Vec<_>>();
    // x = 120, first row 185; a wide 310 × 150; smalls 70 square, 80 apart; a medium 150 square
    // beside them; the second group 70 past the first's 310 (120 + 4 × 80 + 60 - 10 = 490 + 10),
    // its first tile wide.
    assert_eq!(cells, [("a", 120.0, 185.0, 310.0, 150.0), ("b", 120.0, 345.0, 70.0, 70.0), ("c", 200.0, 345.0, 70.0, 70.0), ("d", 280.0, 345.0, 150.0, 150.0), ("x", 500.0, 185.0, 310.0, 150.0)]);
    assert_eq!(h.iter().map(|(x, y, l)| (*x, *y, l.as_str())).collect::<Vec<_>>(), [(120.0, 145.0, "Pinned"), (500.0, 145.0, "Used")]);
    assert_eq!(right, 810.0);
    // The most used fill a column (3 rows of 2 mediums, the wide first one counting as 2); with
    // nothing pinned, two columns.
    let many: Vec<Prog> = (0..30).map(|i| p(&format!("u{i}"))).collect();
    assert_eq!(w8_cells(&g, &[p("a")], &many, &BTreeMap::new(), "P", "U").0.len(), 1 + 5);
    let (t, _, _) = w8_cells(&g, &[], &many, &BTreeMap::new(), "P", "U");
    assert_eq!((t.len(), t.iter().map(|c| c.x).fold(0.0, f32::max)), (11, 120.0 + 4.0 * 80.0 + 160.0));
    // Tile colours: a red icon gives a mid-dark red, a grey one none (the accent).
    let icon = |c: [u8; 4]| {
        let mut b = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(4, 4);
        b.make_mut_bytes().copy_from_slice(&c.repeat(16));
        Image::from_rgba8(b)
    };
    assert_eq!(w8_color(&icon([230, 30, 30, 255])), Some(slint::Color::from_rgb_u8(184, 24, 24)));
    assert_eq!((w8_color(&icon([128, 128, 128, 255])), w8_color(&icon([230, 30, 30, 0]))), (None, None));
    assert_eq!(w8_shade(255.0, 255.0, 200.0), slint::Color::from_rgb_u8(184, 184, 83)); // pale: saturated up to 0.55
    // Nothing pinned nor used: no tiles, no titles; the content ends at its left margin.
    let (t, h, right) = w8_cells(&g, &[], &[], &BTreeMap::new(), "a", "b");
    assert!(t.is_empty() && h.is_empty() && right == W8_LEFT);
    // A tile stays on the screen's rows: under a 6-unit grid the lowest ends above the arrow.
    assert!(cells.iter().all(|c| c.2 + c.4 <= g.h - 2.0 * W8_ARROW));
    // Controls: the user top right (Start only), the round arrow bottom left, the sort button (Apps only).
    assert_eq!(g.w8_ctl(false, false, g.user[0] + 5.0, 70.0), Some(Hot::User));
    assert_eq!(g.w8_ctl(true, true, g.user[0] + 5.0, 70.0), None);
    // Power and search right of the picture (centres 1240 and 1298 on 1366, as 8.1 Update's);
    // power's menu centred under it, inside the screen, its rows past an 8 px margin.
    assert_eq!((g.w8_ctl(false, false, 1240.0, 80.0), g.w8_ctl(false, false, 1298.0, 80.0), g.w8_ctl(true, false, 1240.0, 80.0)), (Some(Hot::Arrow), Some(Hot::Find), None));
    assert_eq!(g.w8_ctl(false, false, 1215.0, 80.0), None); // between the picture and power
    let ([sx, sy, sw, sh], _) = g.tsub();
    assert_eq!((sx, sy, sw, sh), (1160.0, 110.0, 160.0, 136.0));
    assert_eq!((g.tsub_hit(1200.0, sy + 4.0), g.tsub_hit(1200.0, sy + 9.0), g.tsub_hit(1200.0, sy + 8.0 + 2.0 * 40.0 + 1.0)), (None, Some(0), Some(2)));
    assert_eq!(flyout(Kind::Win8)[1].3, "shutdown");
    assert_eq!(g.w8_ctl(false, false, W8_LEFT + 5.0, g.power_y + 5.0), Some(Hot::Apps));
    assert_eq!(g.w8_ctl(true, true, 130.0, W8_SORT_Y + 5.0), Some(Hot::Sort));
    assert_eq!((g.w8_ctl(true, false, 130.0, W8_SORT_Y + 5.0), g.w8_ctl(false, true, 130.0, W8_SORT_Y + 5.0)), (None, None));
    assert!(g.power_y + W8_ARROW <= g.h && g.power_y > W8_TOP + 3.0 * 160.0 - W8_GAP);
    // Apps: columns of `rows` apps, 250 wide, 20 apart; scrolling moves them under the pointer.
    assert_eq!(g.rows, 11);
    assert_eq!(g.w8_app_at(0.0, 130.0, W8_TOP + 1.0), Some(0));
    assert_eq!(g.w8_app_at(0.0, 130.0 + 245.0, W8_TOP + 1.0), None); // between two columns
    assert_eq!(g.w8_app_at(0.0, 400.0, W8_TOP + 2.0 * W8_APP_H + 1.0), Some(11 + 2));
    assert_eq!(g.w8_app_at(270.0, 130.0, W8_TOP + 2.0 * W8_APP_H + 1.0), Some(11 + 2));
    assert_eq!((g.w8_app_at(0.0, 100.0, W8_TOP + 1.0), g.w8_app_at(0.0, 130.0, 100.0), g.w8_app_at(0.0, 130.0, W8_TOP + 11.0 * W8_APP_H + 1.0)), (None, None, None));
    assert!(g.search[0] + g.search[2] <= g.w - W8_LEFT && g.user[0] + 40.0 <= g.w);
    // Over the whole monitor, the bar too (the full one stops at the bar).
    let mon = RECT { left: 0, top: 0, right: 1000, bottom: 800 };
    let bar = RECT { left: 0, top: 740, right: 1000, bottom: 790 };
    let (g, pos, size) = layout(Kind::Win8, "", 300, bar, true, mon, 1.0, 80.0);
    assert_eq!((g.kind, pos.x, pos.y, size.cx, size.cy, g.w, g.h), (Kind::Win8, 0, 0, 1000, 800, 1000.0, 800.0));
    let top = RECT { left: 0, top: 10, right: 1000, bottom: 60 };
    assert_eq!((layout(Kind::Win8, "", 300, top, false, mon, 2.0, 80.0).1.y, layout(Kind::Full, "", 300, top, false, mon, 2.0, 80.0).1.y), (0, 60));
    assert_eq!(layout(Kind::Full, "", 300, bar, true, mon, 1.0, 80.0).2.cy, 740);
}

#[test]
fn classic_lists() {
    let p = |n: &str| Prog { name: n.into(), key: format!("k:{n}") };
    // Pins, a line, the frequent ones not pinned (keys compared ignoring case).
    let v = home(&[p("a"), p("b")], &[p("B"), p("c")]);
    assert_eq!(v.iter().map(|l| (l.name.as_str(), l.sep)).collect::<Vec<_>>(), [("a", false), ("b", true), ("c", false)]);
    assert!(!home(&[p("a")], &[]).last().unwrap().sep); // no line under nothing
    assert_eq!(home(&[], &(0..20).map(|i| p(&i.to_string())).collect::<Vec<_>>()).len(), ROWS);
    // All Programs: an expanded folder's items under it, 1 deeper.
    let tree = [Node::Folder { name: "F".into(), kids: vec![Node::Item(p("x"))] }, Node::Item(p("y"))];
    let mut out = Vec::new();
    flat(&tree, "", 0, &HashSet::new(), &mut out);
    assert_eq!(out.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["F", "y"]);
    out.clear();
    flat(&tree, "", 0, &HashSet::from(["\\F".to_string()]), &mut out);
    assert_eq!(out.iter().map(|l| (l.name.as_str(), l.depth, l.folder)).collect::<Vec<_>>(), [("F", 0, Some(true)), ("x", 1, None), ("y", 0, None)]);
}
