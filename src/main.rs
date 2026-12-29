mod affected;
mod cache;
mod commands;
mod workspace;

use clap::{Parser, Subcommand};
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::process;

use crate::commands::init::InitLanguage;
use crate::commands::run::{DryFormat, RunOptions};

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
    /// Discover projects and generate a starter lazel.toml at the workspace root
    Init {
        /// Target directory to initialize (defaults to the current directory)
        #[arg(value_name = "PATH")]
        path: Option<PathBuf>,
        /// Generate one root language template instead of discovering projects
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
        /// Select only projects affected by Git changes and their dependents
        #[arg(long)]
        affected: bool,
        /// Base Git ref for --affected comparisons
        #[arg(long, requires = "affected", value_name = "REF")]
        base: Option<String>,
        /// Head Git ref for --affected comparisons (defaults to working tree)
        #[arg(long, requires = "base", value_name = "REF")]
        head: Option<String>,
        /// Print the execution plan without running commands
        #[arg(
            long,
            value_enum,
            num_args = 0..=1,
            default_missing_value = "text",
            require_equals = true,
            conflicts_with = "graph",
            value_name = "FORMAT"
        )]
        dry: Option<DryFormat>,
        /// Export the resolved task graph as Graphviz DOT (stdout or file path) without running commands
        #[arg(
            long,
            num_args = 0..=1,
            default_missing_value = "-",
            require_equals = true,
            conflicts_with = "dry",
            value_name = "PATH"
        )]
        graph: Option<String>,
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
            affected,
            base,
            head,
            dry,
            graph,
            concurrency,
            no_cache,
        } => commands::run::execute(RunOptions {
            selectors: &tasks,
            filter: filter.as_deref(),
            affected,
            base: base.as_deref(),
            head: head.as_deref(),
            dry,
            graph: graph.as_deref(),
            concurrency: concurrency.get(),
            no_cache,
        }),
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
