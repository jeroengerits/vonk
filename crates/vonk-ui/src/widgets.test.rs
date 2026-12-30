use vonk_ui::widgets::{Widget::*, *};

fn tree() -> Ui {
    Ui::new(Column(vec![
        Text(1, "Aé".into(), 5),
        Row(vec![Button(2, "Cancel".into()), Button(3, "Apply".into())]),
        Slider(4, "Gain".into(), -10, 10, 0),
    ]))
    .unwrap()
}

#[test]
fn narrow_form_stacks_without_losing_edits_or_footer() {
    let mut ui = Ui::new(Footer(
        36,
        vec![
            Responsive(300, vec![Label("Name".into()), Text(1, "P".into(), 24)]),
            Button(2, "Confirm".into()),
        ],
    ))
    .unwrap();
    ui.layout(360, 144);
    assert!(ui.bounds(1).unwrap().x > 0);
    ui.input(Input::Next);
    ui.input(Input::Insert("ilot"));
    ui.layout(200, 144);
    let entry = ui.bounds(1).unwrap();
    assert_eq!(entry.x, 0);
    assert!(entry.y > 0);
    assert_eq!(ui.bounds(2).unwrap().y, 108);
    assert_eq!(ui.focus(), Some(1));
    assert_eq!(ui.widget(1), Some(&Text(1, "Pilot".into(), 24)));
    assert_eq!(ui.input(Input::Activate), Some(Change::Submit(1)));
}

#[test]
fn long_text_click_uses_visible_caret_window() {
    let mut ui = Ui::new(Text(9, "abcdef".into(), 12)).unwrap();
    ui.layout(54, 36);
    ui.input(Input::Next);
    for _ in 0..5 {
        ui.input(Input::Left);
    }
    ui.input(Input::Down(8, 10));
    ui.input(Input::Insert("!"));
    assert_eq!(ui.widget(9), Some(&Text(9, "!abcdef".into(), 12)));
}

#[test]
fn nested_layout_reflows_and_button_release_requires_same_target() {
    let mut ui = tree();
    ui.layout(300, 144);
    let left = ui.bounds(2).unwrap();
    let right = ui.bounds(3).unwrap();
    assert!(left.x + left.w < right.x);
    ui.input(Input::Down(10, 70));
    assert_eq!(ui.input(Input::Up(250, 70)), None);
    ui.input(Input::Down(250, 70));
    assert_eq!(ui.input(Input::Up(250, 70)), Some(Change::Click(3)));
    ui.layout(600, 180);
    assert!(ui.bounds(2).unwrap().w > left.w);
    assert!(ui.bounds(3).unwrap().x > right.x);
    ui.layout(0, 0);
    assert!(ui.paint(&Theme::default()).is_empty());
}

#[test]
fn unicode_caret_tab_capture_and_blur() {
    let mut ui = tree();
    ui.layout(300, 144);
    ui.input(Input::Next);
    ui.input(Input::Left);
    ui.input(Input::Insert("ß\nxyzz"));
    assert_eq!(ui.widget(1), Some(&Text(1, "Aßxyé".into(), 5)));
    ui.input(Input::Backspace);
    assert_eq!(ui.widget(1), Some(&Text(1, "Aßxé".into(), 5)));
    ui.input(Input::Previous);
    assert_eq!(ui.input(Input::Right), Some(Change::Edited(4)));
    ui.input(Input::Down(0, 130));
    ui.input(Input::Move(500, -50));
    assert!(matches!(ui.widget(4), Some(Slider(_, _, _, _, 10))));
    ui.input(Input::Blur);
    ui.input(Input::Move(-100, 0));
    assert_eq!(ui.focus(), None);
    assert!(matches!(ui.widget(4), Some(Slider(_, _, _, _, 10))));
}

#[test]
fn scrolling_clips_hits_and_keyboard_reveals_focus() {
    let mut ui = Ui::new(Scroll(
        40,
        (1..=6).map(|id| Button(id, id.to_string())).collect(),
    ))
    .unwrap();
    ui.layout(180, 90);
    ui.input(Input::Wheel(50, 20, 96));
    ui.input(Input::Down(50, 10));
    assert_eq!(ui.input(Input::Up(50, 10)), Some(Change::Click(3)));
    ui.input(Input::Next);
    assert!(ui.bounds(4).unwrap().y >= 0);
    ui.input(Input::Next);
    let b = ui.bounds(5).unwrap();
    assert!(b.y >= 0 && b.y + b.h <= 90);
    assert_eq!(ui.input(Input::Activate), Some(Change::Click(5)));
    let theme = Theme {
        accent: [255, 0, 17],
        ..Theme::default()
    };
    assert!(
        ui.paint(&theme)
            .iter()
            .any(|p| matches!(p, Paint::Fill(_, [255, 0, 17])))
    );
    for p in ui.paint(&theme) {
        if let Paint::Fill(r, _) = p {
            assert!(r.x >= 0 && r.y >= 0 && r.x + r.w <= 180 && r.y + r.h <= 90);
        }
    }
}

#[test]
fn rejects_duplicate_ids_invalid_ranges_and_zero_row_height() {
    assert!(Ui::new(Row(vec![Button(1, "A".into()), Text(1, String::new(), 8)])).is_none());
    assert!(Ui::new(Slider(1, "".into(), 1, 1, 1)).is_none());
    assert!(Ui::new(Scroll(0, vec![])).is_none());
}
