#[cfg(feature = "camera")]
#[test]
fn orbit_target_uses_core_math() {
    use vonk_core::{camera::OrbitCamera, math::Point3};
    let target = Point3::new(1., 2., 3.);
    assert_eq!(
        OrbitCamera::new(target, 5., 1., 10.).unwrap().target(),
        target
    );
}

#[cfg(feature = "chunk")]
#[test]
fn negative_chunk_boundary() {
    let chunks = vonk_core::chunk::ChunkMap::<()>::new(8).unwrap();
    assert_eq!(chunks.locate((-1, 8)), ((-1, 1), (7, 0)));
}

#[cfg(feature = "field")]
#[test]
fn influence_uses_core_coordinates() {
    use vonk_core::{field::ScalarField, math::Point2};
    let field = ScalarField::new(2, 2, 4.).unwrap();
    assert_eq!(field.sample(Point2::new(0.5, 0.5)), Some(4.));
}

#[cfg(feature = "flow")]
#[test]
fn local_supply_meets_local_demand() {
    let result = vonk_core::flow::max_flow(&[], &[3], &[5]).unwrap();
    assert_eq!(result.unmet, [2]);
}

#[cfg(feature = "graph")]
#[test]
fn directed_graph_keeps_parallel_roads() {
    let mut roads = vonk_core::graph::Graph::new(2);
    assert!(roads.add_directed(0, 1, 4));
    assert!(roads.add_directed(0, 1, 2));
    assert_eq!(roads.outgoing(0), [(1, 4), (1, 2)]);
    assert!(!roads.reachable(1, 0));
}

#[cfg(feature = "ledger")]
#[test]
fn opening_balance_is_in_minor_units() {
    use vonk_core::ledger::{AccountId, Ledger, Transaction};
    let mut ledger = Ledger::new();
    let account = AccountId(7);
    ledger
        .apply(Transaction::Open {
            account,
            balance: 42,
        })
        .unwrap();
    assert_eq!(ledger.balance(account), Some(42));
}

#[cfg(feature = "network")]
#[test]
fn network_preserves_junction_coordinates() {
    use vonk_core::{math::Point2, network::Network};
    let mut roads = Network::new();
    let origin = roads.add_junction(Point2::ORIGIN).unwrap();
    assert_eq!(roads.position(origin), Some(Point2::ORIGIN));
}

#[cfg(feature = "noise")]
#[test]
fn perlin_lattice_point() {
    assert_eq!(
        vonk_core::noise::Noise2::Perlin(17).sample(-1., 2.),
        Some(0.)
    );
}

#[cfg(all(
    feature = "network",
    feature = "graph",
    feature = "routing",
    feature = "flow"
))]
#[test]
fn edited_roads_keep_parallel_costs_closures_and_capacities_distinct() {
    use std::collections::BTreeMap;
    use vonk_core::{
        flow::{FlowEdge, max_flow},
        graph::Graph,
        math::Point2,
        network::Network,
        routing::RouteCache,
    };

    let mut roads = Network::new();
    let a = roads.add_junction(Point2::ORIGIN).unwrap();
    let b = roads.add_junction(Point2::new(4., 0.)).unwrap();
    let street = roads.add_segment(a, b).unwrap();
    let (temporary, _) = roads.split(street, Point2::new(2., 0.)).unwrap();
    let c = roads.add_junction(Point2::new(8., 0.)).unwrap();
    roads.merge(temporary).unwrap();
    let express = roads.add_segment(a, b).unwrap();
    roads.add_segment(b, c).unwrap();

    let dense: BTreeMap<_, _> = roads
        .junctions()
        .enumerate()
        .map(|(i, (id, _))| (id, i))
        .collect();
    assert_eq!(dense[&c], 2);
    let mut graph = Graph::new(dense.len());
    let mut capacities = vec![vec![]; dense.len()];
    for (id, [u, v]) in roads.segments() {
        let (cost, capacity) = if id == express { (1, 2) } else { (5, 6) };
        assert!(graph.add_directed(dense[&u], dense[&v], cost));
        capacities[dense[&u]].push(capacity);
    }
    let mut rows: Vec<_> = (0..graph.node_count())
        .map(|i| graph.outgoing(i).to_vec())
        .collect();
    let mut cache = RouteCache::default();
    let trip = cache.route(&rows, 0, 0, 2, &[]).unwrap().unwrap();
    assert_eq!(trip.ordinals, [1, 0]);
    assert_eq!(trip.cost, 6);
    assert!(cache.route(&rows, 0, 2, 0, &[]).unwrap().is_none());
    let closed = [(0, 1)];
    assert_eq!(
        cache.route(&rows, 0, 0, 2, &closed).unwrap().unwrap().cost,
        10
    );
    rows[0][0].1 = 7;
    assert_eq!(
        cache.route(&rows, 1, 0, 2, &closed).unwrap().unwrap().cost,
        12
    );

    let mut edges = Vec::new();
    for (from, row) in rows.iter().enumerate() {
        for (ordinal, &(to, _)) in row.iter().enumerate() {
            edges.push(FlowEdge {
                from,
                to,
                capacity: capacities[from][ordinal],
            });
        }
    }
    let delivery = max_flow(&edges, &[9, 0, 0], &[0, 0, 9]).unwrap();
    assert_eq!(delivery.total_delivered, 6);
    assert_eq!(delivery.bottlenecks, [2]);
    assert_eq!(delivery.unmet, [0, 0, 3]);
}

