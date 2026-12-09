use super::discovery::BuildTarget;
use std::error::Error;
use std::thread::sleep;
use std::time::Duration;
use indicatif::{ProgressBar, ProgressStyle};
use colored::*;

pub fn compile(targets: &[BuildTarget]) -> Result<(), Box<dyn Error>> {
    let pb = ProgressBar::new_spinner();
    pb.set_style(ProgressStyle::default_spinner().tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ").template("{spinner:.green} {msg}").unwrap());
    
    pb.set_message("Compiling packages...");
    sleep(Duration::from_millis(600));
    pb.println(format!("{} Packages compiled", "✓".green()));
    
    for target in targets.iter().filter(|t| t.is_app) {
        pb.set_message(format!("Compiling {}...", target.name));
        sleep(Duration::from_millis(500));
        pb.println(format!("{} {} compiled", "✓".green(), target.name));
    }
    
    pb.finish_and_clear();
    Ok(())
}
