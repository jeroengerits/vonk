use vonk_ui::Menu;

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
