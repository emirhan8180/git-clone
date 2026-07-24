use std::{fs::File, io::Read, path::Path};

use anyhow::{Context, bail};

pub fn pretty_print(contents: &[u8], object_kind: &str) -> anyhow::Result<()> {
    let null_pos = contents
        .iter()
        .position(|&c| c == 0)
        .context("object has an invalid format")?;
    let mut remaining_content = &contents[null_pos + 1..];

    match object_kind {
        "blob" => print!("{}", String::from_utf8_lossy(remaining_content)),
        "tree" => {
            while !remaining_content.is_empty() {
                let space = remaining_content.iter().position(|&c| c == b' ').unwrap();
                let mode = str::from_utf8(&remaining_content[..space]).unwrap();
                let null = remaining_content.iter().position(|&c| c == 0).unwrap();
                let path = str::from_utf8(&remaining_content[space + 1..null]).unwrap();
                let hash = hex::encode(&remaining_content[null + 1..null + 21]);

                let content = get_object(&hash)?;

                let kind = get_kind(&content)
                    .with_context(|| format!("the object {hash} has an invalid format"))?;

                println!("{mode} {kind} {hash}      {path}");

                remaining_content = &remaining_content[null + 21..];
            }
        }
        "commit" => {
            let null = remaining_content.iter().position(|&c| c == 0).unwrap();
            let message = str::from_utf8(&remaining_content[..null])?;
            let hash = hex::encode(&remaining_content[null + 1..null + 21]);
            remaining_content = &remaining_content[null + 21..];

            println!("tree {hash}");
            if !remaining_content.is_empty() {
                println!("parent: commit {}", hex::encode(remaining_content));
            }
            println!();
            print!("{message}");
        }
        _ => bail!("unknown object type"),
    }

    Ok(())
}

pub fn get_object(hash: &str) -> anyhow::Result<Vec<u8>> {
    let file_path = Path::new(".git/objects").join(&hash[..2]).join(&hash[2..]);
    let file = File::open(&file_path)
        .with_context(|| format!("failed to open the file at {file_path:?}"))?;

    let mut decoder = flate2::read::ZlibDecoder::new(file);
    let mut contents = Vec::new();
    decoder
        .read_to_end(&mut contents)
        .with_context(|| format!("failed to decompress contents of {file_path:?}"))?;

    Ok(contents)
}

pub fn get_kind(contents: &[u8]) -> Option<&str> {
    str::from_utf8(&contents[..contents.iter().position(|&c| c == b' ')?]).ok()
}
