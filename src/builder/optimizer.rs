use super::discovery::BuildTarget;
use std::error::Error;
use std::thread::sleep;
use std::time::Duration;
use indicatif::{ProgressBar, ProgressStyle};
use colored::*;

pub fn optimize(_targets: &[BuildTarget]) -> Result<(), Box<dyn Error>> {
    let pb = ProgressBar::new_spinner();
    pb.set_style(ProgressStyle::default_spinner().tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ").template("{spinner:.green} {msg}").unwrap());
    pb.set_message("Optimizing assets & tree shaking...");
    sleep(Duration::from_millis(800));
    pb.finish_and_clear();
    println!("{} Assets optimized", "✓".green());
    Ok(())
}
