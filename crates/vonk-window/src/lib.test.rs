use vonk_input::{Button, Key};
use vonk_window::{Error, Event};

#[test]
fn button_transitions_use_input_vocabulary() {
    let press = Event::Button(Button::Key(Key::Space), true);
    assert_ne!(press, Event::Button(Button::Key(Key::Space), false));
}

#[test]
fn frame_error_reports_both_byte_counts() {
    let error: Box<dyn std::error::Error> = Box::new(Error::FrameLength {
        expected: 12,
        actual: 10,
    });
    assert!(error.to_string().contains("12"));
    assert!(error.to_string().contains("10"));
}
