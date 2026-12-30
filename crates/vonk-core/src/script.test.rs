use vonk_core::{
    ecs::{Entity, World},
    prefab::SceneDocument,
    script::{Datum, Graph, Op, dispatch},
};

fn fixture() -> Graph {
    let scene = SceneDocument::decode(include_bytes!("../examples/editor/scripted.json")).unwrap();
    Graph::decode(scene.nodes[0].components["script"].to_string().as_bytes()).unwrap()
}
fn install(graph: Graph) -> (World, Entity) {
    let mut world = World::default();
    let e = world.spawn().unwrap();
    world.insert(e, graph).unwrap();
    world.insert(e, [7_i32, 2, 5]).unwrap();
    (world, e)
}

#[test]
fn typed_payloads_round_trip_and_reject_wrong_or_missing_values_atomically() {
    use vonk_core::script::{Payload, dispatch_with_payload};
    let mut g = fixture();
    g.nodes[1].op = Op::Slider(0);
    g.nodes[2].op = Op::TextEquals("Café 🦀".into(), 2);
    g.nodes[1].next = Some(5);
    g.nodes[7].next = Some(2);
    let g = Graph::decode(&g.encode().unwrap()).unwrap();
    let (mut w, e) = install(g);
    let text = Payload::Text("Café 🦀".into());
    assert_eq!(
        serde_json::from_slice::<Payload>(&serde_json::to_vec(&text).unwrap()).unwrap(),
        text
    );
    dispatch_with_payload(&mut w, e, "Run", &Payload::Slider(73)).unwrap();
    assert_eq!(w.get::<[i32; 3]>(e).unwrap()[1], 73);
    dispatch_with_payload(&mut w, e, "Reset", &text).unwrap();
    assert_eq!(w.get::<[i32; 3]>(e).unwrap()[1], 74);
    dispatch_with_payload(&mut w, e, "Reset", &Payload::Text("café 🦀".into())).unwrap();
    assert_eq!(w.get::<[i32; 3]>(e).unwrap()[1], 0);
    let before = w.get::<Graph>(e).unwrap().clone();
    assert!(dispatch(&mut w, e, "Run").is_err());
    assert!(dispatch_with_payload(&mut w, e, "Run", &text).is_err());
    assert!(dispatch_with_payload(&mut w, e, "Reset", &Payload::Slider(2)).is_err());
    assert!(dispatch_with_payload(&mut w, e, "Run", &Payload::Slider(101)).is_err());
    assert!(dispatch_with_payload(&mut w, e, "Reset", &Payload::Text("x".repeat(33))).is_err());
    assert_eq!(w.get::<Graph>(e), Some(&before));
    assert_eq!(w.get::<[i32; 3]>(e).unwrap()[1], 0);
}

#[test]
fn event_branches_persist_typed_values_and_round_trip() {
    let g = fixture();
    assert_eq!(Graph::decode(&g.encode().unwrap()).unwrap(), g);
    let (mut w, e) = install(g);
    assert_eq!(dispatch(&mut w, e, "Run").unwrap(), 6);
    assert_eq!(w.get::<[i32; 3]>(e), Some(&[7, 3, 5]));
    assert_eq!(w.get::<Graph>(e).unwrap().variables[2], Datum::Bool(true));
    dispatch(&mut w, e, "Run").unwrap();
    assert_eq!(w.get::<[i32; 3]>(e), Some(&[7, 0, 5]));
    assert_eq!(w.get::<Graph>(e).unwrap().variables[2], Datum::Bool(false));
    assert!(dispatch(&mut w, e, "Missing").is_err());
    w.despawn(e).unwrap();
    assert!(dispatch(&mut w, e, "Run").is_err());
}

#[test]
fn type_link_version_and_event_errors_rejected_before_execution() {
    for bad in [
        Op::Branch(0),
        Op::Add(2, 1),
        Op::Less(0, 2, 1),
        Op::Set(33, 1),
        Op::Event("Run".into()),
    ] {
        let mut g = fixture();
        g.nodes[4].op = bad;
        assert!(g.validate().is_err());
    }
    let mut g = fixture();
    g.nodes[0].next = Some(999);
    assert!(g.encode().is_err());
    g.nodes[0].next = Some(7);
    assert!(g.validate().is_err());
    g.nodes[0].next = None;
    g.version = 2;
    assert!(g.validate().is_err());
}

#[test]
fn loops_and_overflow_roll_back_component_and_variables() {
    for op in [Op::Add(0, 1), Op::Add(0, i32::MAX)] {
        let mut g = fixture();
        g.nodes[4].op = op;
        g.nodes[5].next = Some(4);
        let (mut w, e) = install(g.clone());
        assert!(dispatch(&mut w, e, "Run").is_err());
        assert_eq!(w.get::<Graph>(e), Some(&g));
        assert_eq!(w.get::<[i32; 3]>(e), Some(&[7, 2, 5]));
    }
}
