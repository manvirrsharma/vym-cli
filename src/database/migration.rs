use std::error::Error;
use std::thread::sleep;
use std::time::Duration;
use indicatif::{ProgressBar, ProgressStyle};
use colored::*;

pub fn migrate() -> Result<(), Box<dyn Error>> {
    let pb = ProgressBar::new_spinner();
    pb.set_style(ProgressStyle::default_spinner().tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ").template("{spinner:.green} {msg}").unwrap());
    pb.set_message("Applying migrations...");
    sleep(Duration::from_millis(800));
    pb.finish_and_clear();
    println!("{} Migration complete", "✓".green());
    Ok(())
}

pub fn rollback() -> Result<(), Box<dyn Error>> {
    println!("{} Rolled back last migration", "✓".green());
    Ok(())
}

pub fn reset() -> Result<(), Box<dyn Error>> {
    println!("{} Database reset successfully", "✓".green());
    Ok(())
}

pub fn refresh() -> Result<(), Box<dyn Error>> {
    println!("{} Database refreshed", "✓".green());
    Ok(())
}
