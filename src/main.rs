use th_rust::interpolation::LinearInterpolation;

fn main() {
    println!("Welcome to thRUST!");

    let demo_grid = [[0.0, 0.0], [1.0, 0.0], [2.0, 0.0], [3.0, 9.0f32]];
    let demo_step_size: f32 = 1.0;

    println!(
        "Sample 2d array: {:?} with constant step size {}",
        demo_grid, demo_step_size
    );

    // Build the interpolator
    let interpolator: LinearInterpolation = LinearInterpolation::new(&demo_grid, &demo_step_size);

    let sample_x: f32 = 3.00000000000000000000000000000000000000000000001;
    println!(
        "f({:.4}) = {:.4}",
        sample_x,
        interpolator.sample_point(sample_x)
    );

    println!(
        "Slopes and intercepts: {:?}",
        interpolator.slopes_and_intercepts
    );
}
