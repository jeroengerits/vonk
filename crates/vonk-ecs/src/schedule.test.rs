use vonk_ecs::*;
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
