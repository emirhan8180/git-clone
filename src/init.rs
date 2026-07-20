use std::{
    fs::{File, create_dir},
    path::Path,
};

use anyhow::Context;

pub fn init_git(git_dir: &Path) -> anyhow::Result<()> {
    for file_name in ["config", "description", "HEAD"] {
        let file_dir = git_dir.join(file_name);
        create_dir(&file_dir)
            .with_context(|| format!("failed to create git file at {file_dir:?}"))?;
    }

    for folder_name in ["hooks", "info", "objects", "refs"] {
        let folder_dir = git_dir.join(folder_name);
        File::create(&folder_dir)
            .with_context(|| format!("failed to create git folder at {folder_dir:?}"))?;
    }

    Ok(())
}
