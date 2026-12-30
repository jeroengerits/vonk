use vonk_core::procedural::{Graph, Node};

#[test]
fn seeded_fields_round_trip_and_parameter_changes_reach_the_output() {
    let mut g = Graph::default();
    let field = g.generate().unwrap();
    let bytes = g.encode().unwrap();
    let decoded = Graph::decode(&bytes).unwrap();
    assert_eq!(decoded, g);
    assert_eq!(decoded.encode().unwrap(), bytes);
    assert_eq!(decoded.generate().unwrap(), field);
    assert_eq!(field.dimensions(), (65, 65));
    g.seed += 1;
    assert_ne!(g.generate().unwrap(), field);
    g.seed -= 1;
    g.output = 0;
    assert_ne!(g.generate().unwrap(), field);
    let before = g.generate().unwrap();
    g.nodes[0] = Node::Noise { frequency: 11 };
    assert_ne!(g.generate().unwrap(), before);
}

#[test]
fn wiring_and_quantization_have_exact_semantics() {
    let mut g = Graph {
        version: 1,
        seed: 10,
        nodes: vec![
            Node::Island { radius: 24 },
            Node::Noise { frequency: 3 },
            Node::Mix {
                a: 0,
                b: 1,
                percent: 0,
            },
            Node::Terrace { input: 2, steps: 4 },
        ],
        output: 2,
    };
    let island = g.generate().unwrap();
    assert_eq!(island.elevation(32., 32.), Some(1.));
    assert_eq!(island.elevation(8., 32.), Some(0.));
    g.nodes[2] = Node::Mix {
        a: 0,
        b: 1,
        percent: 100,
    };
    let noise = g.generate().unwrap();
    g.output = 1;
    assert_eq!(g.generate().unwrap(), noise);
    g.output = 3;
    for (&a, &b) in g.generate().unwrap().samples().iter().zip(noise.samples()) {
        assert_eq!(a, (b * 4.).round() / 4.);
    }
}

#[test]
fn invalid_links_including_unused_cycles_and_bad_versions_are_rejected() {
    let mut g = Graph {
        output: 0,
        ..Default::default()
    };
    g.nodes[1] = Node::Terrace { input: 1, steps: 4 };
    assert!(g.generate().is_err());
    assert!(Graph::decode(&serde_json::to_vec(&g).unwrap()).is_err());
    g.nodes[1] = Node::Terrace { input: 2, steps: 4 };
    assert!(g.encode().is_err());
    g.nodes[1] = Node::Island { radius: 0 };
    assert!(g.validate().is_err());
    g = Graph::default();
    g.version = 3;
    assert!(g.validate().is_err());
    assert!(Graph::decode(&vec![b' '; 65537]).is_err());
}

#[test]
fn joined_fields_share_edges_and_corners_after_round_trip_in_any_order() {
    let mut g = Graph {
        version: 2,
        ..Graph::default()
    };
    g.nodes.extend([
        Node::Join {
            a: 0,
            b: 1,
            along_z: false,
            blend: 4,
        },
        Node::Join {
            a: 2,
            b: 3,
            along_z: false,
            blend: 8,
        },
        Node::Join {
            a: 4,
            b: 5,
            along_z: true,
            blend: 6,
        },
    ]);
    g.output = 6;
    let original = g.generate().unwrap();
    assert_eq!(original.dimensions(), (129, 129));
    let mut source = g.clone();
    source.output = 0;
    let left = source.generate().unwrap();
    source.output = 1;
    let right = source.generate().unwrap();
    for z in 0..=56 {
        let row = z * 65;
        let out = z * 129;
        assert_eq!(original.samples()[out + 60], left.samples()[row + 60]);
        assert_eq!(original.samples()[out + 68], right.samples()[row + 4]);
        assert_eq!(
            original.samples()[out + 64],
            (left.samples()[row + 64] + right.samples()[row]) * 0.5
        );
    }
    let bytes = g.encode().unwrap();
    let restored = Graph::decode(&bytes).unwrap();
    assert_eq!(restored.encode().unwrap(), bytes);
    for (x, z) in [(1, 1), (0, 1), (1, 0), (0, 0)] {
        let tile = restored.generate_field(x, z).unwrap();
        assert_eq!(tile.dimensions(), (65, 65));
        for row in 0..65 {
            let start = (z * 64 + row) * 129 + x * 64;
            assert_eq!(
                &tile.samples()[row * 65..row * 65 + 65],
                &original.samples()[start..start + 65]
            );
        }
    }
    assert!(g.generate_field(usize::MAX, 0).is_err());
    g.seed += 1;
    assert_ne!(g.generate().unwrap(), original);
    g.seed -= 1;
    assert_eq!(g.generate().unwrap(), original);
}

#[test]
fn larger_graphs_validate_shape_limits_even_on_disconnected_branches() {
    let mut g = Graph::default();
    let legacy = g.generate().unwrap();
    while g.nodes.len() < 64 {
        g.nodes.push(Node::Mix {
            a: g.output,
            b: 0,
            percent: 0,
        });
        g.output += 1;
    }
    assert!(g.validate().is_err());
    g.version = 2;
    assert_eq!(
        Graph::decode(&g.encode().unwrap())
            .unwrap()
            .generate()
            .unwrap(),
        legacy
    );
    g.nodes.push(Node::Island { radius: 1 });
    assert!(g.validate().is_err());
    g.nodes.truncate(4);
    g.output = 0;
    let join = |a, b, along_z| Node::Join {
        a,
        b,
        along_z,
        blend: 4,
    };
    g.nodes.push(join(0, 1, false));
    g.version = 1;
    assert!(g.validate().is_err());
    g.version = 2;
    for bad in [
        join(4, 0, true),
        join(0, 5, false),
        Node::Mix {
            a: 4,
            b: 0,
            percent: 30,
        },
        Node::Join {
            a: 0,
            b: 1,
            along_z: false,
            blend: 0,
        },
    ] {
        g.nodes.push(bad);
        assert!(g.encode().is_err());
        g.nodes.pop();
    }
    g.nodes.push(join(4, 4, false));
    g.output = 5;
    assert_eq!(g.generate().unwrap().dimensions(), (257, 65));
    g.nodes.push(join(5, 0, false));
    assert!(g.validate().is_err());
    g.nodes.pop();
    g.nodes.push(join(5, 5, true));
    g.nodes.push(join(6, 6, true));
    g.output = 7;
    let map = g.generate().unwrap();
    assert_eq!(map.dimensions(), (257, 257));
    assert_eq!(
        g.generate_field(3, 3).unwrap().samples()[4224],
        map.samples()[257 * 257 - 1]
    );
    assert!(g.generate_field(4, 3).is_err());
}
