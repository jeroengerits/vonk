use vonk_math::Point2;
use vonk_network::{Network, NetworkError};

#[test]
fn edit_diagnostics_distinguish_handles_and_geometry() {
    for (error, detail) in [
        (NetworkError::MissingJunction, "junction is absent"),
        (NetworkError::MissingSegment, "segment is absent"),
        (NetworkError::WrongDegree, "two incident segments"),
        (NetworkError::DegenerateSegment, "endpoints coincide"),
        (NetworkError::NonFinitePosition, "finite"),
        (NetworkError::OffCenterline, "strictly between"),
        (NetworkError::IdExhausted, "exhausted"),
    ] {
        assert!(error.to_string().contains(detail));
    }
}

fn p(x: f32, y: f32) -> Point2 {
    Point2::new(x, y)
}

#[test]
fn crossing_edits_preserve_order_and_leave_other_handles_live() -> Result<(), NetworkError> {
    let mut net = Network::new();
    assert_eq!(net.junctions().len(), 0);
    assert_eq!(net.segments().len(), 0);
    let a = net.add_junction(p(0., 0.))?;
    let b = net.add_junction(p(4., 2.))?;
    let edge = net.add_segment(b, a)?;
    let low = net.add_junction(p(1., -2.))?;
    let high = net.add_junction(p(1., 3.))?;
    let up = net.add_segment(low, high)?;
    let down = net.add_segment(high, low)?;
    let west = net.add_junction(p(20., 8.))?;
    let east = net.add_junction(p(24., 8.))?;
    let distant = net.add_segment(west, east)?;
    let point = p(1., 0.5);
    let isolated = net.add_junction(point)?;
    assert_eq!(net.endpoints(edge), Some([b, a]));
    assert!(!net.connected(b, high));

    let mut additions = net.clone();
    let duplicate = additions.add_junction(point)?;
    assert_ne!(duplicate, isolated);
    assert_eq!(additions.position(duplicate), Some(point));
    assert_eq!(additions.incident(duplicate), Some([].as_slice()));
    assert!(!additions.connected(duplicate, isolated));
    let mut parallel = net.clone();
    let reverse = parallel.add_segment(a, b)?;
    assert_ne!(edge, reverse);
    assert_eq!(parallel.endpoints(reverse), Some([a, b]));
    for end in [a, b] {
        assert_eq!(parallel.incident(end), Some([edge, reverse].as_slice()));
    }

    let before = net.clone();
    assert_eq!(net.split(edge, p(4., 2.)), Err(NetworkError::OffCenterline));
    assert_eq!(net, before);
    let (mid, [first, second]) = net.split(edge, point)?;
    assert_ne!(mid, isolated);
    assert_eq!(net.position(mid), Some(point));
    assert_eq!(net.endpoints(edge), None);
    assert_eq!(net.incident(mid), Some([first, second].as_slice()));
    assert_eq!(net.incident(b), Some([first].as_slice()));
    assert_eq!(net.incident(a), Some([second].as_slice()));
    assert_eq!(
        net.junctions().collect::<Vec<_>>(),
        [
            (a, p(0., 0.)),
            (b, p(4., 2.)),
            (low, p(1., -2.)),
            (high, p(1., 3.)),
            (west, p(20., 8.)),
            (east, p(24., 8.)),
            (isolated, point),
            (mid, point)
        ]
    );
    assert_eq!(
        net.segments().collect::<Vec<_>>(),
        [
            (up, [low, high]),
            (down, [high, low]),
            (distant, [west, east]),
            (first, [b, mid]),
            (second, [mid, a])
        ]
    );
    assert!(net.connected(a, b) && net.connected(b, a));
    assert!(!net.connected(mid, isolated) && !net.connected(mid, low));
    let mut joined = net.clone();
    let branch = joined.add_segment(low, mid)?;
    assert!(joined.connected(high, b));
    assert_eq!(
        joined.incident(mid),
        Some([first, second, branch].as_slice())
    );
    let branched = joined.clone();
    assert_eq!(joined.merge(mid), Err(NetworkError::WrongDegree));
    assert_eq!(joined, branched);

    let merged = net.merge(mid)?;
    assert!(![edge, first, second].contains(&merged));
    assert_eq!(net.endpoints(merged), Some([b, a]));
    assert_eq!(net.position(mid), None);
    assert_eq!(net.incident(mid), None);
    assert_eq!(net.endpoints(first), None);
    assert_eq!(net.endpoints(second), None);
    assert_eq!(net.position(isolated), Some(point));
    assert_eq!(net.incident(isolated), Some([].as_slice()));
    assert_eq!(net.incident(low), Some([up, down].as_slice()));
    assert_eq!(net.endpoints(distant), Some([west, east]));
    assert_eq!(net.position(west), Some(p(20., 8.)));
    assert_eq!(net.position(east), Some(p(24., 8.)));
    assert_eq!(net.incident(west), Some([distant].as_slice()));
    assert!(!net.connected(a, west));
    Ok(())
}

