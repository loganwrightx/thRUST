// Demonstration/test code of an efficient linear interpolation routine
use th_rust::interpolation::LinearInterpolation;

fn main() {
    println!("Efficient linear interpolation with constant dx");

    // Pretend we got this data by parsing a configuration file at runtime...
    let example_data = [
        [0.0, 1.0],
        [1.0, 3.0],
        [2.0, 4.0],
        [3.0, 4.5],
        [4.0, 4.2],
        [5.0, 5.3f32],
    ];

    // Also assume we have been given a guaranteed constant dx from the configuration file
    let dx: f32 = 1.0;

    // Create a linear interpolation object
    let lo = LinearInterpolation::new(&example_data, &dx);

    // Print the slopes and intercepts to prove that it worked
    println!("Slopes and intercepts: {:?}", lo.slopes_and_intercepts);

    // Take a sample from the interpolation
    let x_sample: f32 = -0.1;
    let y_sample = lo.sample_point(x_sample);

    println!("f({}) = {}", x_sample, y_sample);
}
