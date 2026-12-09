use clap::Args;
use std::error::Error;
use crate::orchestrator;

#[derive(Args, Debug)]
pub struct DevArgs {
    #[arg(help = "Target apps or services to run")]
    pub targets: Vec<String>,

    #[arg(long, help = "Run all services in workspace")]
    pub all: bool,

    #[arg(long, help = "Enable verbose logging")]
    pub verbose: bool,

    #[arg(long, help = "Enable debug mode")]
    pub debug: bool,

    #[arg(long, help = "Run without checking for updates")]
    pub offline: bool,

    #[arg(long, help = "Use Docker for databases/redis")]
    pub docker: bool,

    #[arg(long, help = "Clean caches before starting")]
    pub clean: bool,

    #[arg(long, help = "Do not use cache")]
    pub no_cache: bool,

    #[arg(long, help = "Specify base port")]
    pub port: Option<u16>,

    #[arg(long, help = "Enable profiling")]
    pub profile: bool,

    #[arg(long, help = "Open in browser")]
    pub open: bool,
}

pub fn execute(args: DevArgs) -> Result<(), Box<dyn Error>> {
    orchestrator::run(args)?;
    Ok(())
}
