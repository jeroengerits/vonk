use vonk_noise::{Fractal, Noise2};

const TOLERANCE: f64 = 1e-12;
const SOURCES: [Noise2; 2] = [Noise2::Perlin(42), Noise2::Simplex(42)];
const DETAIL: Fractal = Fractal {
    octaves: 3,
    frequency: 0.5,
    lacunarity: 3.0,
    persistence: 0.25,
};

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= TOLERANCE,
        "{actual} != {expected}"
    );
}

#[test]
fn signed_coordinates_match_reference_samples() {
    for (seed, x, y, perlin, simplex) in [
        (42, -1.25, 2.375, -0.027260478870106186, 0.4572152219169382),
        (
            u64::MAX,
            0.125,
            -0.75,
            0.06309137053123601,
            0.35975255087612285,
        ),
    ] {
        close(Noise2::Perlin(seed).sample(x, y).unwrap(), perlin);
        close(Noise2::Simplex(seed).sample(x, y).unwrap(), simplex);
    }
}

#[test]
fn reversing_order_preserves_values_and_high_seed_bits_change_them() {
    let points = [(-0.75, 0.5), (1.25, -3.5), (17.125, 3.25)];
    for make in [Noise2::Perlin as fn(u64) -> Noise2, Noise2::Simplex] {
        let samples = |source: Noise2, (x, y)| {
            (
                source.sample(x, y).unwrap(),
                source.fractal(x, y, DETAIL).unwrap(),
            )
        };
        let forward = points.map(|p| samples(make(42), p));
        for (p, expected) in points.into_iter().zip(forward).rev() {
            assert_eq!(samples(make(42), p), expected);
        }
        assert_ne!(forward, points.map(|p| samples(make(42 | (1 << 63)), p)));
    }
}

#[test]
fn continuous_across_square_and_skewed_edges_and_triangle_diagonal() {
    let skew = (3.0_f64.sqrt() - 1.0) / 2.0;
    for (source, x, y) in [
        (SOURCES[0], -2.0, 0.37),
        (SOURCES[1], (-2.0 - skew * 0.37) / (1.0 + skew), 0.37),
        (SOURCES[1], -0.23, -0.23),
    ] {
        let center = source.sample(x, y).unwrap();
        for delta in [-1e-8, 1e-8] {
            assert!((source.sample(x + delta, y).unwrap() - center).abs() < 1e-7);
        }
    }
}

#[test]
fn one_octave_matches_base_and_multiple_octaves_use_relative_amplitudes() {
    for source in SOURCES {
        let base = source.sample(-0.25, 0.125).unwrap();
        assert_eq!(
            source.fractal(
                -0.5,
                0.25,
                Fractal {
                    octaves: 1,
                    ..DETAIL
                }
            ),
            Some(base)
        );
        let second = source.sample(-0.75, 0.375).unwrap();
        let third = source.sample(-2.25, 1.125).unwrap();
        close(
            source.fractal(-0.5, 0.25, DETAIL).unwrap(),
            (16.0 * base + 4.0 * second + third) / 21.0,
        );
    }
}

#[test]
fn rejects_invalid_lattice_corners_and_nonfinite_coordinates() {
    for source in SOURCES {
        for bad in [
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
            f64::MAX,
            -f64::MAX,
        ] {
            assert_eq!(source.sample(bad, 0.0), None);
            assert_eq!(source.sample(0.0, bad), None);
        }
    }
    let min = f64::from(i32::MIN);
    let max = f64::from(i32::MAX);
    assert_eq!(SOURCES[0].sample(min, max - 1.0), Some(0.0));
    assert_eq!(SOURCES[0].sample(min - 0.1, 0.0), None);
    assert_eq!(SOURCES[0].sample(0.0, max), None);
    assert_eq!(SOURCES[1].sample(max - 1.0, max - 1.0), None);
}

#[test]
fn rejects_invalid_controls_and_unrepresentable_later_octaves() {
    for source in SOURCES {
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            for settings in [
                Fractal {
                    frequency: bad,
                    ..DETAIL
                },
                Fractal {
                    lacunarity: bad,
                    ..DETAIL
                },
                Fractal {
                    persistence: bad,
                    ..DETAIL
                },
            ] {
                assert_eq!(source.fractal(0.1, 0.2, settings), None);
            }
        }
        for settings in [
            Fractal {
                octaves: 0,
                ..DETAIL
            },
            Fractal {
                octaves: 33,
                ..DETAIL
            },
            Fractal {
                lacunarity: f64::MAX,
                ..DETAIL
            },
            Fractal {
                persistence: f64::MAX,
                ..DETAIL
            },
            Fractal {
                persistence: f64::MIN_POSITIVE,
                ..DETAIL
            },
        ] {
            assert_eq!(source.fractal(0.0, 0.0, settings), None);
        }
        assert_eq!(source.fractal(1e9, 0.0, DETAIL), None);
        assert_eq!(source.fractal(0.0, f64::from_bits(1), DETAIL), None);
        let value = source
            .fractal(
                0.1,
                0.2,
                Fractal {
                    octaves: 32,
                    lacunarity: 2.0,
                    ..DETAIL
                },
            )
            .unwrap();
        assert!((-1.0..=1.0).contains(&value));
    }
}
