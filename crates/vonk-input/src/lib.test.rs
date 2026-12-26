use vonk_input::{Button, Input, Key};

const LEFT: Button = Button::Key(Key::Left);
const RIGHT: Button = Button::Key(Key::Right);
const CLICK: Button = Button::Mouse(1);
const PAD: Button = Button::Controller(0, 1);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Action {
    Left,
    Right,
    Confirm,
}

use Action::{Confirm, Left, Right};

fn controls(capacity: usize) -> Input<Action> {
    let mut input = Input::new(capacity);
    input.bind(LEFT, Left);
    input.bind(RIGHT, Right);
    input.bind(CLICK, Confirm);
    input.bind(PAD, Left);
    input
}

#[test]
fn taps_survive_frames_without_ticks_in_activation_order() {
    let mut input = controls(3);
    for button in [CLICK, LEFT, CLICK] {
        input.press(button);
        input.release(button);
    }
    assert!(!input.held(Confirm));
    assert_eq!(input.tick(), [Confirm, Left, Confirm]);
    assert_eq!(input.tick(), []);
}

#[test]
fn duplicate_keydowns_and_unbound_buttons_do_not_activate_actions() {
    let mut input = controls(2);
    input.press(Button::Controller(1, 1));
    input.press(LEFT);
    input.press(LEFT);
    assert_eq!(input.tick(), [Left]);
    input.press(LEFT);
    assert_eq!(input.tick(), []);
    input.release(LEFT);
    assert!(!input.held(Left));
}

#[test]
fn aliases_share_one_activation_and_repeat_until_the_last_release() {
    let mut input = controls(1);
    input.set_repeat(Left, 2, 1);
    input.press(LEFT);
    input.press(PAD);
    assert_eq!(input.tick(), [Left]);
    input.release(LEFT);
    assert!(input.held(Left));
    assert_eq!(input.tick(), []);
    assert_eq!(input.tick(), [Left]);
    input.release(PAD);
    assert!(!input.held(Left));
    assert_eq!(input.tick(), []);
}

#[test]
fn overflow_preserves_accepted_taps_and_rejects_all_state_for_new_actions() {
    let mut input = controls(1);
    input.set_repeat(Right, 1, 1);
    input.press(LEFT);
    assert!(!input.press(RIGHT));
    assert!(!input.held(Right));
    input.release(LEFT);
    assert!(!input.held(Left));
    assert_eq!(input.tick(), [Left]);
    assert_eq!(input.tick(), []);
    input.release(RIGHT);
    assert!(input.press(RIGHT));
    assert_eq!(input.tick(), [Right]);
}

#[test]
fn zero_capacity_rejects_every_activation() {
    let mut input = controls(0);
    assert!(!input.press(LEFT));
    assert!(!input.held(Left));
    assert_eq!(input.tick(), []);
}

#[test]
fn rebind_releases_old_action_and_preserves_resolved_taps() {
    let mut input = controls(2);
    input.press(LEFT);
    input.bind(LEFT, Right);
    assert!(!input.held(Left));
    assert!(!input.held(Right));
    input.release(LEFT);
    input.press(LEFT);
    assert!(input.held(Right));
    assert_eq!(input.tick(), [Left, Right]);
}

#[test]
fn clear_discards_holds_repeats_and_pending_edges_but_keeps_settings() {
    let mut input = controls(2);
    input.set_repeat(Left, 1, 1);
    input.press(LEFT);
    input.press(CLICK);
    input.clear();
    assert!(!input.held(Left));
    assert_eq!(input.tick(), []);
    assert_eq!(input.tick(), []);
    input.press(LEFT);
    assert_eq!(input.tick(), [Left]);
    assert_eq!(input.tick(), [Left]);
}

#[test]
fn zero_interval_is_rejected_without_changing_the_previous_schedule() {
    let mut input = controls(1);
    assert!(input.set_repeat(Left, 0, 2));
    assert!(!input.set_repeat(Left, 1, 0));
    input.press(LEFT);
    assert_eq!(input.tick(), [Left]);
    assert_eq!(input.tick(), [Left]);
    assert_eq!(input.tick(), []);
    assert_eq!(input.tick(), [Left]);
}

#[test]
fn fresh_edges_precede_simultaneous_repeats_in_action_order() {
    let mut input = controls(2);
    input.set_repeat(Left, 1, 1);
    input.set_repeat(Right, 1, 1);
    input.press(RIGHT);
    input.press(LEFT);
    assert_eq!(input.tick(), [Right, Left]);
    input.press(CLICK);
    assert_eq!(input.tick(), [Confirm, Left, Right]);
    assert_eq!(input.tick(), [Left, Right]);
}

#[test]
fn frame_partitions_preserve_tick_order_and_repeat_cadence() {
    fn run(frames: &[usize]) -> Vec<Vec<Action>> {
        let mut input = controls(2);
        input.set_repeat(Left, 2, 3);
        input.press(LEFT);
        input.press(CLICK);
        let mut ticks = Vec::new();
        for &count in frames {
            for _ in 0..count {
                ticks.push(input.tick());
            }
        }
        ticks
    }
    let ticks = run(&[0, 2, 4]);
    assert_eq!(ticks, run(&[1; 6]));
    assert_eq!(
        ticks,
        [
            vec![Left, Confirm],
            vec![],
            vec![Left],
            vec![],
            vec![],
            vec![Left]
        ]
    );
}
