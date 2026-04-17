use std::{error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let data = fs::read_to_string("config.toml")?;
    println!("config size: {}", data.len());
    Ok(())
}
