use vonk_ui::Menu;

#[test]
fn sparse_menu_wraps_and_reassigns_focus_without_consuming_activation() {
    let mut menu = Menu::new(8);
    assert_eq!(menu.selected(), Some(0));
    for index in 0..8 {
        assert!(menu.select(index));
    }
    assert!(!menu.select(8));
    assert!(menu.select(0));
    for index in [0, 1, 3, 4, 7] {
        assert!(menu.set_enabled(index, false));
    }
    assert_eq!(menu.selected(), Some(2));
    menu.previous_item();
    assert_eq!(menu.selected(), Some(6));
    assert_eq!(menu.activate(), Some(6));
    assert_eq!(menu.selected(), Some(6));
    let mut disabled = menu.clone();
    assert!(disabled.set_enabled(6, false));
    assert_eq!(disabled.selected(), Some(2));
    assert!(!disabled.select(6));
    assert_eq!(disabled.activate(), Some(2));
    menu.next_item();
    assert_eq!(menu.selected(), Some(2));
    assert!(menu.select(5));
    assert_eq!(menu.selected(), Some(5));
    assert!(!menu.select(4));
    assert_eq!(menu.activate(), Some(5));
}

#[test]
fn overlapping_rows_hit_the_first_enabled_item_without_moving_focus() {
    let rows = vonk_ui::vertical::<8>(-5, 0, 20, 24, 10);
    assert_eq!(
        rows,
        [
            (-5..15, 0..24),
            (-5..15, 10..34),
            (-5..15, 20..44),
            (-5..15, 30..54),
            (-5..15, 40..64),
            (-5..15, 50..74),
            (-5..15, 60..84),
            (-5..15, 70..94),
        ]
    );
    let mut menu = Menu::new(8);
    assert_eq!(menu.hit_test(-5, 60, &rows), Some(4));
    for index in [0, 1, 3, 4, 7] {
        assert!(menu.set_enabled(index, false));
    }
    assert_eq!(menu.hit_test(-5, 60, &rows), Some(5));
    assert_eq!(menu.hit_test(14, 74, &rows), Some(6));
    assert_eq!(menu.hit_test(15, 60, &rows), None);
    assert_eq!(menu.hit_test(-5, 84, &rows), None);
    assert_eq!(menu.selected(), Some(2));
}

#[test]
fn vertical_clips_each_edge_after_applying_the_origin_and_stride() {
    let rows = vonk_ui::vertical::<3>(0, i32::MIN, 1, 4, 1 << 30);
    assert_eq!(rows[2].1, 0..4);
    let rows = vonk_ui::vertical::<3>(0, i32::MIN + 2, 1, 4, -4);
    assert_eq!(rows[1].1, i32::MIN..i32::MIN + 2);
    assert!(rows[2].1.is_empty());
    assert_eq!(Menu::new(3).hit_test(0, i32::MIN + 2, &rows), Some(0));
    assert_eq!(Menu::new(3).hit_test(0, i32::MIN, &rows), Some(1));
}

#[test]
fn layout_gaps_and_disabled_items_do_not_hit() {
    let mut menu = Menu::new(3);
    let bounds = vonk_ui::vertical::<3>(5, 10, 20, 8, 10);
    menu.set_enabled(1, false);
    assert_eq!(menu.hit_test(5, 18, &bounds), None);
    assert_eq!(menu.hit_test(5, 21, &bounds), None);
    assert_eq!(menu.hit_test(24, 37, &bounds), Some(2));
}

#[test]
fn empty_menu_ignores_navigation_and_activation() {
    let mut menu = Menu::new(0);
    menu.next_item();
    menu.previous_item();
    assert_eq!(menu.selected(), None);
    assert_eq!(menu.activate(), None);
    assert!(!menu.set_enabled(0, true));
    assert!(!menu.select(0));
    assert_eq!(menu.hit_test(0, 0, &[(0..10, 0..10)]), None);
}

#[test]
fn navigation_wraps_in_both_directions_skipping_disabled_items() {
    let mut menu = Menu::new(4);
    assert_eq!(menu.selected(), Some(0));
    assert!(menu.set_enabled(1, false));
    assert!(menu.set_enabled(3, false));
    menu.previous_item();
    assert_eq!(menu.selected(), Some(2));
    menu.next_item();
    assert_eq!(menu.activate(), Some(0));
    menu.next_item();
    assert_eq!(menu.selected(), Some(2));
    menu.previous_item();
    assert_eq!(menu.selected(), Some(0));
}

#[test]
fn disabling_focus_advances_and_reenabling_restores_an_empty_selection() {
    let mut menu = Menu::new(2);
    assert!(menu.set_enabled(0, false));
    assert_eq!(menu.selected(), Some(1));
    menu.next_item();
    menu.previous_item();
    assert_eq!(menu.activate(), Some(1));
    assert!(menu.set_enabled(1, false));
    menu.next_item();
    menu.previous_item();
    assert_eq!(menu.activate(), None);
    assert!(menu.set_enabled(1, true));
    assert!(menu.set_enabled(0, true));
    assert_eq!(menu.selected(), Some(1));
    assert!(menu.set_enabled(1, false));
    assert_eq!(menu.selected(), Some(0));
}

#[test]
fn invalid_or_disabled_selection_preserves_focus() {
    let mut menu = Menu::new(3);
    assert!(menu.select(2));
    assert!(menu.set_enabled(1, false));
    assert!(!menu.select(1));
    assert!(!menu.select(3));
    assert!(!menu.set_enabled(usize::MAX, false));
    assert_eq!(menu.activate(), Some(2));
}

#[test]
fn pointer_hits_use_half_open_edges_and_ignore_missing_or_disabled_items() {
    let mut menu = Menu::new(2);
    let bounds = [(-5..5, 0..10), (-5..5, 10..20), (-5..5, 20..30)];
    assert_eq!(menu.hit_test(-5, 0, &bounds), Some(0));
    assert_eq!(menu.hit_test(4, 9, &bounds), Some(0));
    assert_eq!(menu.hit_test(0, 10, &bounds), Some(1));
    assert_eq!(menu.hit_test(5, 0, &bounds), None);
    assert_eq!(menu.hit_test(0, 20, &bounds), None);
    assert_eq!(menu.hit_test(0, 10, &bounds[..1]), None);
    assert_eq!(menu.selected(), Some(0));
    menu.set_enabled(1, false);
    assert_eq!(menu.hit_test(0, 10, &bounds), None);
}
