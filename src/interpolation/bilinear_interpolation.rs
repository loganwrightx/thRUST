use faer::{col, linalg::solvers::Solve, mat};

/// Interpolates 4 points to get a pair of (slope_x, slope_y, intercept) but flattened in a 6-element vector like so:
/// [mx_upper, my_left, b_upper_left, mx_lower, my_right, b_lower_right]
///
/// Coordinate system on original data looks at grid straight-on and says +x increases row index and +y increases column index.
///
/// The 0th point is lowest x index and lowest y index.
/// The 1th point is lowest x index and highest y index.
/// The 2th point is highest x index and lowest y index.
/// Then 3th point is highest x index and highest y index.
///
/// (xyz0) - (xyz1)
///   | UL / LR |
/// (xyz2) - (xyz3)
///
/// The z coordinate represents the height of the plane at the respective xy coorinates.
fn interpolate_grid(
    xyz0: &[f32; 3],
    xyz1: &[f32; 3],
    xyz2: &[f32; 3],
    xyz3: &[f32; 3],
) -> Vec<f32> {
    // Desctructure all of the coordinates since references read faster than bound-checking indexes
    let [x0, y0, z0] = xyz0;
    let [x1, y1, z1] = xyz1;
    let [x2, y2, z2] = xyz2;
    let [x3, y3, z3] = xyz3;

    // Compute mx_upper, my_left, and b_upper_left from 0, 1, 2
    let z012 = col![*z0, *z1, *z2];
    let xy012 = mat![[*x0, *y0, 1.0], [*x1, *y1, 1.0], [*x2, *y2, 1.0],];
    let abc012 = xy012.partial_piv_lu().solve(&z012);

    // Then compute mx_lower, my_right, and b_lower_right from 1, 2, 3
    let z123 = col![*z1, *z2, *z3];
    let xy123 = mat![[*x1, *y1, 1.0], [*x2, *y2, 1.0], [*x3, *y3, 1.0],];
    let abc123 = xy123.partial_piv_lu().solve(&z123);

    // Finally, return the vector
    vec![
        *abc012.get(0),
        *abc012.get(1),
        *abc012.get(2),
        *abc123.get(0),
        *abc123.get(1),
        *abc123.get(2),
    ]
}

/// Creates a bilinear interpolation of data in a grid.
///
/// Step size in both x and y directions must be constant.
pub struct BilinearInterpolation {
    /// Contains the slopes and intercepts of the plane that connects the points in the grid.
    ///
    /// The algorithm works by taking the grid, sampling 2 rows at a time, then subsampling the 2 rows for 2 columns
    /// at a time to create a full sample of 4 (x, y, z) coordinates. Then, a bilinear interpolation routine runs
    /// on the 4 points to create 2 planar surfaces. The points connect like so:
    ///
    /// xyz0 --- xyz1
    ///  | UL  /  | (UL = upper left)
    ///  |    /   |
    ///  |   / LR | (LR = lower right)
    /// xyz2 --- xyz3
    ///
    /// xyz0 corresponds to the lower row index and lower column index of the grid. Moving down increases the x/row
    /// index, while moving right increases the y/column index.
    ///
    /// Slopes and intercepts are computed by solving a 3x3 system of equations, and the results are flattened into
    /// a 1d vector here.
    pub slopes_and_intercepts: Vec<f32>,
    /// Start point of the x-direction.
    pub x_domain_start: f32,
    /// Width of the x-direction in the grid.
    pub x_domain_width: f32,
    /// 1 / x-step size.
    ///
    /// Constant step-size is required.
    ///
    /// Floating point division is expensive, so precompute it once here.
    pub x_inv_step_size: f32,
    /// Number of samples in the x direction of the grid.
    pub x_n_segments: usize,
    /// Start point of the y-direction.
    pub y_domain_start: f32,
    /// Width of the y-direction in the grid.
    pub y_domain_width: f32,
    /// 1 / y-step size.
    ///
    /// Constant step-size is required.
    ///
    /// Floating point division is expensive, so precompute it once here.
    pub y_inv_step_size: f32,
    /// Number of samples in the y direction of the grid.
    pub y_n_segments: usize,
}

