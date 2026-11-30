/// Module-owned function, not public because not needed outside of this module
fn interpolate_points(xy0: &[f32; 2], xy1: &[f32; 2]) -> Vec<f32> {
    // Destructure arrays for optimization rather than indexing
    let [x0, y0] = xy0;
    let [x1, y1] = xy1;

    // Protect from divide-by-zero and decrementing x values
    assert!(
        x1 - x0 > 0.0,
        "Data points must have non-repeating x-coordinates and must always be in order of increasing value!"
    );

    // Compute slope as rise over run
    let m = (y1 - y0) / (x1 - x0);

    // Return/compute slope and y-intercept all at once
    vec![m, y0 - m * x0]
}

/// Data structure for linear interpolation.
pub struct LinearInterpolation {
    /// slopes and intercepts use Vector for heap allocation
    /// Heap is used because we don't know the exact length of this object at compile-time
    pub slopes_and_intercepts: Vec<f32>,
    /// Start of the x coordinates in the ordered dataset
    /// Equivalent to copying the data[0][0] element
    pub domain_start: f32,
    /// Width of the domain of the ordered dataset
    /// Equivalent to (data.last()?[0] - data.first()?[0])
    pub domain_width: f32,
    /// Inverse of the step size
    /// Floating-point division is expensive, so precompute the inverse to save processing time in methods below
    pub inv_step_size: f32,
}

impl LinearInterpolation {
    /// Create new LinearInterpolation struct from borrowed data and a borrowed delta variable (requires constant step-size)
    pub fn new(data: &[[f32; 2]], step_size: &f32) -> Self {
        // Make sure the step size is positive and non-zero
        assert!(
            *step_size > 0.0,
            "Step size must be strictly greater than 0!"
        );
        // Verify that the data array is at least 2 elements long, otherwise we cannot interpolate
        assert!(
            data.len() > 1,
            "Data array must have at least 2 data point pairs for valid interpolation!"
        );

        Self {
            // Use iterators instead of indexing on the array for fastest computation
            slopes_and_intercepts: data
                // Slice array to get consecutive pairs for the interpolation
                .windows(2)
                // Map the index and window (pair of x-y coords) to compute slope and y intercept associated with the index
                .flat_map(|w| {
                    if let [xy0, xy1] = w {
                        // Let the hashmap absorb the slope+intercept by key i (must be tuple format like so)
                        interpolate_points(xy0, xy1)
                    } else {
                        // Crash on any situation where the window does not
                        // destructure into a pair of 2-component arrays
                        panic!("Could not interpolate the points!");
                    }
                })
                // Collect the items automatically into a hashmap for us
                .collect(),
            domain_start: data
                // Grab the first element and handle the case that this returns None with a custom panic! message
                .first()
                .expect("Data cannot be empty!")[0],
            domain_width: data.last().expect("Data cannot be empty!")[0]
                - data.first().expect("Data cannot be empty!")[0],
            inv_step_size: 1.0 / *step_size,
        }
    }

