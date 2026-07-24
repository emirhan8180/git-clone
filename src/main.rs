use std::{
    fs::{File, create_dir_all},
    io::Read,
    path::{Path, PathBuf},
};

use anyhow::Context;
use clap::{ArgGroup, Parser, Subcommand};
use git_clone::{
    cat_file::{PrintMode, get_print_value},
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
            let file_path = Path::new(".git/objects").join(&hash[..2]).join(&hash[2..]);
            let file = File::open(&file_path)
                .with_context(|| format!("failed to open the file at {file_path:?}"))?;

            let mut decoder = flate2::read::ZlibDecoder::new(file);
            let mut contents = String::new();
            decoder
                .read_to_string(&mut contents)
                .with_context(|| format!("failed to decompress contents of {file_path:?}"))?;

            let mode = match (pretty, kind) {
                (true, false) => PrintMode::Pretty,
                (false, true) => PrintMode::Kind,
                _ => panic!("both pretty-print and kind can not be entered at the same time"),
            };

            let result = get_print_value(&contents, mode)
                .with_context(|| format!("object in {file_path:?} is not in correct format"))?;

            print!("{result}");
        }

        Commands::WriteTree => println!("{}", Object::get_tree(Path::new("."))?.hash_str),
    }

    Ok(())
}
