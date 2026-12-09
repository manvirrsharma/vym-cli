use std::error::Error;
use colored::*;

pub fn seed() -> Result<(), Box<dyn Error>> {
    println!("{} Seed completed", "✓".green());
    Ok(())
}
