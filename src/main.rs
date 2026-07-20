use std::{fs::create_dir_all, path::PathBuf};

use anyhow::Context;
use clap::{Parser, Subcommand};
use git_clone::{hash_object::hash_object, init::init_git};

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

    HashObject {
        #[arg(short)]
        write: bool,
        #[arg(long = "stdin")]
        use_stdin: bool,
        file: Option<PathBuf>,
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

        Commands::HashObject {
            write,
            use_stdin,
            file,
        } => hash_object(write, use_stdin, file)?,
    }

    Ok(())
}
