use vonk_debug::*;
#[test]
fn weighted_fps_wraps() {
    let mut m = Metrics::new(2);
    for (ns, expected) in [(0, 0.), (10_000_000, 200.), (30_000_000, 50.)] {
        m.push(Sample {
            interval: ns,
            ..Default::default()
        });
        assert_eq!(m.fps(), expected);
    }
    assert_eq!(m.samples().count(), 2);
}
