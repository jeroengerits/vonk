use vonk_state::State;

#[test]
fn pause_and_resume_check_both_ends_of_each_transition() {
    let mut state = State::new("playing");
    let allowed = |from: &&str, to: &&str| {
        matches!((*from, *to), ("playing", "paused") | ("paused", "playing"))
    };

    assert!(state.transition("paused", allowed));
    assert_eq!(*state.current(), "paused");
    assert!(!state.transition("title", allowed));
    assert_eq!(*state.current(), "paused");
    assert!(state.transition("playing", allowed));
    assert_eq!(*state.current(), "playing");
}

#[test]
fn guard_decides_repeated_requests() {
    let mut state = State::new(1);
    assert!(!state.transition(1, |from, to| from != to));
    assert!(state.transition(1, |from, to| from == to));
}

#[test]
fn denied_request_keeps_owned_state_and_accepts_a_consuming_guard() {
    struct Token(u32);
    let mut state = State::new(Token(7));
    let required = Box::new(8);
    assert!(!state.transition(Token(9), move |from, _| {
        let expected = required;
        from.0 == *expected
    }));
    assert_eq!(state.current().0, 7);
}
