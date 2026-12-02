//! Linear data interpolation.
//!
//! This module provides the `LinearInterpolation` struct and a `.sample_point(x: f32)` method to compute an interpolated estimate.

pub mod linear_interpolation;
pub use linear_interpolation::LinearInterpolation;

pub mod bilinear_interpolation;
pub use bilinear_interpolation::BilinearInterpolation;
