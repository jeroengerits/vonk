//! Interpolate a scalar field over a triangle and express the sample in polar coordinates.
//!
//! Vertex values `(0, 1, 1)` on the unit right triangle give the field
//! `x + y`. The sample at `(¼, ¼)` therefore has value `½`.
//!
//! The weights follow vertex order, so the same point can interpolate another
//! field by replacing only its three vertex values.

use vonk_math::{ApproxEq, Barycentric, Complex, Fraction, Interval, Point2, Polar, UnitInterval};

/// Interpolates a triangle field before converting the sample position to polar coordinates.
fn main() -> Result<(), &'static str> {
    let p = Point2::new(0.25, 0.25);
    let weights =
        Barycentric::try_from_triangle(p, Point2::ORIGIN, Point2::new(1., 0.), Point2::new(0., 1.))
            .ok_or("degenerate triangle")?;
    let value = weights.interpolate(0., 1., 1.);
    let t = UnitInterval::try_new(value).ok_or("exterior sample")?;
    assert!(
        Interval::try_new(0., 1.)
            .ok_or("invalid bounds")?
            .contains(t.get())
    );
    assert_eq!(
        Fraction::try_new(2, 4).ok_or("invalid fraction")?.terms(),
        [1, 2]
    );
    let polar = Polar::from_cartesian(p.to_vector()).ok_or("invalid position")?;
    // The complex plane gives an independent way to express radius and angle.
    let z = Complex::new(p.x, p.y);
    assert!(polar.angle().approx_eq(z.argument()));
    assert!(polar.radius().approx_eq(z.magnitude()));
    println!("weights = {:?}; value = {value}", weights.weights());
    Ok(())
}
