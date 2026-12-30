use vonk_input::{Button, Input, Key};

const LEFT: Button = Button::Key(Key::Left);
const RIGHT: Button = Button::Key(Key::Right);
const CLICK: Button = Button::Mouse(1);
const PAD: Button = Button::Controller(0, 1);

#[test]
fn axis_directions_can_swap_without_releasing_an_independent_alias() {
    let mut input = Input::new(4);
    let left = Button::Axis(7, 0, false);
    let right = Button::Axis(7, 0, true);
    input.bind(left, 1);
    input.bind(LEFT, 1);
    input.bind(right, 2);
    input.press(left);
    input.press(LEFT);
    assert_eq!(input.rebind(left, right, false), Err(Some(2)));
    input.rebind(left, right, true).unwrap();
    assert!(input.held(1));
    input.release(LEFT);
    assert!(!input.held(1));
    input.press(left);
    assert_eq!(input.tick(), [1, 2]);
}

#[test]
fn live_rebinding_rejects_conflicts_then_swaps_without_replaying_holds() {
    let mut input = Input::new(8);
    input.bind(LEFT, 1);
    input.bind(RIGHT, 2);
    assert!(input.press(LEFT));
    assert_eq!(input.rebind(LEFT, RIGHT, false), Err(Some(2)));
    assert!(input.held(1));
    assert_eq!(input.resolve(RIGHT), Some(2));
    assert_eq!(input.rebind(LEFT, RIGHT, true), Ok(()));
    assert!(!input.held(1));
    assert_eq!(input.tick(), [1]);
    assert!(input.press(LEFT));
    assert_eq!(input.tick(), [2]);
    input.push_context([(RIGHT, Some(3))]);
    assert!(input.press(RIGHT));
    input.rebind(RIGHT, PAD, false).unwrap();
    assert!(input.held(3));
    assert_eq!(input.resolve(PAD), Some(1));
    assert!(input.pop_context());
    assert!(!input.held(3));
    assert_eq!(input.resolve(RIGHT), None);
    assert_eq!(input.rebind(RIGHT, CLICK, false), Err(None));
    assert_eq!(input.tick(), [3]);
}

#[test]
fn nested_contexts_release_changed_holds_and_preserve_pending_taps() {
    let mut input = Input::new(8);
    input.bind(LEFT, 1);
    input.bind(RIGHT, 2);
    input.press(LEFT);
    input.press(RIGHT);
    input.push_context([(LEFT, Some(3)), (CLICK, None)]);
    assert!(!input.held(1));
    assert!(input.held(2));
    input.bind(LEFT, 4);
    assert!(input.press(LEFT));
    input.push_context([(LEFT, None)]);
    assert!(!input.held(3));
    assert!(!input.press(LEFT));
    assert!(input.pop_context());
    assert!(input.press(LEFT));
    input.release(LEFT);
    assert!(input.pop_context());
    assert!(!input.pop_context());
    input.press(LEFT);
    assert_eq!(input.tick(), [1, 2, 3, 3, 4]);
    assert!(input.tick().is_empty());
}

#[test]
fn axis_rescales_dead_zone_clamps_and_clears_on_focus_loss() {
    let mut input = Input::new(2);
    input.bind(LEFT, 1);
    input.bind(RIGHT, 2);
    assert!(input.set_axis(3, 0.25, 0.25));
    assert_eq!(input.axis(3), 0.0);
    assert!(input.set_axis(3, -0.625, 0.25));
    assert!(!input.set_axis(3, 1.0, 1.0));
    assert!(!input.set_axis(3, f32::NAN, 0.0));
    assert_eq!(input.axis(3), -0.5);
    input.press(LEFT);
    assert_eq!(input.digital_axis(1, 2), -1);
    input.press(RIGHT);
    assert_eq!(input.digital_axis(1, 2), 0);
    assert!(input.set_axis(3, 2.0, 0.1));
    assert_eq!(input.axis(3), 1.0);
    input.clear();
    assert_eq!(input.axis(3), 0.0);
    assert_eq!(input.digital_axis(1, 2), 0);
}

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
    let mut input = Input::new(0);
    input.bind(LEFT, Left);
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

