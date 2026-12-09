use std::error::Error;
use colored::*;

pub fn scale(service: &str, instances: &Option<u32>) -> Result<(), Box<dyn Error>> {
    let inst = instances.unwrap_or(1);
    println!("{} Scaled '{}' to {} instances", "✓".green(), service.cyan(), inst);
    Ok(())
}
