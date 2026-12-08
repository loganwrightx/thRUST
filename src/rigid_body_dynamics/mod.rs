//! Rigid body dynamics.
//!
//! This module provides structures and functions for generalized rigid body dynamics.
//! 
//! State is the core data structure that tracks position, linear and angular velocities,
//! and attitude with a quaternion. The implementation may be adapted for body-frame or
//! inertial-frame references.

pub mod state;
pub use state::State;

pub mod plant;
