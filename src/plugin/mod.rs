pub mod registry;
pub mod manager;
pub mod manifest;
pub mod scaffold;
pub mod sandbox;
pub mod interactive;

use crate::commands::plugin::{PluginArgs, PluginCommands};
use std::error::Error;

pub fn run(args: PluginArgs) -> Result<(), Box<dyn Error>> {
    match args.command {
        Some(cmd) => handle_command(&cmd)?,
        None => interactive::run_menu()?,
    }
    Ok(())
}

pub fn handle_command(cmd: &PluginCommands) -> Result<(), Box<dyn Error>> {
    match cmd {
        PluginCommands::Install { source } => manager::install(source)?,
        PluginCommands::Uninstall { name } => manager::uninstall(name)?,
        PluginCommands::Search { query } => registry::search(query)?,
        PluginCommands::Create { name } => scaffold::create(name)?,
        PluginCommands::List => manager::list()?,
        _ => println!("Plugin command not fully mocked yet."),
    }
    Ok(())
}