impl BilinearInterpolation {
    pub fn new<const N: usize>(grid: &[[[f32; 3]; N]], x_step_size: f32, y_step_size: f32) -> Self {
        // Asserts are used to protect against bad usage
        assert!(grid.len() > 1, "Grid must have more than 1 row!");
        assert!(
            grid.first().expect("Grid must have more than 1 row!").len() > 1,
            "Grid must have more than 1 column!"
        );
        assert!(
            x_step_size > 0.0,
            "x step size must strictly be larger than +0.0!"
        );
        assert!(
            y_step_size > 0.0,
            "y step size must strictly be larger than +0.0!"
        );

        // Build the interpolator structure
        Self {
            slopes_and_intercepts: grid
                .windows(2)
                .flat_map(|w_rows| {
                    // First, we sample a window of 2 rows from the grid which represent x_n and x_n+1
                    // and we have to make sure the window type is valid, or else we'll panic
                    if let [upper, lower] = w_rows {
                        // Then, we have do take yet another window sample of 2 columns to get y_n and y_n+1
                        upper
                            .windows(2)
                            .zip(lower.windows(2))
                            // Flat map because I want the coefficients to end up in a 1d array
                            .flat_map(|(w_upper, w_lower)| {
                                // Destructure the grid elements to get the xyz coordinates of all 4 nodes of the surface
                                // Also, make sure the window type is valid or we'll panic and tell the user the grid needs at least 2 columns
                                if let ([xyz0, xyz1], [xyz2, xyz3]) = (w_upper, w_lower) {
                                    // Make sure the data points increment in the correct direction
                                    assert!(
                                        xyz1[1] - xyz0[1] > 0.0 && xyz3[1] - xyz2[1] > 0.0,
                                        "Y components must be strictly increasing!"
                                    );
                                    assert!(
                                        xyz2[0] - xyz0[0] > 0.0 && xyz3[0] - xyz1[0] > 0.0,
                                        "X components must be strictly increasing!"
                                    );
                                    // Interpolate the grid to get abc for upper left and lower right regions, respectively
                                    // The result of this is a flattened vector like Vec<f32>(abc_ul, abc_lr)
                                    interpolate_grid(xyz0, xyz1, xyz2, xyz3)
                                } else {
                                    panic!("Grid must have at least 2 columns!");
                                }
                            })
                        // Intentionally do not collect here for efficiency; prevent unnecessary movement of memory
                    } else {
                        panic!("Grid must have at least 2 rows!");
                    }
                })
                .collect(),

            // X component data
            x_domain_start: *grid
                // First row
                .first()
                .expect("Grid must have at least 2 rows!")
                // First columns
                .first()
                .expect("Grid must have at least 2 columns!")
                // X component
                .first()
                .expect("Grid elements must be filled!"),
            x_domain_width: grid
                // Last row
                .last()
                .expect("Grid must have at least 2 rows!")
                // First column
                .first()
                .expect("Grid must have at least 2 columns!")
                // X component
                .first()
                .expect("Grid elements must be filled!")
                - grid
                    // First row
                    .first()
                    .expect("Grid must have at least 2 rows!")
                    // First column
                    .first()
                    .expect("Grid must have at least 2 columns!")
                    // X component
                    .first()
                    .expect("Grid elements must be filled!"),
            x_inv_step_size: 1.0 / x_step_size,
            x_n_segments: grid.len(),

            // Y component data
            y_domain_start: *grid
                // First row
                .first()
                .expect("Grid must have at least 2 rows!")
                // First column
                .first()
                .expect("Grid must have at least 2 columns!")
                // Y component
                .get(1)
                .expect("Grid elements must be filled!"),
            y_domain_width: grid
                // First row
                .first()
                .expect("Grid must have at least 2 rows!")
                // Last column
                .last()
                .expect("Grid must have at least 2 columns!")
                // Y component
                .get(1)
                .expect("Grid elements must be filled!")
                - grid
                    // First row
                    .first()
                    .expect("Grid must have at least 2 rows!")
                    // First column
                    .first()
                    .expect("Grid must have at least 2 columns!")
                    // Y component
                    .get(1)
                    .expect("Grid elements must be filled!"),
            y_inv_step_size: 1.0 / y_step_size,
            y_n_segments: grid
                .first()
                .expect("Grid must have at least 2 columns!")
                .len(),
        }
    }

