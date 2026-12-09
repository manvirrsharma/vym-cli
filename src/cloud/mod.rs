pub mod auth;
pub mod project;
pub mod app;
pub mod services;
pub mod networking;
pub mod observability;
pub mod billing;
pub mod team;
pub mod interactive;

use crate::commands::cloud::{CloudArgs, CloudCommands};
use std::error::Error;

pub fn run(args: CloudArgs) -> Result<(), Box<dyn Error>> {
    match args.command {
        Some(cmd) => handle_command(&cmd)?,
        None => interactive::run_menu()?,
    }
    Ok(())
}

pub fn handle_command(cmd: &CloudCommands) -> Result<(), Box<dyn Error>> {
    match cmd {
        CloudCommands::Login => auth::login()?,
        CloudCommands::Logout => auth::logout()?,
        CloudCommands::Whoami => auth::whoami()?,
        CloudCommands::Project { action, name } => project::handle(action, name.as_deref())?,
        CloudCommands::Status => observability::status()?,
        CloudCommands::Monitor => observability::monitor()?,
        CloudCommands::Logs => observability::logs()?,
        CloudCommands::Metrics => observability::metrics()?,
        CloudCommands::Database { action, db_type } => services::database(action, db_type.as_deref())?,
        CloudCommands::Storage { action, name } => services::storage(action, name.as_deref())?,
        CloudCommands::Domains { action, name } => networking::domains(action, name.as_deref())?,
        CloudCommands::Scale { service, instances } => app::scale(service, instances)?,
        CloudCommands::Deploy => println!("Cloud deployment triggered"),
        _ => println!("Command not yet fully simulated in this mock"),
    }
    Ok(())
}
