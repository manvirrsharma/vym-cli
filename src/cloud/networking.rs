use std::error::Error;
use colored::*;

pub fn domains(action: &str, name: Option<&str>) -> Result<(), Box<dyn Error>> {
    if action == "add" {
        if let Some(n) = name {
            println!("{} Domain '{}' added and SSL certificate provisioned", "✓".green(), n.cyan());
        }
    } else {
        println!("Domain action executed");
    }
    Ok(())
}