#[path = "../tests/support/actions.rs"]
mod actions;

#[test]
fn eight_pending_taps_reject_the_ninth_without_latching_the_button() {
    let mut input = Input::<u8>::new(8);
    input.bind(actions::SPACE, 1);
    for _ in 0..8 {
        assert!(input.press(actions::SPACE));
        assert!(!input.press(actions::SPACE));
        input.release(actions::SPACE);
    }
    assert!(!input.press(actions::SPACE));
    assert!(!input.held(1));
    assert_eq!(input.tick(), [1; 8]);
    assert!(input.press(actions::SPACE));
    input.bind(actions::SPACE, 3);
    assert!(!input.held(1));
    assert!(!input.held(3));
    assert!(input.press(actions::SPACE));
    assert_eq!(input.tick(), [1, 3]);
}

#[test]
fn blocking_and_removing_overlays_preserves_only_the_original_taps() {
    let mut input = actions::layered();
    input.push_context([(actions::SPACE, None)]);
    assert!(!input.held(1));
    assert!(!input.press(actions::SPACE));
    assert!(input.press(actions::RIGHT));
    assert!(input.pop_context());
    assert!(input.press(actions::SPACE));
    assert!(input.pop_context());
    assert!(!input.held(1));
    assert!(input.held(2));
    assert!(!input.held(3));
    assert!(input.press(actions::SPACE));
    assert!(!input.pop_context());
    assert_eq!(input.tick(), [1, 2, 1, 3]);
    assert!(input.tick().is_empty());
}

#[test]
fn analog_replacement_is_independent_of_opposing_holds() {
    let mut input = actions::layered();
    assert_eq!(input.axis(1), 0.);
    assert_eq!(input.axis(2), -0.5);
    assert_eq!(input.digital_axis(1, 2), -1);
    assert!(input.set_axis(2, 0.8125, 0.25));
    assert!(!input.set_axis(2, f32::NAN, 0.25));
    assert!(!input.set_axis(2, 0., 1.));
    assert_eq!(input.axis(2), 0.75);
    assert!(input.press(actions::RIGHT));
    assert_eq!(input.digital_axis(1, 2), 0);
    input.release(actions::SPACE);
    assert_eq!(input.digital_axis(1, 2), 1);
    input.release(actions::RIGHT);
    assert_eq!(input.digital_axis(1, 2), 0);
    assert_eq!(input.axis(2), 0.75);
}

#[test]
fn pending_tap_precedes_due_repeat_and_focus_loss_cancels_both() {
    let mut input = actions::tap_and_repeat();
    assert_eq!(input.tick(), [2, 1]);
    assert!(input.tick().is_empty());
    assert!(input.tick().is_empty());
    assert_eq!(input.tick(), [1]);
    let mut input = actions::tap_and_repeat();
    input.clear();
    assert!(!input.held(1));
    assert_eq!(input.axis(2), 0.);
    assert!(input.tick().is_empty());
    assert!(input.press(actions::SPACE));
    assert_eq!(input.tick(), [1]);
    assert_eq!(input.tick(), [1]);
    input.release(actions::SPACE);
    assert!(input.pop_context());
    assert!(input.press(actions::SPACE));
    assert_eq!(input.tick(), [3]);
}

#[test]
fn changing_repeat_on_a_hold_restarts_the_delay_and_stops_on_release() {
    let mut input = actions::layered();
    assert!(input.set_repeat(1, 10, 3));
    assert!(!input.set_repeat(1, 1, 0));
    assert_eq!(input.tick(), [1]);
    for _ in 1..10 {
        assert!(input.tick().is_empty());
    }
    assert_eq!(input.tick(), [1]);
    assert!(input.tick().is_empty());
    assert!(input.tick().is_empty());
    assert_eq!(input.tick(), [1]);
    input.release(actions::SPACE);
    for _ in 0..3 {
        assert!(input.tick().is_empty());
    }
}
