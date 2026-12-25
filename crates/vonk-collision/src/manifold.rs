use crate::{ContactPoint, math64::V};

/// Retains a deepest contact and spreads the remaining witnesses across the patch.
pub(crate) fn reduce(mut points: Vec<ContactPoint<2>>) -> Vec<ContactPoint<2>> {
    let mut selected: Vec<ContactPoint<2>> = Vec::new();
    while !points.is_empty() && selected.len() < 2 {
        let score = |p: &ContactPoint<2>| {
            if selected.is_empty() {
                return p.depth;
            }
            selected
                .iter()
                .map(|q| (V::from(p.a) - V::from(q.a)).len())
                .fold(f64::INFINITY, f64::min)
        };
        let k = points
            .iter()
            .enumerate()
            .max_by(|(_, p), (_, q)| score(p).total_cmp(&score(q)))
            .expect("the loop only selects from a nonempty contact set")
            .0;
        selected.push(points.swap_remove(k));
    }
    selected
}
