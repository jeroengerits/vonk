use std::io::Read;
use vonk_core::{
    ecs::World,
    prefab::{Registry, SceneDocument},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or("expected a scene path")?;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(8 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)?;
    let mut registry = Registry::default();
    registry.register::<String>("name")?;
    registry.register::<[i32; 3]>("position")?;
    let scene = SceneDocument::decode(&bytes)?;
    let mut world = World::default();
    let root = registry.compile(&scene)?.spawn(&mut world)?;
    let restored = registry.capture(&world, root)?;
    if scene != restored {
        return Err("loaded hierarchy differs from input".into());
    }
    println!("{}", String::from_utf8(restored.encode()?)?);
    Ok(())
}
