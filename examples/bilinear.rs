// Demonstration/test code of an efficient bilinear interpolation routine
use th_rust::interpolation::BilinearInterpolation;

fn main() {
    println!("Bilinear interpolation module example");

    // Make a simple flat grid elevated by 1.0 above ground level
    let grid: [[[f32; 3]; 2]; 2] = [
        [[0.0, 0.0, 0.0], [0.0, 1.0, 1.0]],
        [[1.0, 0.0, 1.0], [1.0, 1.0, 1.0]],
    ];

    // Display the grid to the user
    println!("Sample grid being used:\n{:?}", grid);

    // Create the bilinear instance
    let bi = BilinearInterpolation::new(&grid, 1.0, 1.0);

    // Check against all the slopes and intercepts
    let weights = &bi.slopes_and_intercepts;

    // Display the computed weights
    println!(
        "(a0, b0, c0) and (a1, b1, c1), respectively, are: {:?}",
        weights
    );

    // Sample from the graph
    println!(
        "Using the grid above, the value of z at (x = 0.5, y = 0.25) is z(0.5, 0.25) = {}",
        bi.sample_point(0.5, 0.25)
    );
}
