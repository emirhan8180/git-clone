use std::{
    fs::{self, File, create_dir_all, read_dir},
    io::Write,
    os::unix::ffi::OsStrExt,
    path::Path,
};

use anyhow::Context;
use flate2::Compression;
use is_executable::IsExecutable;
use sha1::{Digest, Sha1, digest};

fn get_object_data(content: &[u8], kind: ObjectKind) -> Vec<u8> {
    let mut data = Vec::new();

    data.extend_from_slice(match kind {
        ObjectKind::Blob => b"blob",
        ObjectKind::Tree => b"tree",
        ObjectKind::Commit => b"commit",
    });
    data.push(b' ');
    data.extend_from_slice(content.len().to_string().as_bytes());
    data.push(0);
    data.extend_from_slice(content);
    data
}

pub struct Object {
    data: Vec<u8>,
    pub(crate) hash: digest::Output<Sha1>,
    pub hash_str: String,
}

pub enum ObjectKind {
    Blob,
    Tree,
    Commit,
}

impl Object {
    pub fn new(content: &[u8], kind: ObjectKind) -> Self {
        let data = get_object_data(content, kind);
        let hash = Sha1::digest(&data);

        Self {
            data,
            hash,
            hash_str: hex::encode(hash),
        }
    }

    pub fn write(&self) -> anyhow::Result<()> {
        let object_dir = Path::new(".git/objects").join(&self.hash_str[..2]);
        create_dir_all(&object_dir)
            .with_context(|| format!("failed to create object directory at {object_dir:?}"))?;

        let object_file_path = object_dir.join(&self.hash_str[2..]);
        let file = File::create(&object_file_path)
            .with_context(|| format!("failed to create object file at {object_file_path:?}"))?;

        let mut encoder = flate2::write::ZlibEncoder::new(file, Compression::default());
        encoder
            .write_all(&self.data)
            .with_context(|| format!("failed to write the encoded data to {object_file_path:?}"))?;

        Ok(())
    }

    pub fn get_tree(path: &Path) -> anyhow::Result<Self> {
        let mut content = Vec::new();

        for entry in
            read_dir(path).with_context(|| format!("failed to read the directory {path:?}"))?
        {
            let entry = entry.context("failed to read entry")?;
            if entry.file_name() == ".git" {
                continue;
            }

            let path = entry.path();
            let (mode, object): (&[u8], _) = if path.is_dir() {
                (b"040000", Self::get_tree(&path)?)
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

                let object = Self::new(&file_content, ObjectKind::Blob);

                object.write()?;

                (mode, object)
            };

            content.extend_from_slice(mode);
            content.push(b' ');
            content.extend_from_slice(path.as_os_str().as_bytes());
            content.push(0);
            content.extend_from_slice(&object.hash);
        }

        let object = Self::new(&content, ObjectKind::Tree);

        object.write()?;

        Ok(object)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_empty_content() {
        let result = get_object_data(b"", ObjectKind::Blob);
        assert_eq!(result, b"blob 0\0");
    }

    #[test]
    fn test_simple_content() {
        let result = get_object_data(b"hello", ObjectKind::Blob);
        assert_eq!(result, b"blob 5\0hello");
    }

    #[test]
    fn test_tree_object() {
        let result = get_object_data(b"abc", ObjectKind::Tree);
        assert_eq!(result, b"tree 3\0abc");
    }

    #[test]
    fn test_binary_content() {
        let expected = vec![
            b'b', b'l', b'o', b'b', b' ', b'4', 0, 0x00, 0x01, 0xFF, 0x7F,
        ];

        let result = get_object_data(&[0x00, 0x01, 0xFF, 0x7F], ObjectKind::Blob);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_content_with_null_bytes() {
        let result = get_object_data(b"a\0b\0c", ObjectKind::Blob);
        assert_eq!(result, b"blob 5\0a\0b\0c");
    }

    #[test]
    fn test_multibyte_utf8() {
        let mut expected = b"blob 15\0".to_vec();
        expected.extend_from_slice("こんにちは".as_bytes());

        let result = get_object_data("こんにちは".as_bytes(), ObjectKind::Blob);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_large_content() {
        let result = get_object_data(&vec![b'x'; 10_000], ObjectKind::Blob);

        assert!(result.starts_with(b"blob 10000\0"));
        assert_eq!(&result[11..], vec![b'x'; 10_000].as_slice());
    }

    #[test]
    fn test_header_format() {
        let result = get_object_data(b"abc", ObjectKind::Blob);

        assert_eq!(&result[..7], b"blob 3\0");
        assert_eq!(&result[7..], b"abc");
    }

    #[test]
    fn test_length_matches_content() {
        let result = get_object_data(b"abcdef", ObjectKind::Blob);

        let nul = result.iter().position(|&b| b == 0).unwrap();

        let header = std::str::from_utf8(&result[..nul]).unwrap();
        let len: usize = header.strip_prefix("blob ").unwrap().parse().unwrap();

        assert_eq!(len, b"abcdef".len());
        assert_eq!(&result[nul + 1..], b"abcdef");
    }

    #[test]
    fn test_object_kind() {
        let blob = Object::new(b"x", ObjectKind::Blob);
        let tree = Object::new(b"x", ObjectKind::Tree);

        assert!(blob.data.starts_with(b"blob "));
        assert!(tree.data.starts_with(b"tree "));
    }
}
