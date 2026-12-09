use std::error::Error;
use dialoguer::{theme::ColorfulTheme, Select};
use crate::commands::deploy::DeployArgs;

pub fn run_menu() -> Result<(), Box<dyn Error>> {
    let options = vec![
        "Deploy to Staging",
        "Deploy to Production",
        "View History",
        "Rollback",
        "Exit"
    ];
    
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a Deployment action")
        .default(0)
        .items(&options)
        .interact()?;
        
    let mut args = DeployArgs {
        targets: vec![],
        production: false,
        staging: false,
        preview: false,
        rollback: false,
        history: false,
        dry_run: false,
    };

    match options[selection] {
        "Deploy to Staging" => args.staging = true,
        "Deploy to Production" => args.production = true,
        "View History" => args.history = true,
        "Rollback" => args.rollback = true,
        _ => return Ok(()),
    }

    super::run(args)?;
    Ok(())
}
