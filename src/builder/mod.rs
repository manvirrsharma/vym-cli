pub mod discovery;
pub mod compiler;
pub mod optimizer;
pub mod bundler;
pub mod artifacts;
pub mod reporter;

use crate::commands::build::BuildArgs;
use std::error::Error;

pub fn run(args: BuildArgs) -> Result<(), Box<dyn Error>> {
    reporter::render_header(if args.production { "Production" } else { "Development" });
    
    // 1. Discover Workspace & Validate
    let targets = discovery::scan_and_sort(&args.targets)?;
    
    // 2. Compile Packages
    compiler::compile(&targets)?;
    
    // 3. Optimize (Tree shaking, etc.)
    optimizer::optimize(&targets)?;
    
    // 4. Bundle Assets
    bundler::bundle(&targets)?;
    
    // 5. Package Artifacts
    artifacts::package(&targets)?;
    
    // 6. Generate Build Report
    reporter::render_summary(&targets, args.analyze);
    
    Ok(())
}
