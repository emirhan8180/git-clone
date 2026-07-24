use std::{
    fs::create_dir_all,
    path::{Path, PathBuf},
};

use anyhow::Context;
use clap::{ArgGroup, Parser, Subcommand};
use git_clone::{
    cat_file::{get_kind, get_object, pretty_print},
    hash_object::hash_object,
    init::init_git,
    object::Object,
};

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

    #[command(group(ArgGroup::new("print_mode").required(true).multiple(false)))]
    CatFile {
        #[arg(short = 'p', group = "print_mode")]
        pretty: bool,
        #[arg(short = 't', group = "print_mode")]
        kind: bool,
        hash: String,
    },

    WriteTree,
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

        Commands::CatFile { pretty, kind, hash } => {
            let contents = get_object(&hash)?;

            let object_kind = get_kind(&contents)
                .with_context(|| format!("the object {hash} has an invalid format"))?;

            match (pretty, kind) {
                (false, true) => println!("{object_kind}"),
                (true, false) => pretty_print(&contents, object_kind)?,
                _ => panic!("both pretty-print and kind can not be entered at the same time"),
            }
        }

        Commands::WriteTree => println!("{}", Object::get_tree(Path::new("."))?.hash_str),
    }

    Ok(())
}
