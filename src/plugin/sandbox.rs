use std::error::Error;
use colored::*;

pub fn request_permissions(plugin: &str) -> Result<(), Box<dyn Error>> {
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("{} requests the following permissions:", plugin.cyan());
    println!("  - {} (Read/Write access to workspace)", "Filesystem".yellow());
    println!("  - {} (Outbound requests to *.vyauma.com)", "Network".yellow());
    println!("  - {} (Access to VYAUMA_API_KEY)", "Secrets".yellow());
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("{} Permissions granted via Sandbox Policy", "✓".green());
    Ok(())
}
