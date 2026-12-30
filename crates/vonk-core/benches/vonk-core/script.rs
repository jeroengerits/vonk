use criterion::{BatchSize, Criterion};
use vonk_core::{
    ecs::World,
    prefab::SceneDocument,
    script::{Graph, Payload, dispatch, dispatch_with_payload},
};

pub fn benches(c: &mut Criterion) {
    let scene =
        SceneDocument::decode(include_bytes!("../../examples/editor/scripted.json")).unwrap();
    let json = scene.nodes[0].components["script"].to_string();
    let graph = Graph::decode(json.as_bytes()).unwrap();
    c.bench_function("script::Graph/decode", |b| {
        b.iter(|| Graph::decode(json.as_bytes()))
    });
    c.bench_function("script::Graph/encode", |b| b.iter(|| graph.encode()));
    c.bench_function("script::Graph/validate", |b| b.iter(|| graph.validate()));
    c.bench_function("Graph/dispatch_with_payload", |b| {
        let mut world = World::default();
        let id = world.spawn().unwrap();
        let mut bound = graph.clone();
        bound.nodes[1].op = vonk_core::script::Op::Slider(0);
        world.insert(id, bound).unwrap();
        b.iter(|| dispatch_with_payload(&mut world, id, "Run", &Payload::Slider(2)));
    });
    c.bench_function("Graph/dispatch", |b| {
        b.iter_batched_ref(
            || {
                let mut world = World::default();
                let id = world.spawn().unwrap();
                world.insert(id, graph.clone()).unwrap();
                (world, id)
            },
            |(world, id)| dispatch(world, *id, "Run"),
            BatchSize::SmallInput,
        )
    });
}
