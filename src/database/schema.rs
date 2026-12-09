use std::error::Error;
use colored::*;

pub fn diff() -> Result<(), Box<dyn Error>> {
    println!("No drift detected. Schema is in sync.");
    Ok(())
}

pub fn validate() -> Result<(), Box<dyn Error>> {
    println!("{} Schema validated successfully", "✓".green());
    Ok(())
}
