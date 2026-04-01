mod commands;
mod scaffolder;
mod dependencies;
mod python_env;
mod progress;

use clap::{Parser, Subcommand};
use anyhow::Result;

#[derive(Parser)]
#[command(
    name = "penguin",
    about = "A build tool for production ML/FastAPI servers",
    version = "0.1.0"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scaffold a new ML API project
    New {
        /// Project name
        name: String,

        /// Template to use (minimal, multi-model, async-heavy)
        #[arg(short, long)]
        template: Option<String>,

        /// ML framework (torch, onnx, tflite)
        #[arg(short, long)]
        framework: Option<String>,

        /// Skip virtual environment setup and pip install
        #[arg(long)]
        no_setup: bool,
    },

    /// Add a new model/detector to an existing project
    Add {
        /// What to add
        #[command(subcommand)]
        resource: AddResource,
    },

    /// Initialize penguin in an existing directory
    Init,
}

#[derive(Subcommand)]
enum AddResource {
    /// Add a new model to the project
    Model {
        /// Model name
        name: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::New { name, template, framework, no_setup } => {
            commands::new::run(name, template, framework, no_setup)?;
        }
        Commands::Add { resource } => match resource {
            AddResource::Model { name } => {
                commands::add::run(name)?;
            }
        },
        Commands::Init => {
            commands::init::run()?;
        }
    }

    Ok(())
}