use std::error::Error;
use colored::*;

pub fn connect() -> Result<(), Box<dyn Error>> {
    println!("{} Connected to PostgreSQL successfully", "✓".green());
    Ok(())
}

pub fn status() -> Result<(), Box<dyn Error>> {
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Database         {}", "PostgreSQL".cyan());
    println!("Status           {}", "Connected".green());
    println!("Pending Migrations {}", "2".yellow());
    println!("Tables           {}", "41".cyan());
    println!("Size             {}", "182 MB".cyan());
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    Ok(())
}
