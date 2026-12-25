//! Compare position updates on vectors and on separate component arrays.
//!
//! Compare element throughput at equal slice lengths. Conversion and input
//! resets occur outside the timed update, so the results apply to data
//! already stored in the chosen layout.

use std::hint::black_box;

use criterion::{BatchSize, BenchmarkGroup, BenchmarkId, Throughput, measurement::WallTime};
use vonk_math::{Vector2, Vector3, Vector4};

const DT: f32 = 1.0 / 60.0;

/// Measures a batch operation with the supplied initial data and named case.
fn measure<T: Clone>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    id: BenchmarkId,
    initial: &T,
    update: impl Fn(&mut T),
) {
    group.bench_function(id, |bencher| {
        bencher.iter_batched_ref(
            || initial.clone(),
            |values| {
                update(values);
                black_box(values);
            },
            BatchSize::PerIteration,
        );
    });
}

macro_rules! batch_cases {
    ($name:ident, $vector:ident, $size:literal) => {
        /// Registers dimension-specific vector batch cases under the caller's benchmark group.
        pub(super) fn $name(group: &mut BenchmarkGroup<'_, WallTime>) {
            for count in [4096, 65_539] {
                batch_cases!(@register group, $vector, $size, count);
            }
        }
    };
    (@register $group:ident, $vector:ident, $size:literal, $count:ident) => {{
        $group.throughput(Throughput::Elements($count as u64));
        let positions: Vec<_> = (0..$count)
            .map(|i| {
                $vector::from_array(std::array::from_fn(|j| ((17 * i + j) % 97) as f32 - 40.0))
            })
            .collect();
        let velocities: Vec<_> = (0..$count)
            .map(|i| $vector::from_array(std::array::from_fn(|j| ((i + 7 * j) % 31) as f32 - 15.0)))
            .collect();
        let columns = |vectors: &[$vector]| -> [Vec<f32>; $size] {
            std::array::from_fn(|j| vectors.iter().map(|v| v.to_array()[j]).collect())
        };
        let coords = columns(&positions);
        let speeds = columns(&velocities);

        let integrate = |values: &mut Vec<$vector>| {
            $vector::add_scaled_batch(values, &velocities, black_box(DT));
        };
        let integrate_columns = |values: &mut [Vec<f32>; $size]| {
            let dt = black_box(DT);
            for (coords, speeds) in values.iter_mut().zip(&speeds) {
                for (p, v) in coords.iter_mut().zip(speeds) {
                    *p += *v * dt;
                }
            }
        };

        // A faster layout is only comparable if it integrates the same coordinates.
        let expected: Vec<_> = positions
            .iter()
            .zip(&velocities)
            .map(|(p, v)| *p + *v * DT)
            .collect();
        let mut actual = positions.clone();
        integrate(&mut actual);
        assert_eq!(actual, expected);
        let mut actual = coords.clone();
        integrate_columns(&mut actual);
        assert_eq!(actual, columns(&expected));

        let id = |operation: &str| BenchmarkId::new(operation, $count);
        measure($group, id("add_scaled_batch"), &positions, integrate);
        measure($group, id("add_scaled_columns"), &coords, integrate_columns);
        measure($group, id("normalize_or_zero_batch"), &velocities, |v| {
            $vector::normalize_or_zero_batch(v);
        });
    }};
}

batch_cases!(vector2, Vector2, 2);
batch_cases!(vector3, Vector3, 3);
batch_cases!(vector4, Vector4, 4);
