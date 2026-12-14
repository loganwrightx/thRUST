/// State vector for rigid body dynamics.
///
/// This object contains a flat structure of all importamt variables
/// to track in a rigid body system including both linear and
/// rotational velocities, position, and attitude (quaternion).
/// State vectors can be added and scaled using the add_state()
/// method which is primarily useful for integration methods like
/// Euler, RK4, and leap-frog.
pub struct State {
    x: f32,
    y: f32,
    z: f32,
    vx: f32,
    vy: f32,
    vz: f32,
    wx: f32,
    wy: f32,
    wz: f32,
    qw: f32,
    qx: f32,
    qy: f32,
    qz: f32,
}

// 0 = w, 1 = x, 2 = y, 3 = z
type Quaternion = (f32, f32, f32, f32);

/// Computes a differential quaternion dq from the angular velocity vector and a small timestep dt.
///
/// Returns a quaternion representing the small rotation caused by the angular velocity expressed over time.
fn omega_to_quat(wx: f32, wy: f32, wz: f32, dt: f32) -> Quaternion {
    // As with the interpolators, precompute the inverse of the magnitude because floating point division is more
    // expensive than floating point multiplication
    let mag: f32 = (wx * wx + wy * wy + wz * wz).sqrt().max(1e-6);
    let mag_inv: f32 = 1.0 / mag;

    // TODO: Replace sin and cos with linear interpolations and add a table
    (
        f32::cos(mag * dt * 0.5),
        wx * mag_inv * f32::sin(mag * dt * 0.5),
        wy * mag_inv * f32::sin(mag * dt * 0.5),
        wz * mag_inv * f32::sin(mag * dt * 0.5),
    )
}

/// Normalizes a quaternion.
///
/// Computes the inverse of the magnitude and mutably scales each element.
fn normalize_quat(q: &mut Quaternion) {
    // Compute magnitude once
    let mag = (q.0 * q.0 + q.1 * q.1 + q.2 * q.2 + q.3 * q.3).sqrt();
    // Verify that we will not get a divide-by-zero error by asserting. The program state
    // is unrecoverable if the magnitude of a quaternion is 0.0 or less.
    assert!(mag > 0.0);
    // Then precompute inverse of the magnitude because floating point division is costly
    // compared to multiplication
    let mag_inv = 1.0 / mag;

    q.0 *= mag_inv;
    q.1 *= mag_inv;
    q.2 *= mag_inv;
    q.3 *= mag_inv;
}

impl Default for State {
    /// Non-automatic Default trait implementation for
    /// state vector data structure to set quaternion
    /// to unit-length zero-rotation.
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
            wx: 0.0,
            wy: 0.0,
            wz: 0.0,
            qw: 1.0,
            qx: 0.0,
            qy: 0.0,
            qz: 0.0,
        }
    }
}

impl State {
    /// Creates a new state vector.
    ///
    /// Specify the position, linear velocity, angular velocity, and attitude
    /// to setup the new state vector.
    pub fn new(pos: [f32; 3], vel: [f32; 3], ang_vel: [f32; 3], att: Quaternion) -> Self {
        Self {
            x: pos[0],
            y: pos[1],
            z: pos[2],
            vx: vel[0],
            vy: vel[1],
            vz: vel[2],
            wx: ang_vel[0],
            wy: ang_vel[1],
            wz: ang_vel[2],
            qw: att.0,
            qx: att.1,
            qy: att.2,
            qz: att.3,
        }
    }

    /// Quaternion multiplication routine.
    ///
    /// Applies self.quat to rotate the other quat.
    fn quat_mult(&self, other: Quaternion) -> Quaternion {
        let mut res: Quaternion = (
            self.qw * other.0 - self.qx * other.1 - self.qy * other.2 - self.qz * other.3,
            self.qw * other.1 + self.qx * other.0 + self.qy * other.3 - self.qz * other.2,
            self.qw * other.2 + self.qy * other.0 + self.qz * other.1 - self.qx * other.3,
            self.qw * other.3 + self.qz * other.0 + self.qx * other.2 - self.qy * other.1,
        );

        // Ensure that the quaternion is normalized first
        normalize_quat(&mut res);

        // Then return it
        res
    }

