use vonk_core::{
    ecs::World,
    prefab::{Registry, SceneDocument},
    script::{Graph, dispatch},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = Registry::default();
    registry.register::<String>("name")?;
    registry.register::<Box<str>>("mesh")?;
    registry.register::<[i32; 3]>("position")?;
    registry.register::<[u16; 3]>("scale")?;
    registry.register::<Graph>("script")?;
    let scene = SceneDocument::decode(include_bytes!("editor/scripted.json"))?;
    let mut world = World::default();
    let lift = registry.compile(&scene)?.spawn(&mut world)?;
    for (event, y) in [
        ("Run", 1),
        ("Run", 2),
        ("Run", 3),
        ("Run", 0),
        ("Run", 1),
        ("Reset", 0),
    ] {
        let steps = dispatch(&mut world, lift, event)?;
        assert_eq!(world.get::<[i32; 3]>(lift), Some(&[0, y, 0]));
        println!("Lift {event}: Y = {y} ({steps} nodes)");
    }
    let saved = registry.capture(&world, lift)?.encode()?;
    let copy = registry
        .compile(&SceneDocument::decode(&saved)?)?
        .spawn(&mut world)?;
    dispatch(&mut world, copy, "Run")?;
    assert_eq!(world.get::<[i32; 3]>(copy), Some(&[0, 1, 0]));
    assert_eq!(world.get::<[i32; 3]>(lift), Some(&[0, 0, 0]));
    println!("Reloaded graph moved only its own entity");
    Ok(())
}
