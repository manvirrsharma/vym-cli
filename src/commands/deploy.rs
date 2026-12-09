use clap::Args;
use std::error::Error;
use crate::deployer;

#[derive(Args, Debug)]
pub struct DeployArgs {
    #[arg(help = "Target environment and apps (e.g. production api)")]
    pub targets: Vec<String>,

    #[arg(long, help = "Deploy to production")]
    pub production: bool,

    #[arg(long, help = "Deploy to staging")]
    pub staging: bool,

    #[arg(long, help = "Deploy to preview")]
    pub preview: bool,

    #[arg(long, help = "Rollback to previous release")]
    pub rollback: bool,

    #[arg(long, help = "View deployment history")]
    pub history: bool,

    #[arg(long, help = "Simulate deployment without changing files")]
    pub dry_run: bool,
}

pub fn execute(args: DeployArgs) -> Result<(), Box<dyn Error>> {
    deployer::run(args)?;
    Ok(())
}
