use std::error::Error;
use dialoguer::{theme::ColorfulTheme, Select};
use crate::commands::db::DbCommands;
use super::handle_command;

pub fn run_menu() -> Result<(), Box<dyn Error>> {
    let options = vec![
        "Status", "Migrate", "Rollback", "Seed", "Studio", "Backup", "Restore", "Exit"
    ];
    
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a Database action")
        .default(0)
        .items(&options)
        .interact()?;
        
    let cmd = match options[selection] {
        "Status" => DbCommands::Status,
        "Migrate" => DbCommands::Migrate,
        "Rollback" => DbCommands::Rollback,
        "Seed" => DbCommands::Seed,
        "Studio" => DbCommands::Studio,
        "Backup" => DbCommands::Backup,
        "Restore" => DbCommands::Restore,
        _ => return Ok(()),
    };
    
    handle_command(&cmd)?;
    Ok(())
}
