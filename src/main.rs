#![allow(dead_code)]

use clap::{Parser, Subcommand};
use colored::*;

mod commands;
mod core;
mod templates;
mod generators;
mod makers;
mod packager;
mod orchestrator;
mod builder;
mod database;
mod deployer;
mod cloud;
mod plugin;

// Removed old monolithic modules for the new architecture
// mod plugins;
// mod templates;
// mod ci;
// mod cloud;
// mod workspace;
// mod project;
// mod package;
// mod routing;

#[derive(Parser)]
#[command(name = "vym")]
#[command(version)]
#[command(about = "Unified ecosystem CLI for the Vyauma workspace", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new Vyauma workspace
    #[command(alias = "init")]
    New(commands::new::NewArgs),

    /// Scaffold a new project (App, API, Web, Mobile, Desktop, Package, Workspace)
    Create(commands::create::CreateArgs),

    /// Code Generation (Controller, Service, Repository, Entity, etc.)
    Make(commands::make::MakeArgs),

    /// Install a package or VAM module (e.g. vym install @vam/auth)
    #[command(alias = "i")]
    Install(commands::add::AddArgs),

    /// Install a package
    Add(commands::add::AddArgs),

    /// Remove a package
    Remove(commands::remove::RemoveArgs),

    /// Update a package
    Update(commands::update::UpdateArgs),

    /// Package Management (Legacy)
    Package(commands::package::PackageArgs),

    /// Monorepo Workspace Management
    Workspace(commands::workspace::WorkspaceArgs),

    /// Development server
    Dev(commands::dev::DevArgs),

    /// Build project for production
    Build(commands::build::BuildArgs),

    /// Deploy project
    Deploy(commands::deploy::DeployArgs),

    /// Database tooling
    Db(commands::db::DbArgs),

    /// Diagnostics and environment checks
    Doctor(commands::doctor::DoctorArgs),

    /// VAM Function App management
    Vam(commands::vam::VamArgs),

    /// Check status of all Vyauma ecosystem services
    Status(commands::status::StatusArgs),

    /// Cloud Platform tooling
    Cloud(commands::cloud::CloudArgs),

    /// Authentication and Identity
    Auth(commands::auth::AuthArgs),

    /// Configuration management
    Config(commands::config::ConfigArgs),

    /// Plugin management
    Plugin(commands::plugin::PluginArgs),
    
    /// Print version
    Version,
}

fn main() {
    let cli = Cli::parse();

    // Setup global error handling here in the future
    
    let result = match cli.command {
        Commands::New(args) => commands::new::execute(args),
        Commands::Create(args) => commands::create::execute(args),
        Commands::Make(args) => commands::make::execute(args),
        Commands::Install(args) => (|| -> Result<(), Box<dyn std::error::Error>> {
            let mut other_pkgs = Vec::new();
            for pkg in args.packages {
                if let Some(vam_app) = pkg.strip_prefix("@vam/") {
                    commands::vam::execute(commands::vam::VamArgs {
                        action: commands::vam::VamAction::Install {
                            app: vam_app.to_string(),
                        },
                    })?;
                } else {
                    other_pkgs.push(pkg);
                }
            }
            if !other_pkgs.is_empty() {
                commands::add::execute(commands::add::AddArgs {
                    packages: other_pkgs,
                    dev: args.dev,
                    workspace: args.workspace,
                    offline: args.offline,
                })?;
            }
            Ok(())
        })(),
        Commands::Add(args) => commands::add::execute(args),
        Commands::Remove(args) => commands::remove::execute(args),
        Commands::Update(args) => commands::update::execute(args),
        Commands::Package(args) => commands::package::execute(args),
        Commands::Workspace(args) => commands::workspace::execute(args),
        Commands::Dev(args) => commands::dev::execute(args),
        Commands::Build(args) => commands::build::execute(args),
        Commands::Deploy(args) => commands::deploy::execute(args),
        Commands::Db(args) => commands::db::execute(args),
        Commands::Doctor(args) => commands::doctor::execute(args),
        Commands::Vam(args) => commands::vam::execute(args),
        Commands::Status(args) => commands::status::execute(args),
        Commands::Cloud(args) => commands::cloud::execute(args),
        Commands::Auth(args) => commands::auth::execute(args),
        Commands::Config(args) => commands::config::execute(args),
        Commands::Plugin(args) => commands::plugin::execute(args),
        Commands::Version => {
            println!("vym {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
    };

    if let Err(e) = result {
        eprintln!("{} {}", "✖".red().bold(), e.to_string().red());
        std::process::exit(1);
    }
}