#[test]
fn round_trip_retires_only_replaced_handles() -> Result<(), NetworkError> {
    let mut net = Network::new();
    let a = net.add_junction(p(4., -2.))?;
    let b = net.add_junction(p(-4., 2.))?;
    let road = net.add_segment(a, b)?;
    let parallel = net.add_segment(a, b)?;
    let (mid, [left, right]) = net.split(road, p(2., -1.))?;
    assert_eq!(net.endpoints(road), None);
    assert_eq!(net.position(mid), Some(p(2., -1.)));
    assert_eq!(net.incident(mid), Some([left, right].as_slice()));
    assert_eq!(net.endpoints(left), Some([a, mid]));
    assert_eq!(net.endpoints(right), Some([mid, b]));
    let next = net.add_junction(p(5., 1.))?;
    let merged = net.merge(mid)?;
    assert_ne!(merged, road);
    assert_eq!(net.position(mid), None);
    assert_eq!(net.incident(mid), None);
    assert_eq!(net.endpoints(left), None);
    assert_eq!(net.endpoints(right), None);
    assert_eq!(
        net.junctions().map(|(id, _)| id).collect::<Vec<_>>(),
        [a, b, next]
    );
    assert_eq!(
        net.segments().collect::<Vec<_>>(),
        [(parallel, [a, b]), (merged, [a, b])]
    );
    for id in [a, b] {
        assert_eq!(net.incident(id), Some([parallel, merged].as_slice()));
    }
    let before = net.clone();
    assert_eq!(
        net.split(left, p(0., 0.)),
        Err(NetworkError::MissingSegment)
    );
    assert_eq!(net.merge(mid), Err(NetworkError::MissingJunction));
    assert_eq!(net.add_segment(a, mid), Err(NetworkError::MissingJunction));
    assert!(!net.connected(mid, mid));
    assert_eq!(net, before);
    let (fresh, _) = net.split(merged, p(2., -1.))?;
    assert_ne!(mid, fresh);
    Ok(())
}

#[test]
fn branches_and_crossing_islands_use_explicit_junctions() -> Result<(), NetworkError> {
    let mut net = Network::new();
    let a = net.add_junction(p(-2., 0.))?;
    let b = net.add_junction(p(2., 0.))?;
    let c = net.add_junction(p(0., -2.))?;
    let d = net.add_junction(p(0., 2.))?;
    let isolated = net.add_junction(p(0., 0.))?;
    let ab = net.add_segment(a, b)?;
    net.add_segment(c, d)?;
    let (mid, _) = net.split(ab, p(0., 0.))?;
    assert!(net.connected(isolated, isolated));
    assert!(!net.connected(mid, isolated));
    assert!(!net.connected(b, d));
    assert!(net.connected(b, a));
    net.add_segment(c, mid)?;
    assert!(net.connected(d, a));
    let before = net.clone();
    for id in [isolated, a, mid] {
        assert_eq!(net.merge(id), Err(NetworkError::WrongDegree));
        assert_eq!(net, before);
    }
    Ok(())
}

#[test]
fn invalid_geometry_leaves_all_state_unchanged() -> Result<(), NetworkError> {
    let mut net = Network::new();
    let a = net.add_junction(p(0., 0.))?;
    let b = net.add_junction(p(0., 4.))?;
    let same = net.add_junction(p(-0., 0.))?;
    let road = net.add_segment(a, b)?;
    let before = net.clone();
    for point in [p(f32::NAN, 0.), p(0., f32::INFINITY)] {
        assert_eq!(
            net.add_junction(point),
            Err(NetworkError::NonFinitePosition)
        );
        assert_eq!(net.split(road, point), Err(NetworkError::NonFinitePosition));
    }
    for id in [a, same] {
        assert_eq!(net.add_segment(id, a), Err(NetworkError::DegenerateSegment));
    }
    for point in [p(0., 0.), p(0., 4.), p(0., -1.), p(0., 5.), p(0.01, 2.)] {
        assert_eq!(net.split(road, point), Err(NetworkError::OffCenterline));
    }
    assert_eq!(net, before);
    let (mid, _) = net.split(road, p(0., 2.))?;
    assert_eq!(net.merge(mid).map(|id| net.endpoints(id)), Ok(Some([a, b])));
    Ok(())
}

#[test]
fn bends_reversals_and_parallel_returns_cannot_merge() -> Result<(), NetworkError> {
    for point in [p(1., 1.), p(3., 0.), p(1., f32::from_bits(1))] {
        let mut net = Network::new();
        let a = net.add_junction(p(0., 0.))?;
        let b = net.add_junction(p(2., 0.))?;
        let mid = net.add_junction(point)?;
        net.add_segment(mid, a)?;
        net.add_segment(mid, b)?;
        let before = net.clone();
        assert_eq!(net.merge(mid), Err(NetworkError::OffCenterline));
        assert_eq!(net, before);
        net.add_segment(a, mid)?;
        let before = net.clone();
        assert_eq!(net.merge(a), Err(NetworkError::OffCenterline));
        assert_eq!(net, before);
    }
    Ok(())
}

#[test]
fn tiny_offsets_between_extreme_endpoints_remain_visible() -> Result<(), NetworkError> {
    let mut net = Network::new();
    let a = net.add_junction(p(-f32::MAX, -f32::MAX))?;
    let b = net.add_junction(p(f32::MAX, f32::MAX))?;
    let road = net.add_segment(a, b)?;
    assert_eq!(net.split(road, p(0., 1.)), Err(NetworkError::OffCenterline));
    let (mid, _) = net.split(road, p(1., 1.))?;
    let merged = net.merge(mid)?;
    assert_eq!(net.endpoints(merged), Some([a, b]));
    Ok(())
}
