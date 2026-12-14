/*
 * Disclaimer: Efficiency is not the goal with this tool; the
 * implementation's goal here is simply to achieve a certain
 * degree of accuracy and correctness that will work in later
 * applications. Do not use code from this source file for any
 * real-time tasks because nothing here particularly qualifies
 * for the on-time responsiveness that would be required for such
 * a system.
 * Angle ratios are governed by this geometry:

     <-dx>
  ^  |----* ^
  dy |  / | |
  |  | /  | |
  |  |/   | l
  ^  *    | |
  a    \d | |
  |     \ | |
  ^       * ^

* The imagery above is not super clear, so let me also write out
* the governing equations that specify the relationships. Defining
* the top left corner of the diagram as the (0, 0) coordinate of
* an x-y grid, the vectors r_a and r_b point from the origin to the
* bottom left and bottom right corners, respectively, as a function
* of the 2 related angles θ and φ. θ is the angle of the actuator
* and φ is the physical angle of the rocket motor on the given axis.
*
* r_a = (dy * sin(θ), -dy * cos(θ))
* r_b = (dx + l * sin(φ), -l * cos(φ))
* || r_b - r_a || = d
*
* The last equation states that the distance between those 2 vectors
* is always constrained to the distance d which is the push rod
* length. Using that last equation, the relationship between θ and φ
* is clear; Below, the code implements the results of this formulation.
*/

use std::fs::File;
use std::io::{BufWriter, Write};

// Constants for the y-axis of a TVC gimbal
const Y_DX: f32 = 30.0;
const Y_DY: f32 = 26.0;
const Y_A: f32 = 6.5;
const Y_D: f32 = Y_DX;
const Y_L: f32 = Y_A + Y_DY;
// Constants for the x-axis of a TVC gimbal
const X_DX: f32 = 27.0;
const X_DY: f32 = 25.0;
const X_A: f32 = 6.5;
const X_D: f32 = 27.3;
const X_L: f32 = 34.0;

// Helpful transformation constants
const DEG_TO_RAD: f32 = 0.0174533;

fn main() -> std::io::Result<()> {
    // Create a csv file to store the computed x-axis mapping table and panic if we can't open/create it
    let csv_file: File =
        File::create("./thrust_vector_tables/theta_x.csv").expect("Could not create theta_x.csv!");
    let mut csv_writer: BufWriter<File> = BufWriter::new(csv_file);

    // Write the header in the table
    writeln!(csv_writer, "phi,theta")?;

    // Build the loop of angles to measure over
    for motor_angle in -50..=50 {
        // Compute phi by taking the motor angle integer and scale it by 0.1
        let phi = motor_angle as f32 * 0.1;

        // Run Newton's method to compute the actuator angle that corresponds to the specified phi
        if let Some(data) = newtons_method(phi * 2.5, phi, 1.0, 1e-3, true) {
            writeln!(csv_writer, "{:.6},{:.6}", phi, data.0)?;
        } else {
            panic!("Failed to converge on one of the mapping values of theta for x!")
        }
    }

    // Write all data to the file before closing it
    csv_writer.flush()?;

    // Create a csv file to store the computed y-axis mapping table and panic if we can't open/create it
    let csv_file: File =
        File::create("./thrust_vector_tables/theta_y.csv").expect("Could not create theta_y.csv!");
    let mut csv_writer: BufWriter<File> = BufWriter::new(csv_file);

    // Write the header in the table
    writeln!(csv_writer, "phi,theta")?;

    // Build the loop of angles to measure over
    for motor_angle in -50..=50 {
        // Compute phi by taking the motor angle integer and scale it by 0.1
        let phi = motor_angle as f32 * 0.1;

        // Run Newton's method to compute the actuator angle that corresponds to the specified phi
        if let Some(data) = newtons_method(phi * 2.5, phi, 1.0, 1e-3, false) {
            writeln!(csv_writer, "{:.6},{:.6}", phi, data.0)?;
        } else {
            panic!("Failed to converge on one of the mapping values of theta for y!")
        }
    }

    // Write all data to the file before closing it
    csv_writer.flush()?;

    // Finally return the Ok option variant
    Ok(())
}

fn lhs(theta: f32, phi: f32, x: bool) -> f32 {
    if x {
        (phi * DEG_TO_RAD).sin() * (X_DX - X_A * (theta * DEG_TO_RAD).sin())
            - (phi * DEG_TO_RAD).cos() * (X_DY + X_A * (theta * DEG_TO_RAD).cos())
    } else {
        (phi * DEG_TO_RAD).sin() * (Y_DX - Y_A * (theta * DEG_TO_RAD).sin())
            - (phi * DEG_TO_RAD).cos() * (Y_DY + Y_A * (theta * DEG_TO_RAD).cos())
    }
}

fn rhs(theta: f32, _phi: f32, x: bool) -> f32 {
    if x {
        1.0 / (2.0 * X_L)
            * (X_D * X_D - (X_DX * X_DX + X_DY * X_DY + X_L * X_L + X_A * X_A)
                + 2.0
                    * X_A
                    * (X_DX * (theta * DEG_TO_RAD).sin() - X_DY * (theta * DEG_TO_RAD).cos()))
    } else {
        1.0 / (2.0 * Y_L)
            * (Y_D * Y_D - (Y_DX * Y_DX + Y_DY * Y_DY + Y_L * Y_L + Y_A * Y_A)
                + 2.0
                    * Y_A
                    * (Y_DX * (theta * DEG_TO_RAD).sin() - Y_DY * (theta * DEG_TO_RAD).cos()))
    }
}

fn newtons_method(
    theta_guess: f32,
    phi: f32,
    step_size: f32,
    accuracy: f32,
    x: bool,
) -> Option<(f32, f32)> {
    let mut difference: f32 = lhs(theta_guess, phi, x) - rhs(theta_guess, phi, x);
    let mut current_step_size: f32 = step_size;
    let mut theta: f32 = theta_guess;
    let mut next_difference: f32;

    const MAX_ITERS: i32 = 1_000_000;
    let mut iteration = 0i32;

    while difference.abs() > accuracy && iteration < MAX_ITERS {
        // Increment the value of theta in the direction and magnitude of current_step_size
        theta += current_step_size;
        // Recompute the difference of the 2 sides of the equation
        next_difference = lhs(theta, phi, x) - rhs(theta, phi, x);
        // Reverse and halve the step size if the error increased between now and the previous step
        if next_difference.abs() - difference.abs() > 0.0 {
            current_step_size *= -0.5;
        }
        // Update the error
        difference = next_difference;
        // And finally increment the iteration counter
        iteration += 1;
    }

    // Let the user know if maximum iterations were hit
    if iteration == MAX_ITERS {
        println!("Hit maximum number of iterations!");
        return None;
    }

    Some((theta, lhs(theta, phi, x) - rhs(theta, phi, x)))
}
