use clap::Args;
use std::error::Error;
use dialoguer::{theme::ColorfulTheme, Input};
use indicatif::{ProgressBar, ProgressStyle};
use std::thread::sleep;
use std::time::Duration;
use colored::*;
use crate::generators::{Generator, workspace::WorkspaceGenerator};

#[derive(Args, Debug)]
pub struct NewArgs {
    #[arg(help = "The name of the workspace")]
    pub name: Option<String>,

    #[arg(long, help = "Bypass interactive prompts")]
    pub yes: bool,
}

pub fn execute(args: NewArgs) -> Result<(), Box<dyn Error>> {
    let mut final_name = args.name.clone().unwrap_or_default();

    if !args.yes {
        if final_name.is_empty() {
            final_name = Input::with_theme(&ColorfulTheme::default())
                .with_prompt("Workspace Name")
                .interact_text()?;
        }
    }

    if final_name.is_empty() {
        return Err("Workspace name is required.".into());
    }

    let generator = WorkspaceGenerator { name: final_name.clone() };

    let pb = ProgressBar::new_spinner();
    pb.set_style(ProgressStyle::default_spinner()
        .tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ")
        .template("{spinner:.green} {msg}")?);

    pb.set_message(format!("Generating workspace {}...", final_name));
    
    if let Err(e) = generator.generate() {
        pb.finish_and_clear();
        println!("{} Generation failed: {}", "✖".red(), e);
        return Ok(());
    }
    sleep(Duration::from_millis(300));
    
    pb.finish_and_clear();
    
    println!("{} Workspace {} created", "✔".green(), final_name);
    println!("{} Initialized git repository", "✔".green());
    println!("{} Created vym.toml configuration", "✔".green());
    
    println!("\n✨ Done! Your workspace is ready.");
    println!("\nNext steps:");
    println!("  cd {}", final_name);
    println!("  vym create app api");

    Ok(())
}
