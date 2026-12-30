use vonk_input::{Button, Input, Key};

pub const SPACE: Button = Button::Key(Key::Space);
pub const RIGHT: Button = Button::Key(Key::Right);

pub fn layered() -> Input<u8> {
    let mut input = Input::new(8);
    input.bind(SPACE, 3);
    input.bind(RIGHT, 2);
    input.push_context([(SPACE, Some(1))]);
    assert!(input.set_repeat(1, 1, 3));
    assert!(input.set_axis(2, -0.625, 0.25));
    assert!(input.press(SPACE));
    input
}

pub fn tap_and_repeat() -> Input<u8> {
    let mut input = layered();
    assert_eq!(input.tick(), [1]);
    assert!(input.press(RIGHT));
    input.release(RIGHT);
    input
}
