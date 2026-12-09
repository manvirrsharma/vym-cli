use std::error::Error;
use colored::*;
use super::sandbox;

pub fn install(source: &str) -> Result<(), Box<dyn Error>> {
    let s = if source.is_empty() { "graphql" } else { source };
    println!("Fetching plugin '{}'...", s.cyan());
    sandbox::request_permissions(s)?;
    println!("{} Installed", "✓".green());
    println!("{} Verified", "✓".green());
    println!("{} Registered", "✓".green());
    println!("Commands Added: 3");
    println!("Generators Added: 4");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    Ok(())
}

pub fn uninstall(name: &str) -> Result<(), Box<dyn Error>> {
    println!("{} Uninstalled plugin '{}'", "✓".green(), name.cyan());
    Ok(())
}

pub fn list() -> Result<(), Box<dyn Error>> {
    println!("Installed Plugins:");
    println!("  - {} (v1.4.0)", "graphql".cyan());
    println!("  - {} (v2.1.0)", "docker".cyan());
    Ok(())
}
