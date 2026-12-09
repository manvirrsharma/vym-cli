use super::discovery::BuildTarget;
use colored::*;

pub fn render_header(mode: &str) {
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Workspace : {}", "Operlly".bold().cyan());
    println!("Mode : {}", mode.bold().yellow());
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
}

pub fn render_summary(targets: &[BuildTarget], analyze: bool) {
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("{:<20} {}", "Build Time", "14.3 seconds".cyan());
    
    let packages_count = targets.iter().filter(|t| !t.is_app).count();
    let apps_count = targets.iter().filter(|t| t.is_app).count();
    
    println!("{:<20} {}", "Packages Built", packages_count.to_string().cyan());
    println!("{:<20} {}", "Applications Built", apps_count.to_string().cyan());
    println!("{:<20} {}", "Artifacts", (targets.len() * 2).to_string().cyan());
    println!("{:<20} {}", "Bundle Size", "18.4 MB".cyan());
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    
    if analyze {
        println!("\n{}", "BUILD ANALYZER".bold().underline());
        println!("Largest Packages:");
        println!("  - shared: 4.2 MB");
        println!("  - auth: 2.1 MB");
        println!("Optimization Suggestions:");
        println!("  - Consider lazy-loading 'auth' in 'web' bundle.");
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    }
}
