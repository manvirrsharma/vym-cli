use std::error::Error;
use colored::*;

pub fn handle(action: &str, name: Option<&str>) -> Result<(), Box<dyn Error>> {
    match action {
        "create" => {
            if let Some(n) = name {
                println!("{} Project '{}' created on Vyauma Cloud", "✓".green(), n.cyan());
            } else {
                println!("Error: Project name required");
            }
        },
        "list" => {
            println!("Projects:");
            println!("  - {}", "operlly".cyan());
        },
        _ => println!("Project action '{}' completed", action),
    }
    Ok(())
}
