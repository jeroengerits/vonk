use vonk_ecs::World;
use vonk_hierarchy::children;
use vonk_prefab::Prefab;

#[test]
fn nested_templates_attach_to_the_nearest_parent() {
    let mut world = World::default();
    let tree = Prefab::default().child(Prefab::default().child(Prefab::default().with(17_u32)));
    let root = tree.spawn(&mut world).unwrap();
    let branch = children(&world, root).next().unwrap();
    let leaf = children(&world, branch).next().unwrap();
    assert_eq!(world.get::<u32>(leaf), Some(&17));
    assert_eq!(children(&world, root).count(), 1);
}

#[test]
fn independent_copies_keep_their_own_children() {
    let mut world = World::default();
    let leaf = Prefab::default().with(4u8);
    let tree = Prefab::default()
        .with(String::from("a"))
        .child(leaf.clone())
        .child(leaf.with(9u8));
    let a = tree.spawn(&mut world).unwrap();
    let b = tree.spawn(&mut world).unwrap();
    world.get_mut::<String>(a).unwrap().push('!');
    assert_eq!(world.get::<String>(b).unwrap(), "a");
    for root in [a, b] {
        assert_eq!(
            children(&world, root)
                .map(|e| *world.get::<u8>(e).unwrap())
                .collect::<Vec<_>>(),
            [4, 9]
        );
    }
}
