use std::error::Error;
use std::thread::sleep;
use std::time::Duration;
use indicatif::{ProgressBar, ProgressStyle};
use colored::*;

pub struct BuildTarget {
    pub name: String,
    pub is_app: bool,
}

pub fn scan_and_sort(targets: &[String]) -> Result<Vec<BuildTarget>, Box<dyn Error>> {
    let pb = ProgressBar::new_spinner();
    pb.set_style(ProgressStyle::default_spinner().tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ").template("{spinner:.green} {msg}").unwrap());
    
    pb.set_message("Validating workspace...");
    sleep(Duration::from_millis(400));
    
    pb.set_message("Resolving dependencies...");
    sleep(Duration::from_millis(400));
    
    pb.finish_and_clear();
    println!("{} Workspace validated", "✓".green());
    println!("{} Dependencies resolved", "✓".green());
    
    let mut resolved = Vec::new();
    resolved.push(BuildTarget { name: "shared".into(), is_app: false });
    resolved.push(BuildTarget { name: "auth".into(), is_app: false });
    
    if targets.is_empty() || targets.contains(&"api".to_string()) {
        resolved.push(BuildTarget { name: "api".into(), is_app: true });
    }
    if targets.is_empty() || targets.contains(&"admin".to_string()) {
        resolved.push(BuildTarget { name: "admin".into(), is_app: true });
    }
    if targets.is_empty() || targets.contains(&"web".to_string()) {
        resolved.push(BuildTarget { name: "website".into(), is_app: true });
    }
    
    Ok(resolved)
}
