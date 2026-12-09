pub mod pipeline;
pub mod release;
pub mod rollback;
pub mod health;
pub mod history;
pub mod interactive;

use crate::commands::deploy::DeployArgs;
use std::error::Error;
use colored::*;

pub fn run(args: DeployArgs) -> Result<(), Box<dyn Error>> {
    if args.rollback {
        rollback::execute("Previous Release")?;
        return Ok(());
    }

    if args.history {
        history::show("Current Workspace")?;
        return Ok(());
    }

    let env = if args.production {
        "Production".to_string()
    } else if args.staging {
        "Staging".to_string()
    } else if args.preview {
        "Preview".to_string()
    } else if let Some(first_target) = args.targets.first() {
        first_target.clone()
    } else {
        return interactive::run_menu();
    };

    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Workspace        {}", "Operlly".cyan());
    println!("Environment      {}", env.green());
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    pipeline::execute(&env)?;

    let release_id = release::create_release()?;
    health::verify()?;
    release::activate(&release_id)?;

    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Release          {}", release_id.cyan());
    println!("Duration         {}", "42 seconds".cyan());
    println!("URL              {}", "https://operlly.com".green());
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    Ok(())
}
