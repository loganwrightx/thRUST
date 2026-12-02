use std::fs;
use std::path::Path;
use toml::Table;

/// Attempts to load a TOML configuration source file
pub fn load_configuration_file(configuration_file_path: &Path) -> Table {
    assert!(
        configuration_file_path.exists(),
        "Tried to parse non-existent configuration file: {}",
        configuration_file_path.to_str().expect("")
    );
    // Read in the file contents as a string
    let config_contents =
        fs::read_to_string(configuration_file_path).expect("Could not read config file!");

    // Then deserialize the string into a table
    toml::from_str(&config_contents).expect("Could not parse config file to TOML!")
}

#[allow(unused)]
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
