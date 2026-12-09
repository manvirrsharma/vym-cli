use std::error::Error;
use colored::*;

pub fn database(action: &str, db_type: Option<&str>) -> Result<(), Box<dyn Error>> {
    match action {
        "create" => {
            let t = db_type.unwrap_or("postgres");
            println!("{} Provisioning {} database...", "✓".green(), t.cyan());
        },
        "list" => {
            println!("Databases:");
            println!("  - operlly-db (PostgreSQL)");
        },
        _ => println!("Database action '{}' executed", action),
    }
    Ok(())
}

pub fn storage(action: &str, name: Option<&str>) -> Result<(), Box<dyn Error>> {
    match action {
        "create" => {
            if let Some(n) = name {
                println!("{} Created storage bucket '{}'", "✓".green(), n.cyan());
            }
        },
        "list" => {
            println!("Storage Buckets:");
            println!("  - assets");
        },
        _ => println!("Storage action '{}' executed", action),
    }
    Ok(())
}
