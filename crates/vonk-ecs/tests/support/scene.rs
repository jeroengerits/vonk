use vonk_ecs::{Entity, World};

pub fn scene() -> (World, Entity) {
    let mut world = World::default();
    let [first, gap, left, right, old, tail] = [(); 6].map(|_| world.spawn().unwrap());
    world.despawn(old).unwrap();
    let target = world.spawn().unwrap();
    world.despawn(tail).unwrap();
    world.despawn(gap).unwrap();
    world.insert(target, 10u32).unwrap();
    world.insert(target, 2u16).unwrap();
    world.insert(left, 30u32).unwrap();
    world.insert(right, 7u16).unwrap();
    world.insert(first, 40u32).unwrap();
    world.insert(first, 3u16).unwrap();
    (world, target)
}
