use clap::{Args, Subcommand};
use std::error::Error;
use crate::plugin;

#[derive(Args, Debug)]
pub struct PluginArgs {
    #[command(subcommand)]
    pub command: Option<PluginCommands>,
}

#[derive(Subcommand, Debug)]
pub enum PluginCommands {
    Install {
        #[arg(help = "Plugin name or URL")]
        source: String,
    },
    Uninstall {
        #[arg(help = "Plugin name")]
        name: String,
    },
    Update {
        #[arg(help = "Plugin name")]
        name: Option<String>,
    },
    Enable {
        #[arg(help = "Plugin name")]
        name: String,
    },
    Disable {
        #[arg(help = "Plugin name")]
        name: String,
    },
    List,
    Search {
        #[arg(help = "Query to search the plugin registry")]
        query: String,
    },
    Info {
        #[arg(help = "Plugin name")]
        name: String,
    },
    Verify {
        #[arg(help = "Plugin name")]
        name: String,
    },
    Doctor,
    Publish,
    Login,
    Logout,
    Create {
        #[arg(help = "Plugin name to scaffold")]
        name: String,
    },
}

pub fn execute(args: PluginArgs) -> Result<(), Box<dyn Error>> {
    plugin::run(args)?;
    Ok(())
}
