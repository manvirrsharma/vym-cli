use clap::{Args, Subcommand};
use std::error::Error;
use crate::database;

#[derive(Args, Debug)]
pub struct DbArgs {
    #[command(subcommand)]
    pub command: Option<DbCommands>,
}

#[derive(Subcommand, Debug)]
pub enum DbCommands {
    /// Initialize database configuration
    Init,
    /// Connect and verify credentials
    Connect,
    /// Display database status
    Status,
    /// Run pending migrations
    Migrate,
    /// Rollback the last migration
    Rollback,
    /// Drop and recreate the database
    Reset,
    /// Rollback, migrate, and seed
    Refresh,
    /// Run database seeders
    Seed,
    /// Launch the Database Studio browser UI
    Studio,
    /// Generate ORM models and repositories
    Generate,
    /// Validate schema, indexes, and keys
    Validate,
    /// Generate a database backup
    Backup,
    /// Restore a database backup
    Restore,
    /// Import data from SQL, CSV, or JSON
    Import,
    /// Export data to SQL, CSV, or JSON
    Export,
    /// Compare schema, database, and migrations
    Diff,
    /// Synchronize schema and models
    Sync,
    /// Launch interactive SQL shell
    Shell,
    /// View database logs
    Logs,
    /// Inspect schema (tables, views, etc.)
    Inspect,
}

pub fn execute(args: DbArgs) -> Result<(), Box<dyn Error>> {
    database::run(args)?;
    Ok(())
}