#[cfg(feature = "placement")]
#[test]
fn preview_translates_a_footprint() {
    use vonk_core::placement::{QuarterTurn, preview};
    let plan = preview(
        &[(1, 0)],
        (4, 2),
        QuarterTurn::Zero,
        |_| true,
        |_| false,
        |_| true,
    )
    .unwrap();
    assert_eq!(plan.cells, [(5, 2)]);
    assert!(plan.issues.is_empty());
}

#[cfg(feature = "region")]
#[test]
fn triangular_district_uses_core_points() {
    use vonk_core::{math::Point2, region::Region};
    let triangle =
        Region::new(&[Point2::ORIGIN, Point2::new(2., 0.), Point2::new(0., 1.)]).unwrap();
    assert_eq!(triangle.area(), 1.);
}

#[cfg(feature = "resource")]
#[test]
fn stock_tracks_whole_units() {
    let mut stock = vonk_core::resource::ResourceStore::new();
    stock.declare("water", "litre", 5).unwrap();
    stock.produce("water", 3).unwrap();
    assert_eq!(stock.available("water"), Some(3));
}

#[cfg(feature = "routing")]
#[test]
fn routing_returns_complete_trips() {
    let rows = [vec![(1, 2)], vec![(2, 3)], vec![]];
    let trip = vonk_core::routing::route(&rows, 0, 2, &[])
        .unwrap()
        .unwrap();
    assert_eq!(trip.nodes, [0, 1, 2]);
    assert_eq!(trip.cost, 5);
}

#[cfg(feature = "snap")]
#[test]
fn snap_grid_uses_core_points() {
    use vonk_core::{math::Point2, snap::snap_grid};
    assert_eq!(
        snap_grid(Point2::new(1., -1.), 2.),
        Some(Point2::new(2., -2.))
    );
}

#[cfg(feature = "spline")]
#[test]
fn spline_starts_at_first_control_point() {
    use vonk_core::{math::Point2, spline::Segment2};
    let start = Point2::new(1., 2.);
    let curve = Segment2::CubicBezier([start, Point2::ORIGIN, Point2::ORIGIN, Point2::ORIGIN]);
    assert_eq!(curve.position(0.), Some(start));
}

#[cfg(feature = "terrain")]
#[test]
fn terrain_interpolates_a_ramp() {
    let map = vonk_core::terrain::HeightMap::new(2, 2, vec![0., 2., 0., 2.]).unwrap();
    assert_eq!(map.elevation(0.5, 0.5), Some(1.));
}

#[cfg(feature = "math")]
#[test]
fn math() {
    assert_eq!(vonk_core::math::Point2::ORIGIN.x, 0.);
}

