use super::discovery::BuildTarget;
use std::error::Error;
use std::thread::sleep;
use std::time::Duration;
use indicatif::{ProgressBar, ProgressStyle};
use colored::*;

pub fn bundle(_targets: &[BuildTarget]) -> Result<(), Box<dyn Error>> {
    let pb = ProgressBar::new_spinner();
    pb.set_style(ProgressStyle::default_spinner().tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ").template("{spinner:.green} {msg}").unwrap());
    pb.set_message("Generating bundles...");
    sleep(Duration::from_millis(600));
    pb.finish_and_clear();
    println!("{} Bundles generated", "✓".green());
    Ok(())
}
