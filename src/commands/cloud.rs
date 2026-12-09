use clap::{Args, Subcommand};
use std::error::Error;
use crate::cloud;

#[derive(Args, Debug)]
pub struct CloudArgs {
    #[command(subcommand)]
    pub command: Option<CloudCommands>,
}

#[derive(Subcommand, Debug)]
pub enum CloudCommands {
    Login,
    Logout,
    Whoami,
    Project {
        #[arg(help = "Action (create, list, delete, switch)")]
        action: String,
        #[arg(help = "Project name (optional)")]
        name: Option<String>,
    },
    Apps,
    Deploy,
    Status,
    Logs,
    Metrics,
    Monitor,
    Secrets,
    Domains {
        #[arg(help = "Action (add, remove, list)")]
        action: String,
        #[arg(help = "Domain name")]
        name: Option<String>,
    },
    Database {
        #[arg(help = "Action (create, list, delete)")]
        action: String,
        #[arg(help = "Database type")]
        db_type: Option<String>,
    },
    Storage {
        #[arg(help = "Action (create, list, delete)")]
        action: String,
        #[arg(help = "Storage bucket name")]
        name: Option<String>,
    },
    Scale {
        #[arg(help = "Service to scale")]
        service: String,
        #[arg(long, help = "Number of instances")]
        instances: Option<u32>,
    },
    Cache,
    Queue,
    Functions,
    Regions,
    Billing,
    Team,
}

pub fn execute(args: CloudArgs) -> Result<(), Box<dyn Error>> {
    cloud::run(args)?;
    Ok(())
}
