use vonk_core::{
    asset::{Catalog, Handle, LoadError},
    ecs::World,
    prefab::{Prefab, Registry, SceneDocument},
};

#[test]
fn rejected_reload_preserves_active_entities_and_future_spawns() {
    let source = include_str!("../examples/village.json");
    let mut registry = Registry::default();
    registry.register::<String>("name").unwrap();
    registry.register::<[i32; 3]>("position").unwrap();
    let key = Handle::<Prefab>::new("village");
    let mut catalog = Catalog::new(4096);
    catalog
        .install(&key, source.as_bytes().to_vec(), move |bytes, _| {
            SceneDocument::decode(bytes)
                .and_then(|scene| registry.compile(&scene))
                .map_err(|error| LoadError::Invalid(error.to_string()))
        })
        .unwrap();
    let mut world = World::default();
    let first = catalog.get(&key).unwrap().spawn(&mut world).unwrap();
    let invalid = source.replace("position", "missing").into_bytes();
    assert!(catalog.reload(&key, invalid).is_err());
    let second = catalog.get(&key).unwrap().spawn(&mut world).unwrap();
    let updated = source.replace("Village", "Town").into_bytes();
    assert_eq!(catalog.reload(&key, updated).unwrap(), 1);
    let third = catalog.get(&key).unwrap().spawn(&mut world).unwrap();
    assert_eq!(world.get::<String>(first).unwrap(), "Village");
    assert_eq!(world.get::<String>(second).unwrap(), "Village");
    assert_eq!(world.get::<String>(third).unwrap(), "Town");
}
