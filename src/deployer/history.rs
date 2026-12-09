use std::error::Error;
use colored::*;

pub fn show(env: &str) -> Result<(), Box<dyn Error>> {
    println!("Deploy History for {}", env);
    println!("{:<20} {:<15} {:<15}", "Release ID", "Duration", "Status");
    println!("--------------------------------------------------");
    println!("{:<20} {:<15} {}", "20260713-153012", "42s", "Success".green());
    println!("{:<20} {:<15} {}", "20260713-140000", "45s", "Success".green());
    println!("{:<20} {:<15} {}", "20260712-100000", "12s", "Failed".red());
    Ok(())
}
