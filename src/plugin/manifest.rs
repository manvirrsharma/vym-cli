use std::error::Error;

pub fn parse(path: &str) -> Result<(), Box<dyn Error>> {
    println!("Parsed manifest at {}", path);
    Ok(())
}
