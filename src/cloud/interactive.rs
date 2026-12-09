use std::error::Error;
use dialoguer::{theme::ColorfulTheme, Select};
use crate::commands::cloud::CloudCommands;
use super::handle_command;

pub fn run_menu() -> Result<(), Box<dyn Error>> {
    let options = vec![
        "Dashboard Status",
        "Monitor Resources",
        "Manage Projects",
        "Manage Databases",
        "Manage Storage",
        "Login",
        "Exit"
    ];
    
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a Vyauma Cloud action")
        .default(0)
        .items(&options)
        .interact()?;
        
    let cmd = match options[selection] {
        "Dashboard Status" => CloudCommands::Status,
        "Monitor Resources" => CloudCommands::Monitor,
        "Manage Projects" => CloudCommands::Project { action: "list".to_string(), name: None },
        "Manage Databases" => CloudCommands::Database { action: "list".to_string(), db_type: None },
        "Manage Storage" => CloudCommands::Storage { action: "list".to_string(), name: None },
        "Login" => CloudCommands::Login,
        _ => return Ok(()),
    };

    handle_command(&cmd)?;
    Ok(())
}
