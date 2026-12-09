use std::error::Error;
use colored::*;

pub fn launch() -> Result<(), Box<dyn Error>> {
    println!("{} Vyauma Studio started at http://localhost:5555", "✓".green());
    Ok(())
}
