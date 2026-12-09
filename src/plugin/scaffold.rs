use std::error::Error;
use colored::*;
use std::fs;

pub fn create(name: &str) -> Result<(), Box<dyn Error>> {
    println!("Scaffolding plugin '{}'...", name.cyan());
    
    let base_path = std::env::current_dir()?.join(name);
    fs::create_dir_all(base_path.join("src/commands"))?;
    fs::create_dir_all(base_path.join("src/templates"))?;
    fs::create_dir_all(base_path.join("src/generators"))?;
    
    let manifest = format!("[plugin]\nname = \"{}\"\nversion = \"0.1.0\"\nauthor = \"Vyauma Developer\"\npermissions = [\"network\", \"filesystem\"]\n", name);
    fs::write(base_path.join("plugin.toml"), manifest)?;
    
    fs::write(base_path.join("README.md"), format!("# {}\nA Vyauma CLI Plugin", name))?;
    
    println!("{} Created plugin structure at {}", "✓".green(), base_path.display());
    Ok(())
}
