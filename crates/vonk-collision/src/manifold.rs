use crate::{ContactPoint, math64::V};

/// Retains a deepest contact and spreads the remaining witnesses across the patch.
pub(crate) fn reduce<const D: usize>(mut points: Vec<ContactPoint<D>>) -> Vec<ContactPoint<D>> {
    let mut selected: Vec<ContactPoint<D>> = Vec::new();
    while !points.is_empty() && selected.len() < if D == 2 { 2 } else { 4 } {
        let score = |p: &ContactPoint<D>| {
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
