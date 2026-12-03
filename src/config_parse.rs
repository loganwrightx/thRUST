use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use toml::Table;

/// Attempts to load a TOML configuration source file
pub fn load_configuration_file(configuration_file_path: &Path) -> Result<Config, Table> {
    assert!(
        configuration_file_path.exists(),
        "Tried to parse non-existent configuration file: {}",
        configuration_file_path.to_str().expect("")
    );
    // Read in the file contents as a string
    let config_contents: String =
        fs::read_to_string(configuration_file_path).expect("Could not read config file!");

    // Then deserialize the string into a table
    let table: Table =
        toml::from_str(&config_contents).expect("Could not parse config file to TOML!");

    // Use match statement to build the Result type response
    match table.clone().try_into::<Config>() {
        Ok(c) => Ok(c),
        Err(e) => {
            println!("{}", e);
            Err(table)
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Config {
    simulation_properties: SimulationProperties,
    vehicle_properties: VehicleProperties,
}

#[derive(Serialize, Deserialize, Debug)]
struct SimulationProperties {
    time_step: f32,
}

#[derive(Serialize, Deserialize, Debug)]
struct VehicleProperties {
    mass_properties: MassProperties,
    aerodynamic_properties: AerodynamicProperties,
    grid_fins: Vec<GridFin>,
    engines: Vec<Engine>,
}

#[derive(Serialize, Deserialize, Debug)]
struct MassProperties {
    center_of_mass_x: Vec<[f32; 2]>,
    center_of_mass_y: Vec<[f32; 2]>,
    center_of_mass_z: Vec<[f32; 2]>,
}

#[derive(Serialize, Deserialize, Debug)]
struct AerodynamicProperties {
    center_of_pressure_x: Vec<Vec<[f32; 3]>>,
    center_of_pressure_y: Vec<Vec<[f32; 3]>>,
    center_of_pressure_z: Vec<Vec<[f32; 3]>>,
    drag_coefficients: Vec<Vec<[f32; 3]>>,
    lift_coefficients: Vec<Vec<[f32; 3]>>,
}

#[derive(Serialize, Deserialize, Debug)]
struct GridFin {
    position: [f32; 3],
    drag_coefficients: Vec<Vec<[f32; 3]>>,
    lift_coefficients: Vec<Vec<[f32; 3]>>,
}

#[derive(Serialize, Deserialize, Debug)]
struct Engine {
    thrust: Vec<[f32; 2]>,
    position: [f32; 3],
    thrust_vector: ThrustVector,
}

#[derive(Serialize, Deserialize, Debug)]
struct ThrustVector {
    axes_are_independent: bool,
    rotation_angle_about_body_z: f32,
    first: ActuatorDetails,
    second: ActuatorDetails,
}

#[derive(Serialize, Deserialize, Debug)]
struct ActuatorDetails {
    local_rotation_axis: [f32; 3],
    actuator_thrust_angle_map: Vec<[f32; 2]>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_good_load_configuration_file() -> () {
        // Read an existing toml file, like Cargo.toml since that's already installed
        let cargo_toml_file = Path::new("Cargo.toml");

        // And try to read it
        let _table = load_configuration_file(cargo_toml_file);
    }

    #[test]
    #[should_panic]
    fn test_bad_load_configuration_file() -> () {
        // Get a nonexistent file path
        let nonexistent_toml_file = Path::new("nonexistent_file.toml");

        // And try to read it
        let _table = load_configuration_file(nonexistent_toml_file);
    }
}
