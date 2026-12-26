//! Drop a prefab onto a solid tile and follow its child marker.
use vonk_core::math::{Affine2, Matrix2, Point2, Vector2};
use vonk_core::{
    ecs::World,
    hierarchy,
    physics::{Body, Collider, step},
    prefab::Prefab,
    scene::{SceneStack, Transition},
    tilemap::{Tile, TileMap},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut map = TileMap::new(1, 4, 1).ok_or("invalid map")?;
    let floor = map.define(Tile::Static(0));
    map.set(0, 0, 3, Some(floor));
    let shape = Collider::Box(Vector2::new(0.5, 0.5));
    let actor = Prefab::default()
        .with(Body::new(Point2::ORIGIN, shape, 1.))
        .child(Prefab::default().with(Affine2::new(Matrix2::IDENTITY, -Vector2::Y)));
    let mut scenes = SceneStack::default();
    scenes.apply(Transition::Push((World::default(), map)), |_, _| {});
    let (world, map) = scenes.active().ok_or("missing scene")?;
    let root = actor.spawn(world)?;
    let marker = hierarchy::children(world, root)
        .next()
        .ok_or("missing marker")?;
    let mut bodies = vec![*world.get::<Body>(root).ok_or("missing body")?];
    for (_, x, y, id) in map.cells() {
        if id == floor {
            bodies.push(Body::new(Point2::new(x as f32, y as f32), shape, 0.));
        }
    }
    for _ in 0..8 {
        step(&mut bodies, Vector2::Y, 0.25)?;
        world.insert(root, bodies[0])?;
        world.insert(
            root,
            Affine2::new(Matrix2::IDENTITY, bodies[0].position - Point2::ORIGIN),
        )?;
    }
    let transform = hierarchy::world_transform(world, marker).ok_or("stale hierarchy")?;
    assert_eq!(transform.translation, Vector2::Y);
    println!(
        "Landed at {:?}; marker at {:?}",
        bodies[0].position, transform.translation
    );
    scenes.apply(Transition::Clear, |_, _| {});
    Ok(())
}
