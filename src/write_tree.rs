use std::{
    fs::{self, read_dir},
    os::unix::ffi::OsStrExt,
    path::Path,
};

use anyhow::Context;
use is_executable::IsExecutable;

use crate::object::{Object, ObjectKind};

pub fn get_tree(path: &Path) -> anyhow::Result<String> {
    let mut content = Vec::new();

    for entry in read_dir(path).with_context(|| format!("failed to read the directory {path:?}"))? {
        let entry = entry.context("failed to read entry")?;
        if entry.file_name() == ".git" {
            continue;
        }

        let path = entry.path();
        let (mode, hash) = if path.is_dir() {
            (b"040000", get_tree(&path)?)
        } else {
            let mode = if path.is_executable() {
                b"100755"
            } else if path.is_symlink() {
                b"120000"
            } else {
                b"100644"
            };

            let file_content = fs::read(&path)
                .with_context(|| format!("failed to read contents from {path:?}"))?;
            let hash = Object::new(&file_content, ObjectKind::Blob).get_hash(true)?;
            (mode, hash)
        };

        content.extend_from_slice(mode);
        content.push(b' ');
        content.extend_from_slice(path.as_os_str().as_bytes());
        content.push(0);
        content.extend_from_slice(hash.as_bytes());
    }

    Object::new(&content, ObjectKind::Tree).get_hash(true)
}
