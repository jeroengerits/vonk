use vonk_ecs::*;

#[path = "../tests/support/scene.rs"]
mod scene;

#[test]
fn sparse_visits_follow_slots_and_mutate_only_the_intersection() {
    let (mut world, _) = scene::scene();
    assert_eq!(
        world
            .query::<u32>()
            .map(|(e, x)| (e.parts(), *x))
            .collect::<Vec<_>>(),
        [((0, 1), 40), ((2, 1), 30), ((4, 2), 10)]
    );
    assert_eq!(
        world
            .join::<u32, u16>()
            .map(|(e, x, y)| (e.parts(), *x, *y))
            .collect::<Vec<_>>(),
        [((0, 1), 40, 3), ((4, 2), 10, 2)]
    );
    let mut visits = Vec::new();
    world
        .each_mut::<u32, u16>(|e, x, y| {
            visits.push(e.parts());
            *x += u32::from(*y);
        })
        .unwrap();
    assert_eq!(visits, [(0, 1), (4, 2)]);
    assert_eq!(
        world.query::<u32>().map(|(_, x)| *x).collect::<Vec<_>>(),
        [43, 30, 12]
    );
    assert_eq!(
        world.query::<u16>().map(|(_, y)| *y).collect::<Vec<_>>(),
        [3, 7, 2]
    );
    assert_eq!(
        world.each_mut::<u32, u32>(|_, _, _| panic!()),
        Err(Error::Aliased)
    );
}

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
