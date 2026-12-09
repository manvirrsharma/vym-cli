use clap::Args;
use std::error::Error;
use crate::packager::PackageManager;

#[derive(Args, Debug)]
pub struct AddArgs {
    #[arg(help = "Packages to install")]
    pub packages: Vec<String>,
    #[arg(long, help = "Install as devDependency")]
    pub dev: bool,
    #[arg(long, help = "Target specific workspace package")]
    pub workspace: Option<String>,
    #[arg(long, help = "Run offline")]
    pub offline: bool,
}

pub fn execute(args: AddArgs) -> Result<(), Box<dyn Error>> {
    if args.packages.is_empty() { return Err("No packages specified.".into()); }
    let pm = PackageManager::new();
    pm.add(args.packages, args.dev, args.workspace, args.offline)?;
    Ok(())
}
