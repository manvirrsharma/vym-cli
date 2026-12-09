use clap::Args;
use std::error::Error;
use dialoguer::{theme::ColorfulTheme, Select, Input};
use indicatif::{ProgressBar, ProgressStyle};
use std::thread::sleep;
use std::time::Duration;
use colored::*;

use crate::generators::{Generator, app::AppGenerator, package::PackageGenerator, module::ModuleGenerator};

#[derive(Args, Debug)]
pub struct CreateArgs {
    #[arg(help = "The type of resource to create (app, package, module, etc.)")]
    pub resource_type: Option<String>,

    #[arg(help = "The name of the resource")]
    pub name: Option<String>,

    #[arg(long, help = "Comma-separated dependencies")]
    pub depends: Option<String>,

    #[arg(long, help = "Bypass interactive prompts")]
    pub yes: bool,
    
    #[arg(long, help = "Force creation even if resource exists")]
    pub force: bool,
}

pub fn execute(args: CreateArgs) -> Result<(), Box<dyn Error>> {
    let mut final_resource_type = args.resource_type.clone().unwrap_or_default();
    let mut final_name = args.name.clone().unwrap_or_default();
    let mut final_depends = args.depends.clone().unwrap_or_default();

    if !args.yes {
        if final_resource_type.is_empty() {
            let resource_types = &["App", "Package", "Module", "Library", "Plugin"];
            let selection = Select::with_theme(&ColorfulTheme::default())
                .with_prompt("What would you like to create?")
                .default(0)
                .items(&resource_types[..])
                .interact()?;
            final_resource_type = resource_types[selection].to_lowercase();
        }

        if final_name.is_empty() {
            final_name = Input::with_theme(&ColorfulTheme::default())
                .with_prompt(format!("{} Name", final_resource_type))
                .interact_text()?;
        }
        
        if final_depends.is_empty()
            && (final_resource_type == "package" || final_resource_type == "app") {
                final_depends = Input::with_theme(&ColorfulTheme::default())
                    .with_prompt("Dependencies (comma separated)?")
                    .allow_empty(true)
                    .interact_text()?;
            }
    }

    if final_resource_type.is_empty() || final_name.is_empty() {
        return Err("Resource type and name are required.".into());
    }

    let deps_list: Vec<String> = final_depends.split(',').filter(|s| !s.trim().is_empty()).map(|s| s.trim().to_string()).collect();

    let generator: Box<dyn Generator> = match final_resource_type.as_str() {
        "app" => Box::new(AppGenerator { name: final_name.clone(), dependencies: deps_list }),
        "package" => Box::new(PackageGenerator { name: final_name.clone(), dependencies: deps_list }),
        "module" => Box::new(ModuleGenerator { name: final_name.clone() }),
        _ => return Err(format!("Unsupported resource type: {}", final_resource_type).into()),
    };

    if !args.force {
        if let Err(e) = generator.validate() {
            println!("{} {}", "✖".red(), e);
            println!("Suggest: use `vym update` or `vym remove`");
            return Ok(());
        }
    }

    let pb = ProgressBar::new_spinner();
    pb.set_style(ProgressStyle::default_spinner()
        .tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ")
        .template("{spinner:.green} {msg}")?);

    pb.set_message(format!("Generating {}...", final_resource_type));
    
    if let Err(e) = generator.generate() {
        pb.finish_and_clear();
        println!("{} Generation failed: {}", "✖".red(), e);
        generator.rollback().unwrap_or_default();
        return Ok(());
    }
    sleep(Duration::from_millis(300));
    pb.set_message("Registering resource...");

    if let Err(e) = generator.register() {
        pb.finish_and_clear();
        println!("{} Registration failed: {}", "✖".red(), e);
        generator.rollback().unwrap_or_default();
        return Ok(());
    }
    sleep(Duration::from_millis(300));

    pb.finish_and_clear();
    
    let capitalized_type = format!("{}{}", final_resource_type[..1].to_uppercase(), &final_resource_type[1..]);
    
    println!("{} {} created", "✔".green(), capitalized_type);
    println!("{} Registered in workspace", "✔".green());
    println!("{} Dependencies updated", "✔".green());
    
    println!("\n✨ Done! Resource is ready.");
    println!("\nNext steps:");
    if final_resource_type == "package" {
        println!("  vym make controller {}", final_name);
    }
    println!("  vym dev");

    Ok(())
}
