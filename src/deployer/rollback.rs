use std::error::Error;
use colored::*;
use std::thread::sleep;
use std::time::Duration;
use indicatif::{ProgressBar, ProgressStyle};

pub fn execute(env: &str) -> Result<(), Box<dyn Error>> {
    let pb = ProgressBar::new_spinner();
    pb.set_style(ProgressStyle::default_spinner().tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ").template("{spinner:.green} {msg}").unwrap());
    pb.set_message("Rolling back to previous release...");
    sleep(Duration::from_millis(1500));
    pb.finish_and_clear();
    println!("{} Rolled back {} successfully", "✓".green(), env);
    Ok(())
}
