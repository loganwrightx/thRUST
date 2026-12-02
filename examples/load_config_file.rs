use std::path::Path;
use th_rust::config_parse::load_configuration_file;
use toml::Value;

fn main() {
    // Get the example config file as a Path instance
    let example_toml_path = Path::new("./examples/example_config.toml");

    // Display the filename to the user
    println!(
        "TOML example file: {}",
        example_toml_path
            .to_str()
            .expect("Could not convert example toml path to string!")
    );

    // Read the file contents and generate a native rust-struct to hold the data
    let data = load_configuration_file(&example_toml_path);

    // And finally, print out the loaded data back to the user to show data integrity
    println!(
        "Successfully loaded data from example_config.toml! Here's the entire structure:\n{}",
        data
    );

    // Retrieve the contents under key = unowned (it's a float!)
    match data.get("unowned") {
        Some(v) => match v {
            Value::Array(a) => println!("Got array from key unowned with value {:?}", a),
            Value::String(s) => println!("Got string from key unowned with value {}", s),
            Value::Boolean(b) => println!("Got bool from key unowned with value {}", b),
            Value::Datetime(d) => println!("Got datetime from key unowned with value {}", d),
            Value::Float(f) => println!("Got float from key unowned with value {}", f),
            Value::Integer(i) => println!("Got int from key unowned with value {}", i),
            Value::Table(t) => println!("Found table at unowned:\n```\n{}```", t),
        },
        None => println!("Got empty return type from unowned!"),
    };

    // Retrieve the contents under key = section1 (it's a table!)
    match data.get("section1") {
        Some(v) => match v {
            Value::Array(a) => println!("Got array from key section1 with value {:?}", a),
            Value::String(s) => println!("Got string from key section1 with value {}", s),
            Value::Boolean(b) => println!("Got bool from key section1 with value {}", b),
            Value::Datetime(d) => println!("Got datetime from key section1 with value {}", d),
            Value::Float(f) => println!("Got float from key section1 with value {}", f),
            Value::Integer(i) => println!("Got int from key section1 with value {}", i),
            Value::Table(t) => println!("Found table at section1:\n```\n{}```", t),
        },
        None => println!("Got empty return type from section1!"),
    };

    // Let the user know they can handle the structured data from the TOML file normally, now
    println!(
        "As you can see, we can access the data with native rust and handle the types accordingly."
    )
}
