mod cache;
mod commands;
mod workspace;

use clap::{Parser, Subcommand};
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::process;

use crate::commands::init::InitLanguage;

#[derive(Debug, Parser)]
#[command(
    name = "lazel",
    version,
    about = "A lightweight, language-agnostic monorepo task orchestrator"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Initialize a starter lazel.toml for a project
    Init {
        /// Target directory to initialize (defaults to the current directory)
        #[arg(value_name = "PATH")]
        path: Option<PathBuf>,
        /// Language template to generate instead of auto-detecting
        #[arg(long, value_enum, value_name = "LANG")]
        lang: Option<InitLanguage>,
        /// Overwrite an existing lazel.toml file
        #[arg(long)]
        force: bool,
    },
    /// Run tasks in the workspace
    Run {
        /// Bare task names or qualified project:task selectors
        #[arg(required = true, value_name = "TASK")]
        tasks: Vec<String>,
        /// Select targets in projects matching this name pattern
        #[arg(long, value_name = "PROJECT-PATTERN")]
        filter: Option<String>,
        /// Maximum number of concurrent tasks
        #[arg(long, default_value = "1", value_name = "N")]
        concurrency: NonZeroUsize,
        /// Run recipes with the inherited environment and bypass cached results
        #[arg(long)]
        no_cache: bool,
    },
    /// Update Lazel to the latest stable release
    #[command(visible_alias = "upgrade")]
    Update,
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Init { path, lang, force } => {
            commands::init::execute(path.as_deref(), lang, force)
        }
        Commands::Run {
            tasks,
            filter,
            concurrency,
            no_cache,
        } => commands::run::execute(&tasks, filter.as_deref(), concurrency.get(), no_cache),
        Commands::Update => commands::update::execute(),
    };

    let code = match result {
        Ok(code) => code,
        Err(error) => {
            eprintln!("lazel: {error:#}");
            1
        }
    };
    process::exit(code);
}
