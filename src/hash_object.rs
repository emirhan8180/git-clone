use std::{
    fs,
    io::{self, Read},
    path::PathBuf,
};

use anyhow::{Context, bail};

use crate::object::{Object, ObjectKind};

pub fn hash_object(write: bool, use_stdin: bool, file: Option<PathBuf>) -> anyhow::Result<()> {
    let content = if use_stdin {
        let mut content = Vec::new();
        io::stdin()
            .read_to_end(&mut content)
            .context("failed to read content from stdin")?;
        content
    } else if let Some(path) = file {
        fs::read(&path).with_context(|| format!("failed to read content from {path:?}"))?
    } else {
        bail!("you should either pass stdin or file option");
    };

    let object = Object::new(&content, ObjectKind::Blob);

    if write {
        object.write()?;
    }

    println!("{}", object.hash_str);

    Ok(())
}
