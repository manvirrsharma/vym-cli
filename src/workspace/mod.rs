pub mod config;
pub mod discovery;
pub mod doctor;

pub use discovery::{find_workspace_root, load_workspace_config, validate_workspace};
pub use doctor::check_health;

pub fn execute_status() {
    println!("Checking workspace status...");
    if let Some(root) = find_workspace_root() {
        println!("Found workspace root at: {}\n", root.display());
        match load_workspace_config(&root) {
            Ok(config) => {
                let errors = validate_workspace(&root, &config);
                if errors.is_empty() {
                    println!("[\u{2713}] Workspace is healthy. All required components found.");
                } else {
                    println!("[\u{2717}] Workspace validation failed:");
                    for err in errors {
                        println!("  - {}", err);
                    }
                }
            }
            Err(e) => println!("Error: {}", e),
        }
    } else {
        println!("Error: Could not find vym.workspace.toml in current or parent directories.");
    }
}

pub fn execute_info() {
    if let Some(root) = find_workspace_root() {
        match load_workspace_config(&root) {
            Ok(config) => {
                println!("Workspace Name: {}", config.workspace.name);
                println!("Workspace Version: {}", config.workspace.version);
                println!("Workspace Root: {}\n", root.display());
                println!("Components:");
                for (name, meta) in &config.components {
                    println!("  - {:<10} -> {}", name, root.join(&meta.path).display());
                }
            }
            Err(e) => println!("Error: {}", e),
        }
    } else {
        println!("Error: Not inside a Vyauma workspace.");
    }
}

pub fn execute_doctor() {
    check_health();
}