    /// Samples a point x from the interpolated domain to estimate y(x)
    ///
    /// Any x that is below the lower bound of the domain or above the upper bound of the domain will be clamped to the domain.
    pub fn sample_point(&self, x: f32) -> f32 {
        // Create a mutable copy of the x sample so we can constrain the domain
        let mut x_bounded = x;

        // Create a variable to detect if the sample if from the upper bound or above
        // Found this bug when trying to sample from the upper bound and had an out of bound index
        let mut clamped = false;

        // Express a constant, flat analytic continuation of the first and last
        // elements (0 slope) when outside of spec'd domain
        if x < self.domain_start {
            x_bounded = self.domain_start;
        } else if x >= (self.domain_start + self.domain_width) {
            x_bounded = self.domain_start + self.domain_width;
            clamped = true;
        }

        // Tranform the point to become an integral index from 0 -> N - 1; subtract 1 if we clamped the upper bound
        let sample_idx = ((x_bounded - self.domain_start) * self.inv_step_size).floor() as usize
            - clamped as usize;

        // Explicitly check the bounds to make vector lookup faster
        assert!(
            sample_idx < self.slopes_and_intercepts.len(),
            "index {} out of range (len {})",
            sample_idx,
            self.slopes_and_intercepts.len()
        );

        // Grab the slope and intercept from the flat vector
        if let [m, b] = self.slopes_and_intercepts[(2 * sample_idx)..(2 * sample_idx + 2)] {
            m * x_bounded + b
        } else {
            panic!("Failed to get slope and intercept at index {}!", sample_idx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f32 = 1e-6;

    #[test]
    fn test_interpolate_points() -> () {
        // Create simple data points from y = x + 1
        let test_points = [[0.0, 1.0], [1.0, 2.0f32]];

        // Destructure the array as intended in main code
        let [xy0, xy1] = test_points;

        // Generate the interpolation
        if let [m, b] = interpolate_points(&xy0, &xy1)[0..2] {
            assert!((m - 1.0).abs() < EPSILON);
            assert!((b - 1.0).abs() < EPSILON);
        } else {
            panic!(
                "test_interpolate_points() failed while trying to destructure the interpolated vector!"
            );
        }
    }

    #[test]
    fn test_create_linear_interpolation() -> () {
        // Create simple data points from y = x + 1
        let test_points = [[0.0, 1.0], [1.0, 3.0], [2.0, 1.5f32]];
        let step_size: f32 = 1.0;

        // Generate the interpolation
        let lo = LinearInterpolation::new(&test_points, &step_size);

        // Borrow the lo slopes and intercepts vector
        let borrowed_slopes_and_intercepts: &Vec<f32> = &lo.slopes_and_intercepts;

        assert!((borrowed_slopes_and_intercepts[0] - 2.0).abs() < EPSILON);
        assert!((borrowed_slopes_and_intercepts[1] - 1.0).abs() < EPSILON);

        assert!((borrowed_slopes_and_intercepts[2] + 1.5).abs() < EPSILON);
        assert!((borrowed_slopes_and_intercepts[3] - 4.5).abs() < EPSILON);
    }

    #[allow(unused)]
    #[should_panic]
    #[test]
    fn test_create_negative_step_size_linear_interpolation() -> () {
        // Create simple data points from y = x + 1
        let test_points = [[0.0, 1.0], [1.0, 3.0], [2.0, 1.5f32]];
        let step_size: f32 = -1.0;

        // Generate the interpolation
        let lo = LinearInterpolation::new(&test_points, &step_size);
    }

    #[allow(unused)]
    #[should_panic]
    #[test]
    fn test_create_decrementing_x_linear_interpolation() -> () {
        // Create simple data points from y = x + 1
        let test_points = [[1.0, 1.0], [0.0, 3.0], [2.0, 1.5f32]];
        let step_size: f32 = -1.0;

        // Generate the interpolation
        let lo = LinearInterpolation::new(&test_points, &step_size);
    }

    #[allow(unused)]
    #[should_panic]
    #[test]
    fn test_create_reuse_x_linear_interpolation() -> () {
        // Create simple data points from y = x + 1
        let test_points = [[0.0, 1.0], [0.0, 3.0], [2.0, 1.5f32]];
        let step_size: f32 = -1.0;

        // Generate the interpolation
        let lo = LinearInterpolation::new(&test_points, &step_size);
    }

    #[test]
    fn test_sample_all_linear_interpolation() -> () {
        // Create simple data points from y = x + 1
        let test_points = [[0.0, 1.0], [1.0, 3.0], [2.0, 1.5f32]];
        let step_size: f32 = 1.0;

        // Generate the interpolation
        let lo = LinearInterpolation::new(&test_points, &step_size);

        // Create a mutable sample variable
        let mut x: f32 = -10.0;

        // Sample below domain
        assert!((lo.sample_point(x) - 1.0).abs() < EPSILON);

        // Modify x to equal the lower bound
        x = 0.0;

        // Sample at bottom end of domain
        assert!((lo.sample_point(x) - 1.0).abs() < EPSILON);

        // Modify x to be somewhere in between 2 points
        x = 0.5;

        // Sample in the middle of 2 points and expect 2.0
        assert!((lo.sample_point(x) - 2.0).abs() < EPSILON);

        // Modify x to equal the upper bound
        x = 2.0;

        // Sample at bottom end of domain
        assert!((lo.sample_point(x) - 1.5).abs() < EPSILON);
    }
}
