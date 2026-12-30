use vonk_input::{Button, Input, Key};

fn main() {
    let mut input = Input::new(8);
    let space = Button::Key(Key::Space);
    input.bind(space, "jump");
    input.press(space);
    input.release(space);
    assert!(!input.held("jump"));

    for tick in 1..=2 {
        let actions = input.tick();
        println!("Tick {tick}: {actions:?}");
        if tick == 1 {
            assert_eq!(actions, ["jump"]);
        } else {
            assert!(actions.is_empty());
        }
    }
}
