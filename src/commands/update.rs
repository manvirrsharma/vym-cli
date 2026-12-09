use clap::Args;
use std::error::Error;
use crate::packager::PackageManager;

#[derive(Args, Debug)]
pub struct UpdateArgs {
    #[arg(help = "Packages to update")]
    pub packages: Vec<String>,
    #[arg(long, help = "Target specific workspace package")]
    pub workspace: Option<String>,
}

pub fn execute(args: UpdateArgs) -> Result<(), Box<dyn Error>> {
    let pm = PackageManager::new();
    pm.update(args.packages, args.workspace)?;
    Ok(())
}
