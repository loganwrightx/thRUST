use std::path::Path;
use th_rust::config_parse::load_configuration_file;

fn main() {
    // Get the example config file as a Path instance
    let example_toml_path = Path::new("thRUST.toml");

    // Read the file contents and generate a native rust-struct to hold the data
    let data = load_configuration_file(&example_toml_path);

    match data {
        Ok(c) => {
            // Print the unpacked data structure
            println!("Data unpacked:\n{:#?}", c);
        }
        Err(_) => panic!("Did not receive a Config type!"),
    };
}
