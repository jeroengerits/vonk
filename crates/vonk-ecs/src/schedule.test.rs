use vonk_ecs::*;

#[test]
fn stale_deferred_commands_cannot_change_a_reused_slot() {
    let mut world = World::default();
    let old = world.spawn().unwrap();
    world.insert(old, 1_i32).unwrap();
    let mut schedule = Schedule::<()>::default();
    schedule.add(Phase::Input, move |_, _, queue| {
        queue.despawn(old);
        queue.spawn(2_i32);
        queue.insert(old, 3_i32);
        queue.remove::<i32>(old);
        queue.despawn(old);
        queue.spawn(4_i32);
    });
    schedule.add(Phase::Input, move |w, _, _| {
        assert_eq!(w.query::<i32>().collect::<Vec<_>>(), [(old, &1)]);
    });
    schedule.add(Phase::Simulation, move |w, _, _| {
        let mut rows = w.query::<i32>();
        let (current, value) = rows.next().unwrap();
        assert_eq!(current.parts().0, old.parts().0);
        assert_ne!(current.parts().1, old.parts().1);
        assert_eq!(*value, 2);
        assert_eq!(rows.next().unwrap().1, &4);
        assert_eq!(rows.next(), None);
        assert_eq!(w.resolve(old.parts()), None);
        assert_eq!(w.get::<i32>(old), None);
    });
    assert_eq!(schedule.run(&mut world, &mut ()), [Error::Stale; 3]);
}
#[test]
fn phase_boundary_controls_visibility() {
    let mut s = Schedule::<Vec<usize>>::default();
    for phase in [Phase::Input, Phase::Input, Phase::Cleanup] {
        s.add(phase, |w, r, q| {
            r.push(w.query::<i32>().count());
            q.spawn(1);
        });
    }
    let mut r = vec![];
    assert!(s.run(&mut World::default(), &mut r).is_empty());
    assert_eq!(r, [0, 0, 2]);
}
