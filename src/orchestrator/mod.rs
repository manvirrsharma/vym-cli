pub mod discovery;
pub mod runner;
pub mod watcher;
pub mod health;
pub mod dashboard;

use crate::commands::dev::DevArgs;
use std::error::Error;

pub fn run(args: DevArgs) -> Result<(), Box<dyn Error>> {
    dashboard::render_header();
    
    // 1. Discover Workspace
    let services = discovery::scan_workspace(args.targets, args.all)?;
    
    // 2. Start Services with UI Feedback
    runner::start_services(&services)?;
    
    // 3. Monitor Health
    health::monitor(&services);
    
    // 4. Start File Watcher
    watcher::start_watching();
    
    // 5. Render active dashboard block
    dashboard::render_dashboard(&services);
    
    Ok(())
}
