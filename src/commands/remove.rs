use clap::Args;
use std::error::Error;
use crate::packager::PackageManager;

#[derive(Args, Debug)]
pub struct RemoveArgs {
    #[arg(help = "Packages to remove")]
    pub packages: Vec<String>,
    #[arg(long, help = "Target specific workspace package")]
    pub workspace: Option<String>,
}

pub fn execute(args: RemoveArgs) -> Result<(), Box<dyn Error>> {
    if args.packages.is_empty() { return Err("No packages specified.".into()); }
    let pm = PackageManager::new();
    pm.remove(args.packages, args.workspace)?;
    Ok(())
}