#[cfg(feature = "geometry")]
#[test]
fn geometry_includes_math() {
    use vonk_core::{geometry::Aabb2, math::Point2};
    assert!(Aabb2::try_new(Point2::ORIGIN, Point2::new(1., 1.)).is_some());
}

#[cfg(feature = "collision")]
#[test]
fn collision_includes_shapes() {
    use vonk_core::{collision::Query, geometry::Aabb2, math::Point2};
    let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::new(1., 1.)).unwrap();
    assert!(Query::default().intersects(&bounds, &bounds).unwrap());
}

#[cfg(feature = "spatial")]
#[test]
fn spatial_includes_shapes() {
    use vonk_core::{geometry::Aabb2, math::Point2, spatial::SweepAndPrune};
    let mut index = SweepAndPrune::<2>::default();
    let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::new(1., 1.)).unwrap();
    index.insert(1, bounds).unwrap();
    assert!(index.overlapping_pairs().is_empty());
}

#[cfg(feature = "collection")]
#[test]
fn collection_prelude() {
    use vonk_core::collection::prelude::*;
    assert_eq!([2, 1, 2].into_iter().frequencies()[&2], 2);
}

#[cfg(feature = "string")]
#[test]
fn string_helpers() {
    assert_eq!(vonk_core::string::to_snake_case("Level One"), "level_one");
}

#[cfg(feature = "render3d")]
#[test]
fn render3d_includes_math() {
    use vonk_core::{math::Matrix4, render::Canvas3};
    let _ = Matrix4::IDENTITY;
    assert!(Canvas3::new(2, 2).is_ok());
}
#[cfg(feature = "foundation")]
#[test]
fn foundation_exports_the_six_primitives() {
    use vonk_core::{
        collection::prelude::*, id::Id, math::Point2, random::Random, string, time::FixedStep,
    };
    let _: Option<(Id<Random>, Point2)> = None;
    assert!(FixedStep::new(10, 4).is_ok());
    assert_eq!(
        ["One"].into_iter().count_by(|s| string::to_snake_case(s))["one"],
        1
    );
}

#[cfg(feature = "world")]
#[test]
fn world_supports_a_scene_with_entities() {
    use vonk_core::{
        ecs::World,
        hierarchy,
        physics::Body,
        prefab::Prefab,
        scene::{SceneStack, Transition},
        state::State,
        tilemap::Tile,
    };
    let mut scenes = SceneStack::default();
    scenes.apply(Transition::Push(World::default()), |_, _| {});
    assert!(scenes.active().is_some());
    let _ = (Prefab::default(), hierarchy::parent);
    let _: Option<State<(Body, Tile)>> = None;
}

#[cfg(feature = "audio")]
#[test]
fn standalone_mixer() {
    use vonk_core::audio::{Cue, Mixer};
    assert!(Mixer::new(1).play(Cue::Rise));
}

#[cfg(feature = "platform")]
#[test]
fn platform_drives_a_frame_without_a_mixer() {
    use vonk_core::runtime::{self, Application};
    struct Game;
    impl Application for Game {
        fn update(&mut self, _: u64) -> runtime::Result<()> {
            Ok(())
        }
    }
    assert!(!runtime::advance(&mut Game, [], 1).unwrap().quit);
}

#[cfg(feature = "full")]
#[test]
fn full_connects_runtime_audio_and_desktop() {
    use vonk_core::{audio::Mixer, runtime::Controls, window::Window};
    let _: Mixer = Controls::new(2).mixer;
    let _ = (Window::audio, vonk_core::render::Canvas3::new);
}

#[cfg(all(feature = "desktop", feature = "audio"))]
#[test]
fn desktop_forwards_playback() {
    use vonk_core::window::{AudioOutput, Window};
    let _: fn(&Window) -> &AudioOutput = Window::audio;
}

#[cfg(all(feature = "platform", feature = "audio"))]
#[test]
fn platform_forwards_audio_to_controls() {
    let _: vonk_core::audio::Mixer = vonk_core::runtime::Controls::new(1).mixer;
}

#[cfg(feature = "presentation")]
#[test]
fn presentation_exports_the_canvas() {
    assert!(vonk_core::render::Canvas::new(1, 1).is_ok());
}
