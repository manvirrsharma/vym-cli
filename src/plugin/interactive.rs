use std::error::Error;
use dialoguer::{theme::ColorfulTheme, Select};
use crate::commands::plugin::PluginCommands;
use super::handle_command;

pub fn run_menu() -> Result<(), Box<dyn Error>> {
    let options = vec![
        "List Installed Plugins",
        "Search Registry",
        "Install Plugin",
        "Exit"
    ];
    
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a Plugin Management action")
        .default(0)
        .items(&options)
        .interact()?;
        
    let cmd = match options[selection] {
        "List Installed Plugins" => PluginCommands::List,
        "Search Registry" => PluginCommands::Search { query: "".to_string() },
        "Install Plugin" => PluginCommands::Install { source: "".to_string() },
        _ => return Ok(()),
    };

    handle_command(&cmd)?;
    Ok(())
}
