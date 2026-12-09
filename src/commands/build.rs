use clap::Args;
use std::error::Error;
use crate::builder;

#[derive(Args, Debug)]
pub struct BuildArgs {
    #[arg(help = "Target apps or packages to build")]
    pub targets: Vec<String>,

    #[arg(long, help = "Build in release mode")]
    pub release: bool,

    #[arg(long, help = "Build in production mode")]
    pub production: bool,

    #[arg(long, help = "Build in debug mode")]
    pub debug: bool,

    #[arg(long, help = "Analyze bundle size and optimization")]
    pub analyze: bool,

    #[arg(long, help = "Watch for changes and rebuild")]
    pub watch: bool,

    #[arg(long, help = "Clean build cache before building")]
    pub clean: bool,

    #[arg(long, help = "Do not use cache")]
    pub no_cache: bool,

    #[arg(long, help = "Run builds in parallel")]
    pub parallel: bool,

    #[arg(long, help = "Enable profiling during build")]
    pub profile: bool,

    #[arg(long, help = "Output verbose build statistics")]
    pub stats: bool,

    #[arg(long, help = "Enable verbose logging")]
    pub verbose: bool,
}

pub fn execute(args: BuildArgs) -> Result<(), Box<dyn Error>> {
    builder::run(args)?;
    Ok(())
}
