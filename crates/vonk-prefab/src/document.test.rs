use vonk_ecs::World;
use vonk_hierarchy::children;
use vonk_prefab::{Registry, SceneDocument};

const SCENE: &str = r#"{"version":1,"nodes":[
{"depth":0,"components":{"label":"ship"}},
{"depth":1,"components":{"power":10}},
{"depth":2,"components":{"label":"lamp"}},
{"depth":1,"components":{"power":20}}]}"#;

fn registry() -> Registry {
    let mut registry = Registry::default();
    registry.register::<String>("label").unwrap();
    registry.register::<u32>("power").unwrap();
    registry
}

#[test]
fn single_entity_snapshot_excludes_children_and_private_state() {
    let registry = registry();
    let mut world = World::default();
    let root = registry
        .compile(&SceneDocument::decode(SCENE.as_bytes()).unwrap())
        .unwrap()
        .spawn(&mut world)
        .unwrap();
    world.insert(root, 99u64).unwrap();
    let doc = registry.capture_entity(&world, root).unwrap();
    assert_eq!(doc.nodes.len(), 1);
    assert_eq!(doc.nodes[0].components.len(), 1);
    assert_eq!(doc.nodes[0].components["label"], "ship");
}

#[test]
fn inspect_edit_and_restore_independent_instances() {
    let registry = registry();
    let mut doc = SceneDocument::decode(SCENE.as_bytes()).unwrap();
    let original = registry.compile(&doc).unwrap();
    doc.nodes[1].components.insert("power".into(), 42.into());
    let saved = doc.encode().unwrap();
    let edited = registry
        .compile(&SceneDocument::decode(&saved).unwrap())
        .unwrap();
    let mut world = World::default();
    let a = original.spawn(&mut world).unwrap();
    let b = edited.spawn(&mut world).unwrap();
    let first = children(&world, a).next().unwrap();
    assert_eq!(registry.inspect(&world, first).unwrap()["power"], 10);
    let parts: Vec<_> = children(&world, b).collect();
    assert_eq!(world.get::<u32>(parts[0]), Some(&42));
    assert_eq!(world.get::<u32>(parts[1]), Some(&20));
    let lamp = children(&world, parts[0]).next().unwrap();
    assert_eq!(world.get::<String>(lamp).unwrap(), "lamp");
    assert_eq!(registry.capture(&world, b).unwrap(), doc);
}

#[test]
fn reject_ambiguous_names_and_corrupt_documents() {
    let mut registry = registry();
    assert!(registry.register::<u64>("power").is_err());
    assert!(registry.register::<u32>("alias").is_err());
    for bad in [
        SCENE.replace("version\":1", "version\":2"),
        SCENE.replace("depth\":2", "depth\":3"),
        SCENE.replace("depth\":2", "depth\":0"),
        SCENE.replace("\"power\":10", "\"power\":1,\"power\":2"),
        SCENE.replace("\"power\":10", r#""power":{"x":1,"x":2}"#),
        r#"{"version":1,"nodes":[]}"#.to_owned(),
    ] {
        assert!(SceneDocument::decode(bad.as_bytes()).is_err(), "{bad}");
    }
    for bad in [SCENE.replace("power", "unknown"), SCENE.replace("20", "-1")] {
        let doc = SceneDocument::decode(bad.as_bytes()).unwrap();
        assert!(registry.compile(&doc).is_err());
    }
    assert!(
        registry
            .compile(&SceneDocument::decode(SCENE.as_bytes()).unwrap())
            .is_ok()
    );
}
