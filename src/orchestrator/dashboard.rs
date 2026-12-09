use super::discovery::Service;
use colored::*;

pub fn render_header() {
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Workspace : {}", "Operlly".bold().cyan());
    println!("Environment : {}", "Development".bold().yellow());
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
}

pub fn render_dashboard(services: &[Service]) {
    for s in services {
        let status = if s.status == "✓" { "✓".green() } else { s.status.red() };
        println!("{} {:<15} {}", status, s.name, s.endpoint.blue());
    }
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Watching 428 files");
    println!("Build Time 1.2s");
    println!("Memory 212 MB");
    println!("CPU 4%");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
}
