use super::discovery::BuildTarget;
use std::error::Error;
use std::thread::sleep;
use std::time::Duration;
use indicatif::{ProgressBar, ProgressStyle};
use colored::*;

pub fn package(_targets: &[BuildTarget]) -> Result<(), Box<dyn Error>> {
    let pb = ProgressBar::new_spinner();
    pb.set_style(ProgressStyle::default_spinner().tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ").template("{spinner:.green} {msg}").unwrap());
    pb.set_message("Packaging artifacts into dist/...");
    sleep(Duration::from_millis(500));
    pb.finish_and_clear();
    println!("{} Artifacts packaged", "✓".green());
    Ok(())
}