    pub fn sample_point(&self, x: f32, y: f32) -> f32 {
        // Compute domain end points for x and y
        let (x_domain_end, y_domain_end) = (
            self.x_domain_start + self.x_domain_width,
            self.y_domain_start + self.y_domain_width,
        );
        // Bound x and y
        let bounded_x = x.clamp(self.x_domain_start, x_domain_end);
        let bounded_y = y.clamp(self.y_domain_start, y_domain_end);

        // Compute the x and y indexes
        let scaled_dx = (bounded_x - self.x_domain_start) * self.x_inv_step_size;
        let mut x_idx = scaled_dx.floor() as u16;
        let scaled_dy = (bounded_y - self.y_domain_start) * self.y_inv_step_size;
        let mut y_idx = scaled_dy.floor() as u16;

        // Assuming the default position is upper-left, determine if we're in lower-right region
        let lr: bool = {
            // A linear function defines the boundary relation between x and y
            // y                          > y(x) = 1 - x
            scaled_dy - scaled_dy.floor() > 1.0 - scaled_dx - scaled_dx.floor()
        };

        // Update the indexes to their limits if the sample values were bounded on the upper end
        if bounded_x >= x_domain_end {
            x_idx = x_idx.saturating_sub(1);
        }
        if bounded_y >= y_domain_end {
            y_idx = y_idx.saturating_sub(1);
        }

        // Then compute the single index from x and y; the flattened index is flat_idx = (x_idx * yN + y_idx) * 6
        // The 6 comes from having 6 coefficients for a region (2 planes), 3 for upper-left and 3 for lower-right
        let mut flat_idx = ((x_idx * (self.y_n_segments - 1) as u16 + y_idx) * 6) as usize;

        // Then, we need to select either the upper-left or lower-right region. If upper-left, flat_idx is left
        // unchanged. But, if lower-right, we need to add 3 to flat_idx to get the right (a, b, c) coefficients.
        if lr {
            flat_idx += 3;
        }

        // Finally, compute and return the value of the curve at that (x, y) coordinate
        self.slopes_and_intercepts[flat_idx] * bounded_x
            + self.slopes_and_intercepts[flat_idx + 1] * bounded_y
            + self.slopes_and_intercepts[flat_idx + 2]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f32 = 1e-6;

    #[test]
    fn test_interpolate_grid() -> () {
        // Make a simple flat grid elevated by 1.0 above ground level
        let grid: [[[f32; 3]; 2]; 2] = [
            [[0.0, 0.0, 0.0], [0.0, 1.0, 1.0]],
            [[1.0, 0.0, 1.0], [1.0, 1.0, 1.0]],
        ];

        // Destructure the grid to get the points
        let [row0, row1] = grid;
        let ([xyz0, xyz1], [xyz2, xyz3]) = (row0, row1);

        // Then interpolate the grid
        let weights = interpolate_grid(&xyz0, &xyz1, &xyz2, &xyz3);

        // First region, the function of the plane should be z = 1.0 * x + 1.0 * x + 0.0
        assert!(
            (weights[0] - 1.0).abs() < EPSILON,
            "First region a should be 1.0, got {}",
            weights[0]
        );
        assert!(
            (weights[1] - 1.0).abs() < EPSILON,
            "First region b should be 1.0, got {}",
            weights[1]
        );
        assert!(
            (weights[2] - 0.0).abs() < EPSILON,
            "First region c should be 0.0, got {}",
            weights[2]
        );

        // And the second region should be z = 0.0 x + 0.0 y + 1.0
        assert!(
            (weights[3] - 0.0).abs() < EPSILON,
            "Second region a should be 0.0, got {}",
            weights[3]
        );
        assert!(
            (weights[4] - 0.0).abs() < EPSILON,
            "First region b should be 0.0, got {}",
            weights[4]
        );
        assert!(
            (weights[5] - 1.0).abs() < EPSILON,
            "First region c should be 1.0, got {}",
            weights[5]
        );
    }

    #[test]
    fn test_create_bilinear_interpolation() -> () {
        // Make a simple flat grid elevated by 1.0 above ground level
        let grid: [[[f32; 3]; 2]; 2] = [
            [[0.0, 0.0, 0.0], [0.0, 1.0, 1.0]],
            [[1.0, 0.0, 1.0], [1.0, 1.0, 1.0]],
        ];

        // Create the bilinear instance
        let bi = BilinearInterpolation::new(&grid, 1.0, 1.0);

        // Check against all the slopes and intercepts
        let weights = &bi.slopes_and_intercepts;

        // First region, the function of the plane should be z = 1.0 * x + 1.0 * x + 0.0
        assert!(
            (weights[0] - 1.0).abs() < EPSILON,
            "First region a should be 1.0, got {}",
            weights[0]
        );
        assert!(
            (weights[1] - 1.0).abs() < EPSILON,
            "First region b should be 1.0, got {}",
            weights[1]
        );
        assert!(
            (weights[2] - 0.0).abs() < EPSILON,
            "First region c should be 0.0, got {}",
            weights[2]
        );

        // And the second region should be z = 0.0 x + 0.0 y + 1.0
        assert!(
            (weights[3] - 0.0).abs() < EPSILON,
            "Second region a should be 0.0, got {}",
            weights[3]
        );
        assert!(
            (weights[4] - 0.0).abs() < EPSILON,
            "First region b should be 0.0, got {}",
            weights[4]
        );
        assert!(
            (weights[5] - 1.0).abs() < EPSILON,
            "First region c should be 1.0, got {}",
            weights[5]
        );
    }

    #[test]
    #[should_panic]
    fn test_create_decrementing_x_bilinear_interpolation() -> () {
        // Make a bad grid
        let grid: [[[f32; 3]; 2]; 2] = [
            [[0.0, 0.0, 0.0], [0.0, 1.0, 1.0]],
            [[-1.0, 0.0, 1.0], [-1.0, 1.0, 1.0]],
        ];

        // Create the bilinear instance
        let _bi = BilinearInterpolation::new(&grid, 1.0, 1.0);
    }

    #[test]
    #[should_panic]
    fn test_create_decrementing_y_bilinear_interpolation() -> () {
        // Make a bad grid
        let grid: [[[f32; 3]; 2]; 2] = [
            [[0.0, 0.0, 0.0], [0.0, -1.0, 1.0]],
            [[1.0, 0.0, 1.0], [1.0, -1.0, 1.0]],
        ];

        // Create the bilinear instance
        let _bi = BilinearInterpolation::new(&grid, 1.0, 1.0);
    }

    #[test]
    fn test_sample_all_bilinear_interpolation() -> () {
        // Make a good grid
        let grid: [[[f32; 3]; 2]; 2] = [
            [[0.0, 0.0, 0.0], [0.0, 1.0, 1.0]],
            [[1.0, 0.0, 1.0], [1.0, 1.0, 1.0]],
        ];

        // Create the bilinear instance
        let bi = BilinearInterpolation::new(&grid, 1.0, 1.0);

        // Test sampling below min of x-domain
        assert!(
            (bi.sample_point(-1.0, 0.0) - 0.0).abs() < EPSILON,
            "Sampled at (-1, 0) and expected 0, but got {}",
            bi.sample_point(-1.0, 0.0)
        );
        // Test sampling below min of y-domain
        assert!(
            (bi.sample_point(0.0, -1.0) - 0.0).abs() < EPSILON,
            "Sampled at (0, -1) and expected 0, but got {}",
            bi.sample_point(0.0, -1.0)
        );
        // Test sampling below min of both domains
        assert!(
            (bi.sample_point(-1.0, 0.0) - 0.0).abs() < EPSILON,
            "Sampled at (-1, -1) and expected 0, but got {}",
            bi.sample_point(-1.0, -1.0)
        );

        // Test sampling above max of x-domain
        assert!(
            (bi.sample_point(2.0, 0.0) - 1.0).abs() < EPSILON,
            "Sampled at (2, 0) and expected 1, but got {}",
            bi.sample_point(2.0, 0.0)
        );
        // Test sampling above max of y-domain
        assert!(
            (bi.sample_point(0.0, 2.0) - 1.0).abs() < EPSILON,
            "Sampled at (0, 2) and expected 1, but got {}",
            bi.sample_point(0.0, 2.0)
        );
        // Test sampling above max of both domains
        assert!(
            (bi.sample_point(2.0, 2.0) - 1.0).abs() < EPSILON,
            "Sampled at (2, 2) and expected 1, but got {}",
            bi.sample_point(2.0, 2.0)
        );

        // Test sampling in the middle of both domains
        // Upper left
        assert!(
            (bi.sample_point(0.25, 0.25) - 0.5).abs() < EPSILON,
            "Sampled at (0.25, 0.25) and expected 0.5, but got {}",
            bi.sample_point(0.25, 0.25)
        );
        // Lower right
        assert!(
            (bi.sample_point(0.75, 0.75) - 1.0).abs() < EPSILON,
            "Sampled at (0.75, 0.75) and expected 1.0, but got {}",
            bi.sample_point(0.75, 0.75)
        );
    }
}
