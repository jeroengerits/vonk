use vonk_ecs::{Entity, World};
use vonk_hierarchy::reparent;
use vonk_math::{Affine2, Matrix2, Vector2};

pub struct Rig {
    pub world: World,
    pub root: Entity,
    pub arm: Entity,
    pub mount: Entity,
    pub lamp: Entity,
}

pub fn rig() -> Rig {
    let mut world = World::default();
    let [root, arm, mount, lamp] = std::array::from_fn(|_| world.spawn().unwrap());
    let rotation = Matrix2::new(Vector2::new(0., -1.), Vector2::X);
    let shear = Matrix2::new(Vector2::new(1., 1.), Vector2::Y);
    for (entity, linear, translation) in [
        (root, rotation, Vector2::new(10., -2.)),
        (arm, shear, Vector2::new(3., 1.)),
        (lamp, Matrix2::IDENTITY, Vector2::new(2., 4.)),
    ] {
        world
            .insert(entity, Affine2::new(linear, translation))
            .unwrap();
    }
    assert!(reparent(&mut world, mount, Some(root)));
    assert!(reparent(&mut world, arm, Some(root)));
    assert!(reparent(&mut world, lamp, Some(arm)));
    Rig {
        world,
        root,
        arm,
        mount,
        lamp,
    }
}
