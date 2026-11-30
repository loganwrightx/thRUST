// Demonstration/test code of an efficient linear interpolation routine
use th_rust::interpolation::LinearInterpolation;

fn main() {
    println!("Linear interpolation module example");

    // Pretend we got this data by parsing a configuration file at runtime...
    let example_data = [
        [0.0, 1.0],
        [1.0, 3.0],
        [2.0, 4.0],
        [3.0, 4.5],
        [4.0, 4.2],
        [5.0, 5.3f32],
    ];

    // Display the data to the user
    println!("Data:\n{:?}", example_data);

    // Also assume we have been given a guaranteed constant dx from the configuration file
    let dx: f32 = 1.0;

    // Create a linear interpolation object
    let lo = LinearInterpolation::new(&example_data, dx);

    // Print the slopes and intercepts to prove that it worked
    lo.slopes_and_intercepts
        .chunks_exact(2)
        .enumerate()
        .for_each(|(i, pair)| {
            println!("Index {}: m = {:.4}, b = {:.4}", i, pair[0], pair[1]);
        });

    // Take a sample from the interpolation
    let x_sample: f32 = -0.1;
    let y_sample = lo.sample_point(x_sample);

    println!("f({}) = {}", x_sample, y_sample);
}
