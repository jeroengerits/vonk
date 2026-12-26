use vonk_scene::{Event, SceneStack, Transition};

#[test]
fn overlays_pause_and_resume_without_reloading() {
    let mut stack = SceneStack::default();
    let mut events = vec![];
    for action in [
        Transition::Pop,
        Transition::Push(1),
        Transition::Push(2),
        Transition::Replace(3),
        Transition::Pop,
        Transition::Clear,
    ] {
        stack.apply(action, |s, e| events.push((*s, e)));
    }
    use Event::*;
    assert_eq!(
        events,
        [
            (1, Load),
            (1, Pause),
            (2, Load),
            (2, Unload),
            (3, Load),
            (3, Unload),
            (1, Resume),
            (1, Unload)
        ]
    );
    assert!(stack.active().is_none());
}

#[test]
fn clearing_unloads_top_first_without_resuming() {
    let mut stack = SceneStack::default();
    stack.apply(Transition::Replace(4), |_, _| {});
    stack.apply(Transition::Push(5), |_, _| {});
    *stack.active().unwrap() += 1;
    let mut log = vec![];
    stack.apply(Transition::Clear, |s, e| log.push((*s, e)));
    assert_eq!(log, [(6, Event::Unload), (4, Event::Unload)]);
}
