use vonk_geometry::{Aabb3, Triangle3};
use vonk_math::{Point3 as P, Vector3 as V};
use vonk_pathfinding::{Agent, Behavior, NavMesh, Status, visible};

fn ramp() -> Vec<Triangle3> {
    let mut faces = Vec::new();
    for x in 0..5 {
        for z in 0..3 {
            let point = |i: i32, j: i32| P::new(i as f32, (i - 3).max(0) as f32 * 0.5, j as f32);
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
fn wall() -> Aabb3 {
    Aabb3::try_new(P::new(1.9, -1., 1.), P::new(2.1, 2., 2.)).unwrap()
}
const START: P = P::new(0.5, 0., 1.5);
const GOAL: P = P::new(4.5, 0.75, 1.5);

#[test]
fn follows_surface_with_clearance_and_stops_at_goal() {
    let mesh = NavMesh::new(ramp()).unwrap();
    let mut agent = Agent::new(START, 2., 0.15).unwrap();
    assert!(agent.plan(&mesh, GOAL, &[wall()]));
    let mut detour = false;
    for _ in 0..200 {
        let before = agent.position();
        let status = agent.advance(0.05, &[wall()], &[]);
        let p = agent.position();
        assert!((p - before).length() <= 0.10001);
        assert!((p.y - (p.x - 3.).max(0.) * 0.5).abs() < 0.00001);
        if (p.x - 2.).abs() < 0.2 {
            assert!((p.z - 1.5).abs() > 0.64);
            detour = true;
        }
        if status == Status::Success {
            break;
        }
    }
    assert!(detour);
    assert_eq!(agent.position(), GOAL);
    assert_eq!(agent.advance(0.1, &[], &[]), Status::Success);
}

#[test]
fn new_obstacle_cancels_stale_route_and_a_peer_causes_yield() {
    let mesh = NavMesh::new(ramp()).unwrap();
    let mut agent = Agent::new(START, 3., 0.1).unwrap();
    assert!(agent.plan(&mesh, GOAL, &[]));
    assert_eq!(agent.advance(2., &[], &[(START, 0.2)]), Status::Running);
    assert_eq!(agent.position(), START);
    let barrier = Aabb3::try_new(P::new(1., -1., -1.), P::new(2., 2., 4.)).unwrap();
    assert_eq!(agent.advance(2., &[barrier], &[]), Status::Failure);
    assert!(!agent.plan(&mesh, GOAL, &[barrier]));
    assert_eq!(agent.advance(2., &[], &[]), Status::Failure);
    assert!(agent.plan(&mesh, START, &[]));
    assert_eq!(agent.advance(0.2, &[], &[]), Status::Success);
}

#[test]
fn stacked_floors_and_corner_only_neighbors_stay_disconnected() {
    let mut faces = ramp();
    faces.push(
        Triangle3::try_new(P::new(0., 2., 0.), P::new(0., 2., 3.), P::new(3., 2., 0.)).unwrap(),
    );
    faces.push(Triangle3::try_new(P::ORIGIN, P::new(-1., 0., 0.), P::new(0., 0., -1.)).unwrap());
    let mesh = NavMesh::new(faces).unwrap();
    for p in [
        P::new(0.5, 2., 1.5),
        P::new(-0.2, 0., -0.2),
        P::new(0.5, 0.01, 1.5),
    ] {
        assert!(mesh.route(START, p, 0., &[]).is_none());
    }
    assert!(NavMesh::new(Vec::new()).is_none());
}

#[test]
fn narrow_portals_and_nonmanifold_edges_are_rejected() {
    let [a, b, c] = [P::ORIGIN, P::new(0., 0., 0.5), P::new(1., 0., 0.)];
    let face = Triangle3::try_new(a, b, c).unwrap();
    let opposite = Triangle3::try_new(a, b, P::new(-1., 0., 0.)).unwrap();
    let mesh = NavMesh::new(vec![face, opposite]).unwrap();
    let start = P::new(0.5, 0., 0.1);
    let end = P::new(-0.5, 0., 0.1);
    assert!(mesh.route(start, end, 0.25, &[]).is_some());
    assert!(mesh.route(start, end, 0.251, &[]).is_none());
    assert!(NavMesh::new(vec![face, Triangle3::try_new(c, b, a).unwrap()]).is_none());
    assert!(
        NavMesh::new(vec![
            face,
            opposite,
            Triangle3::try_new(a, b, P::new(0., 1., 0.)).unwrap()
        ])
        .is_none()
    );
}

#[test]
fn swept_peer_check_prevents_skipping_and_resumes_when_clear() {
    let face = Triangle3::try_new(P::ORIGIN, P::new(10., 0., 0.), P::new(0., 0., 10.)).unwrap();
    let mesh = NavMesh::new(vec![face]).unwrap();
    let mut agent = Agent::new(START, 10., 0.1).unwrap();
    let end = START + V::X * 4.;
    assert!(agent.plan(&mesh, end, &[]));
    assert_eq!(agent.advance(f32::NAN, &[], &[]), Status::Failure);
    assert_eq!(
        agent.advance(1., &[], &[(START + V::X * 2., 0.1)]),
        Status::Running
    );
    assert_eq!(agent.position(), START);
    assert_eq!(
        agent.advance(1., &[], &[(START + V::Z, 0.1)]),
        Status::Success
    );
    assert_eq!(agent.position(), end);
}

#[test]
fn moving_barrier_replans_through_opposite_passage() {
    let mesh = NavMesh::new(ramp()).unwrap();
    let mut agent = Agent::new(START, 1., 0.1).unwrap();
    let lower = Aabb3::try_new(P::new(1.9, -1., -1.), P::new(2.1, 1., 2.)).unwrap();
    let upper = Aabb3::try_new(P::new(1.9, -1., 1.), P::new(2.1, 1., 4.)).unwrap();
    assert!(agent.plan(&mesh, GOAL, &[lower]));
    assert_eq!(agent.advance(0.2, &[lower], &[]), Status::Running);
    assert!(agent.plan(&mesh, GOAL, &[upper]));
    assert_eq!(agent.advance(20., &[upper], &[]), Status::Success);
    assert_eq!(agent.position(), GOAL);
}

#[test]
fn sight_respects_view_cone_range_and_occluder_distance() {
    let eye = START + V::Y;
    let target = eye + V::X * 3.;
    assert!(visible(eye, V::X, target, 3., 0.8, &[]));
    assert!(!visible(eye, -V::X, target, 3., 0.8, &[]));
    assert!(!visible(eye, V::X, target, 2., 0.8, &[]));
    assert!(!visible(eye, V::X, target, 4., 0.8, &[wall()]));
    assert!(visible(eye, V::X, eye + V::X, 4., 0.8, &[wall()]));
}

#[test]
fn reactive_priority_interrupts_patrol_and_running_stops_sequence() {
    use Behavior::{Leaf, Selector, Sequence};
    let tree = Selector(vec![
        Sequence(vec![Leaf("see"), Leaf("chase"), Leaf("tag")]),
        Leaf("patrol"),
    ]);
    let mut log = Vec::new();
    for seen in [false, true] {
        assert_eq!(
            tree.tick(&mut |&action| {
                log.push(action);
                match action {
                    "see" if seen => Status::Success,
                    "see" => Status::Failure,
                    _ => Status::Running,
                }
            }),
            Status::Running
        );
    }
    assert_eq!(log, ["see", "patrol", "see", "chase"]);
}
