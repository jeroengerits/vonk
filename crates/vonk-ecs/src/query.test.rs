use vonk_ecs::*;

#[test]
fn equivalent_histories_produce_identical_visits() {
    let visit = |churn: bool| {
        let mut world = World::default();
        let ids = [(); 4].map(|_| world.spawn().unwrap());
        for id in ids {
            world.insert(id, 1u32).unwrap();
            world.insert(id, 2u8).unwrap();
        }
        if churn {
            for id in [ids[0], ids[2]] {
                world.remove::<u32>(id).unwrap();
                world.insert(id, 1u32).unwrap();
            }
        }
        world.remove::<u8>(ids[1]).unwrap();
        let mut visits = vec![];
        world
            .each_mut::<u32, u8>(|e, x, y| {
                *x += u32::from(*y);
                visits.push((e.parts(), *x));
            })
            .unwrap();
        assert_eq!(
            world
                .join::<u32, u8>()
                .map(|(e, x, _)| (e.parts(), *x))
                .collect::<Vec<_>>(),
            visits
        );
        visits
    };
    assert_eq!(visit(true), visit(false));
}
#[test]
fn ordered_join_rejects_aliasing() {
    let mut w = World::default();
    let a = w.spawn().unwrap();
    let b = w.spawn().unwrap();
    for e in [b, a] {
        w.insert(e, 1).unwrap();
        w.insert(e, 2u8).unwrap();
    }
    w.each_mut::<i32, u8>(|_, x, y| *x += i32::from(*y))
        .unwrap();
    assert_eq!(
        w.join::<i32, u8>()
            .map(|(e, x, _)| (e, *x))
            .collect::<Vec<_>>(),
        [(a, 3), (b, 3)]
    );
    assert_eq!(
        w.each_mut::<u8, u8>(|_, _, _| panic!()),
        Err(Error::Aliased)
    );
}
