pub mod connection;
pub mod migration;
pub mod seeder;
pub mod schema;
pub mod backup;
pub mod studio;
pub mod interactive;

use crate::commands::db::{DbArgs, DbCommands};
use std::error::Error;

pub fn run(args: DbArgs) -> Result<(), Box<dyn Error>> {
    match args.command {
        Some(cmd) => handle_command(&cmd)?,
        None => interactive::run_menu()?,
    }
    Ok(())
}

pub fn handle_command(cmd: &DbCommands) -> Result<(), Box<dyn Error>> {
    match cmd {
        DbCommands::Init => println!("Database configuration initialized"),
        DbCommands::Connect => connection::connect()?,
        DbCommands::Status => connection::status()?,
        DbCommands::Migrate => migration::migrate()?,
        DbCommands::Rollback => migration::rollback()?,
        DbCommands::Reset => migration::reset()?,
        DbCommands::Refresh => migration::refresh()?,
        DbCommands::Seed => seeder::seed()?,
        DbCommands::Studio => studio::launch()?,
        DbCommands::Backup => backup::backup()?,
        DbCommands::Restore => backup::restore()?,
        DbCommands::Diff => schema::diff()?,
        DbCommands::Validate => schema::validate()?,
        _ => println!("Command not yet fully implemented in this mockup"),
    }
    Ok(())
}
