//! Minimal executable for checking that the engine links into an application.
//!
//! The empty entry point exits immediately. Run the examples in `vonk_math` for
//! coordinates and linear algebra, `vonk_geometry` for shape queries, or `vonk_spatial`
//! for a 2D ray query that combines all three libraries.

use vonk_core as _;

/// Exits immediately after linking the engine; no runtime setup is required.
fn main() {}
