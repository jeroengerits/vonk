use crate::{
    CollisionError, Penetration, TimeOfImpact, gjk,
    math64::V,
    minkowski::Pair,
    query::{Result, ValidatedQuery},
};

/// Finds the first contact during relative translation and restores world-space witnesses.
///
/// # Errors
///
/// Propagates support and penetration errors; reports stalled refinement or an exhausted iteration budget.
pub(crate) fn advance<const D: usize>(
    query: ValidatedQuery<'_>,
    mut pair: Pair<D>,
    relative: V,
    db: V,
) -> Result<Option<TimeOfImpact<D>>> {
    let q = query.settings();
    let mut time = 0.;
    let mut normal = None;
    let mut lower = 0.;
    let mut upper = None;
    // Refine each candidate before sorting so close hits never compete at the coarse GJK tolerance.
    let contact_distance = pair
        .tolerance
        .min(relative.len() * q.time_tolerance * 0.125);
    for _ in 0..pair.limit {
        pair.shift = relative * time;
        let mut s = gjk::solve(&pair)?;
        if time == 0. && s.closest.v.len() <= pair.tolerance {
            if let Some(contact) = query.penetration(pair.a, pair.b)? {
                return Ok(Some(TimeOfImpact {
                    time,
                    contact: Some(contact),
                }));
            }
            if relative == V::ZERO {
                return Ok(None);
            }
            pair.tolerance = contact_distance.min(s.closest.v.len() * 0.5);
            s = gjk::solve(&pair)?;
            if s.gap <= 0. {
                return Err(CollisionError::Stalled);
            }
        } else if s.closest.v.len() <= pair.tolerance && pair.tolerance > contact_distance {
            pair.tolerance = contact_distance;
            s = gjk::solve(&pair)?;
        }
        if s.closest.v.len() <= pair.tolerance {
            if time - lower > q.time_tolerance {
                upper = Some(time);
                let mid = lower + (time - lower) * 0.5;
                if mid == time || mid == lower {
                    return Err(CollisionError::Stalled);
                }
                time = mid;
                continue;
            }
            let offset = db * time;
            let contact = Some(Penetration {
                a: (s.closest.a + offset).array(),
                b: (s.closest.b + offset).array(),
                normal: normal.unwrap_or(s.axis).array(),
                depth: 0.,
            });
            return Ok(Some(TimeOfImpact { time, contact }));
        }
        let speed = relative.dot(s.axis);
        if s.gap <= 0. {
            return Err(CollisionError::Stalled);
        }
        if speed <= 0. {
            if upper.is_some() {
                return Err(CollisionError::Stalled);
            }
            return Ok(None);
        }
        lower = time + (s.gap - contact_distance).max(0.) / speed;
        if upper.is_some_and(|t| lower > t) {
            return Err(CollisionError::Stalled);
        }
        if lower > 1. {
            return Ok(None);
        }
        let next = (time + s.gap / speed).min(upper.unwrap_or(1.));
        if next <= time {
            return Err(CollisionError::Stalled);
        }
        normal = Some(s.axis);
        time = next;
    }
    Err(CollisionError::IterationLimit)
}
