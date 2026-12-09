use clap::Args;
use std::error::Error;
use dialoguer::{theme::ColorfulTheme, Select, Input};
use indicatif::{ProgressBar, ProgressStyle};
use std::thread::sleep;
use std::time::Duration;
use colored::*;

use crate::makers::{Maker, controller::ControllerMaker, service::ServiceMaker, repository::RepositoryMaker, dto::DtoMaker, crud::CrudMaker};

#[derive(Args, Debug)]
pub struct MakeArgs {
    #[arg(index = 1, help = "The target to generate (controller, service, repository, etc.)")]
    pub target: Option<String>,

    #[arg(index = 2, help = "The name of the resource")]
    pub name: Option<String>,

    #[arg(long, help = "Target package directory")]
    pub package: Option<String>,

    #[arg(long, help = "Target app directory")]
    pub app: Option<String>,

    #[arg(long, help = "Force generation even if file exists")]
    pub force: bool,

    #[arg(long, help = "Bypass interactive prompts")]
    pub yes: bool,
}

pub fn execute(args: MakeArgs) -> Result<(), Box<dyn Error>> {
    let mut final_target = args.target.clone().unwrap_or_default();
    let mut final_name = args.name.clone().unwrap_or_default();

    if !args.yes {
        if final_target.is_empty() {
            let targets = &["Controller", "Service", "Repository", "DTO", "CRUD"];
            let selection = Select::with_theme(&ColorfulTheme::default())
                .with_prompt("What do you want to generate?")
                .default(0)
                .items(&targets[..])
                .interact()?;
            final_target = targets[selection].to_lowercase();
        }

        if final_name.is_empty() {
            final_name = Input::with_theme(&ColorfulTheme::default())
                .with_prompt(format!("{} Name", final_target))
                .interact_text()?;
        }
    }

    if final_target.is_empty() || final_name.is_empty() {
        return Err("Target and name are required.".into());
    }

    let maker: Box<dyn Maker> = match final_target.as_str() {
        "controller" => Box::new(ControllerMaker { name: final_name.clone(), package: args.package.clone(), app: args.app.clone() }),
        "service" => Box::new(ServiceMaker { name: final_name.clone(), package: args.package.clone(), app: args.app.clone() }),
        "repository" => Box::new(RepositoryMaker { name: final_name.clone(), package: args.package.clone(), app: args.app.clone() }),
        "dto" => Box::new(DtoMaker { name: final_name.clone(), package: args.package.clone(), app: args.app.clone() }),
        "crud" => Box::new(CrudMaker { name: final_name.clone(), package: args.package.clone(), app: args.app.clone() }),
        _ => return Err(format!("Unsupported make target: {}", final_target).into()),
    };

    if !args.force {
        if let Err(e) = maker.validate() {
            println!("{} {}", "✖".red(), e);
            return Ok(());
        }
    }

    let pb = ProgressBar::new_spinner();
    pb.set_style(ProgressStyle::default_spinner()
        .tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ")
        .template("{spinner:.green} {msg}")?);

    pb.set_message(format!("Generating {}...", final_target));
    let start_time = std::time::Instant::now();
    
    if let Err(e) = maker.generate() {
        pb.finish_and_clear();
        println!("{} Generation failed: {}", "✖".red(), e);
        maker.rollback().unwrap_or_default();
        return Ok(());
    }
    sleep(Duration::from_millis(200));
    
    pb.set_message("Registering in barrel files...");
    if let Err(e) = maker.register() {
        pb.finish_and_clear();
        println!("{} Registration failed: {}", "✖".red(), e);
        maker.rollback().unwrap_or_default();
        return Ok(());
    }
    sleep(Duration::from_millis(200));

    pb.finish_and_clear();
    let elapsed = start_time.elapsed();
    
    let capitalized_target = format!("{}{}", final_target[..1].to_uppercase(), &final_target[1..]);
    
    println!("{} {} created", "✔".green(), capitalized_target);
    println!("{} Registered exports", "✔".green());
    println!("{} Execution time: {:?}", "✔".green(), elapsed);
    
    println!("\nNext");
    println!("  vym dev");

    Ok(())
}
