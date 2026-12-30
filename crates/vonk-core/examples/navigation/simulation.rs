use vonk_core::{
    ecs::{Entity, Phase, Schedule, World},
    geometry::{Aabb3, Triangle3},
    math::{Point3 as P, Vector3 as V},
    pathfinding::{Agent, Behavior, NavMesh, Status, visible},
};

pub const WALL: ArenaWall = ArenaWall([2.4, -0.1, 1.], [3.6, 0.9, 3.]);
pub struct ArenaWall(pub [f32; 3], pub [f32; 3]);
pub const GOALS: [P; 2] = [P::new(6.5, 1., 1.4), P::new(6.5, 1., 2.6)];

pub fn terrain() -> Vec<Triangle3> {
    let mut faces = Vec::new();
    for x in 0..7 {
        for z in 0..4 {
            let point =
                |i: i32, j: i32| P::new(i as f32, (i - 4).clamp(0, 2) as f32 * 0.5, j as f32);
            let [a, b, c, d] = [
                point(x, z),
                point(x + 1, z),
                point(x + 1, z + 1),
                point(x, z + 1),
            ];
            faces.push(Triangle3::try_new(a, b, c).unwrap());
            faces.push(Triangle3::try_new(a, c, d).unwrap());
        }
    }
    faces
}

#[derive(Clone, Copy)]
enum Action {
    See,
    Follow,
    Detour,
}

pub struct Patrol {
    pub world: World,
    ids: [Entity; 2],
    schedule: Schedule<[bool; 2]>,
    pub seen: [bool; 2],
}

impl Patrol {
    pub fn new() -> Self {
        use Behavior::{Leaf, Selector, Sequence};
        let tree = Selector(vec![
            Sequence(vec![Leaf(Action::See), Leaf(Action::Follow)]),
            Leaf(Action::Detour),
        ]);
        let mesh = NavMesh::new(terrain()).unwrap();
        let obstacles = [Aabb3::try_new(P::from_array(WALL.0), P::from_array(WALL.1)).unwrap()];
        let mut world = World::default();
        let ids = GOALS.map(|goal| {
            let id = world.spawn().unwrap();
            let mut agent = Agent::new(P::new(0.5, 0., goal.z), 2., 0.12).unwrap();
            assert!(agent.plan(&mesh, goal, &obstacles));
            world.insert(id, agent).unwrap();
            id
        });
        let mut schedule = Schedule::<[bool; 2]>::default();
        schedule.add(Phase::Simulation, move |world, seen, _| {
            for (i, &id) in ids.iter().enumerate() {
                let peer = world.get::<Agent>(ids[1 - i]).unwrap().position();
                let agent = world.get_mut::<Agent>(id).unwrap();
                let goal = GOALS[i];
                let eye = agent.position() + V::Y * 0.2;
                let status = tree.tick(&mut |action| match action {
                    Action::See => {
                        seen[i] = visible(eye, V::X, goal + V::Y * 0.2, 8., 0., &obstacles);
                        if seen[i] {
                            Status::Success
                        } else {
                            Status::Failure
                        }
                    }
                    Action::Follow => agent.advance(1. / 30., &obstacles, &[(peer, 0.12)]),
                    Action::Detour => agent.advance(0.75 / 30., &obstacles, &[(peer, 0.12)]),
                });
                assert_ne!(status, Status::Failure);
            }
        });
        Self {
            world,
            ids,
            schedule,
            seen: [false; 2],
        }
    }
    pub fn positions(&self) -> [P; 2] {
        self.ids
            .map(|id| self.world.get::<Agent>(id).unwrap().position())
    }
    pub fn tick(&mut self) {
        assert!(
            self.schedule
                .run(&mut self.world, &mut self.seen)
                .is_empty()
        );
    }
}
