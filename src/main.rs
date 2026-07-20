use std::{fs::create_dir_all, path::PathBuf};

use anyhow::Context;
use clap::{Parser, Subcommand};
use git_clone::init::init_git;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Init {
        #[arg(default_value = ".")]
        dir: PathBuf,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { dir } => {
            let git_dir = dir.join(".git");
            create_dir_all(&git_dir)
                .with_context(|| format!("failed to create .git directory at {git_dir:?}"))?;

            init_git(&git_dir)?;
        }
    }

    Ok(())
}