    /// Computes the sum of this state vector with a small state change s_dot * dt.
    ///
    /// Assumes that s_dot is the unscaled step to take, and dt is the time delta to scale the elements of s_dot
    /// to in order for their unit to match. If this needs to be used in an intermediate process, treat s_dot and
    /// dt as generalized parameters for a scaled addition; i.e. set dt to 1.0 if you just want a plain sum.
    pub fn add_state(&self, s_dot: &State, dt: f32) -> Self {
        // Perform special integration with quaternions
        // Integration uses the analytic solution for a constant angular velocity
        // and uses the approximation that angular velocity is nearly constant in
        // a small time frame, then computes the product of the 2 quaternions to
        // produce a net change in attitude as a result.
        let dq = omega_to_quat(self.wx, self.wy, self.wz, dt);
        let (qw_result, qx_result, qy_result, qz_result) = self.quat_mult(dq);
        Self {
            x: self.x + s_dot.x * dt,
            y: self.y + s_dot.y * dt,
            z: self.z + s_dot.z * dt,
            vx: self.vx + s_dot.vx * dt,
            vy: self.vy + s_dot.vy * dt,
            vz: self.vz + s_dot.vz * dt,
            wx: self.wx + s_dot.wx * dt,
            wy: self.wy + s_dot.wy * dt,
            wz: self.wz + s_dot.wz * dt,
            qw: qw_result,
            qx: qx_result,
            qy: qy_result,
            qz: qz_result,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f32 = 1e-6;

    /// Make sure that conversion from omega to a quaternion produces a valid rotation.
    #[test]
    fn test_omega_to_quat() -> () {
        let (wx, wy, wz) = (1.0, 1.0, 1.0f32);
        let example_dt: f32 = 1e-2;

        let dq = omega_to_quat(wx, wy, wz, example_dt);

        // First element: cos(θ / 2), θ = 0.5 * sqrt(3) * 1e-2
        assert!((dq.0 - 0.9999625).abs() < EPSILON);
        // All other elements: sin(θ / 2) / sqrt(3), using same theta defined above
        assert!((dq.1 - 0.0049999).abs() < EPSILON);
        assert!((dq.2 - 0.0049999).abs() < EPSILON);
        assert!((dq.3 - 0.0049999).abs() < EPSILON);
    }

    /// Make sure that 0 omega returns a unit quaternion.
    #[test]
    fn test_zero_omega_to_quat() -> () {
        let (wx, wy, wz) = (0.0, 0.0, 0.0f32);
        let example_dt: f32 = 1e-2;

        let dq = omega_to_quat(wx, wy, wz, example_dt);

        // First element: cos(θ / 2), θ = 0.5 * sqrt(3) * 1e-2
        assert!((dq.0 - 1.0).abs() < EPSILON);
        // All other elements: sin(θ / 2) / sqrt(3), using same theta defined above
        assert!((dq.1 - 0.0).abs() < EPSILON);
        assert!((dq.2 - 0.0).abs() < EPSILON);
        assert!((dq.3 - 0.0).abs() < EPSILON);
    }

    /// Ensure that normalize quaternion functions nominal on expected input.
    #[test]
    fn test_normalize_quat() -> () {
        // Create a mutable quaternion that isn't normalized
        let mut q_unnormalized: Quaternion = (1.0, 1.0, 1.0, 1.0);

        // Pass the mutably borrowed quaternion to the normalization function
        normalize_quat(&mut q_unnormalized);

        // All elements should be normalized to 0.5 since mag = 2 and all elements
        // are initially 1.0, so 1.0 / 2.0 = 0.5
        assert!((q_unnormalized.0 - 0.5).abs() < EPSILON);
        assert!((q_unnormalized.1 - 0.5).abs() < EPSILON);
        assert!((q_unnormalized.2 - 0.5).abs() < EPSILON);
        assert!((q_unnormalized.3 - 0.5).abs() < EPSILON);
    }

    /// Ensure that a zero-quaternion cannot be normalized.
    #[test]
    #[should_panic]
    fn test_zero_normalize_quat() -> () {
        // Create a mutable quaternion that isn't normalized
        let mut q_unnormalized: Quaternion = (0.0, 0.0, 0.0, 0.0);

        // Pass the mutably borrowed quaternion to the normalization function and
        // expect the function to panic when the magnitude of a quaternion is 0.0.
        normalize_quat(&mut q_unnormalized);
    }

    /// Make sure state vector has valid default constructor trait implemented.
    #[test]
    fn test_create_default_state_vector() -> () {
        // Create default state vector
        let sv = State::default();

        // Assert that all defaults match expected 0's expect quaternion
        // w element which should be 1.0
        assert!((sv.x - 0.0).abs() < EPSILON);
        assert!((sv.y - 0.0).abs() < EPSILON);
        assert!((sv.z - 0.0).abs() < EPSILON);
        assert!((sv.vx - 0.0).abs() < EPSILON);
        assert!((sv.vy - 0.0).abs() < EPSILON);
        assert!((sv.vz - 0.0).abs() < EPSILON);
        assert!((sv.wx - 0.0).abs() < EPSILON);
        assert!((sv.wy - 0.0).abs() < EPSILON);
        assert!((sv.wz - 0.0).abs() < EPSILON);
        assert!((sv.qw - 1.0).abs() < EPSILON);
        assert!((sv.qx - 0.0).abs() < EPSILON);
        assert!((sv.qy - 0.0).abs() < EPSILON);
        assert!((sv.qz - 0.0).abs() < EPSILON);
    }

    /// Make sure non-default new method is functional for state vector.
    #[test]
    fn test_create_nondefault_state_vector() -> () {
        // Create the new state vector
        let sv = State::new(
            [0.0, 0.0, 0.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 0.0],
            (0.5, 0.5, 0.5, 0.5),
        );

        // Assert that all elements match what was set above
        assert!((sv.x - 0.0).abs() < EPSILON);
        assert!((sv.y - 0.0).abs() < EPSILON);
        assert!((sv.z - 0.0).abs() < EPSILON);
        assert!((sv.vx - 1.0).abs() < EPSILON);
        assert!((sv.vy - 1.0).abs() < EPSILON);
        assert!((sv.vz - 1.0).abs() < EPSILON);
        assert!((sv.wx - 0.0).abs() < EPSILON);
        assert!((sv.wy - 1.0).abs() < EPSILON);
        assert!((sv.wz - 0.0).abs() < EPSILON);
        assert!((sv.qw - 0.5).abs() < EPSILON);
        assert!((sv.qx - 0.5).abs() < EPSILON);
        assert!((sv.qy - 0.5).abs() < EPSILON);
        assert!((sv.qz - 0.5).abs() < EPSILON);
    }

    /// Make sure 2 state vectors may be added and that the resulting
    /// state vector has accumulated the elements properly.
    #[test]
    fn test_add_state_vectors() -> () {
        // Create 2 state vectors
        let derivs = State::new(
            [1.0, 1.0, 1.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            (1.0, 0.0, 0.0, 0.0),
        );
        let sv = State::new(
            [0.0, 0.0, 0.0],
            [1.0, 1.0, 1.0],
            [1.0, 0.0, 0.0],
            (1.0, 0.0, 0.0, 0.0),
        );

        // Add sv1 to sv2 by scaling sv1 by dt
        const DT: f32 = 1e-2;
        let sv_sum = sv.add_state(&derivs, DT);

        // Assert that all elements but quaternion were added linearly,
        // then make sure the quaternion rotated a tad around +x only.
        assert!((sv_sum.x - 1e-2).abs() < EPSILON);
        assert!((sv_sum.y - 1e-2).abs() < EPSILON);
        assert!((sv_sum.z - 1e-2).abs() < EPSILON);
        assert!((sv_sum.vx - 1.0).abs() < EPSILON);
        assert!((sv_sum.vy - 1.0).abs() < EPSILON);
        assert!((sv_sum.vz - 1.0).abs() < EPSILON);
        assert!((sv_sum.wx - 1.0).abs() < EPSILON);
        assert!((sv_sum.wy - 0.0).abs() < EPSILON);
        assert!((sv_sum.wz - 0.0).abs() < EPSILON);
        assert!((sv_sum.qw - 0.99998750).abs() < EPSILON);
        assert!((sv_sum.qx - 0.00499998).abs() < EPSILON);
        assert!((sv_sum.qy - 0.0).abs() < EPSILON);
        assert!((sv_sum.qz - 0.0).abs() < EPSILON);
    }
}
