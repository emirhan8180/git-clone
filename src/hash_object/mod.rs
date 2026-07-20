mod utils;

use std::{
    fs::{self, File, create_dir},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use anyhow::Context;
use flate2::Compression;
use sha1::{Digest, Sha1};

use crate::hash_object::utils::get_content_object;

fn output_content_hash(content: &[u8], write: bool) -> anyhow::Result<()> {
    let data = get_content_object(content);

    let hash = hex::encode(Sha1::digest(&data));

    println!("{hash}");

    if write {
        let object_dir = Path::new(".git/objects").join(&hash[..2]);
        create_dir(&object_dir)
            .with_context(|| format!("failed to create object directory at {object_dir:?}"))?;

        let object_file_path = object_dir.join(&hash[2..]);
        let file = File::create(&object_file_path)
            .with_context(|| format!("failed to create object file at {object_file_path:?}"))?;

        let mut encoder = flate2::write::ZlibEncoder::new(file, Compression::default());
        encoder
            .write_all(&data)
            .with_context(|| format!("failed to write the encoded data to {object_file_path:?}"))?;
    }

    Ok(())
}

pub fn hash_object(write: bool, use_stdin: bool, file: Option<PathBuf>) -> anyhow::Result<()> {
    if use_stdin {
        let mut content = Vec::new();
        io::stdin()
            .read_to_end(&mut content)
            .context("failed to read content from stdin")?;
        output_content_hash(&content, write)?;
    }

    if let Some(path) = file {
        let content =
            fs::read(&path).with_context(|| format!("failed to read content from {path:?}"))?;
        output_content_hash(&content, write)?;
    }

    Ok(())
}
