use std::{
    fs::{File, create_dir_all},
    io::Write,
    path::Path,
};

use anyhow::Context;
use flate2::Compression;
use sha1::{Digest, Sha1};

pub(crate) struct Object {
    data: Vec<u8>,
}

pub(crate) enum ObjectKind {
    Blob,
    Tree,
}

impl Object {
    pub(crate) fn new(content: &[u8], kind: ObjectKind) -> Self {
        let mut data = Vec::new();

        data.extend_from_slice(match kind {
            ObjectKind::Blob => b"blob",
            ObjectKind::Tree => b"tree",
        });
        data.push(b' ');
        data.extend_from_slice(content.len().to_string().as_bytes());
        data.push(0);
        data.extend_from_slice(content);

        Self { data }
    }

    pub(crate) fn get_hash(&self, write: bool) -> anyhow::Result<String> {
        let hash = hex::encode(Sha1::digest(&self.data));

        if !write {
            return Ok(hash);
        }

        let object_dir = Path::new(".git/objects").join(&hash[..2]);
        create_dir_all(&object_dir)
            .with_context(|| format!("failed to create object directory at {object_dir:?}"))?;

        let object_file_path = object_dir.join(&hash[2..]);
        let file = File::create(&object_file_path)
            .with_context(|| format!("failed to create object file at {object_file_path:?}"))?;

        let mut encoder = flate2::write::ZlibEncoder::new(file, Compression::default());
        encoder
            .write_all(&self.data)
            .with_context(|| format!("failed to write the encoded data to {object_file_path:?}"))?;

        Ok(hash)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_empty_content() {
        let result = Object::new(b"", ObjectKind::Blob).data;
        assert_eq!(result, b"blob 0\0");
    }

    #[test]
    fn test_simple_content() {
        let result = Object::new(b"hello", ObjectKind::Blob).data;
        assert_eq!(result, b"blob 5\0hello");
    }

    #[test]
    fn test_tree_object() {
        let result = Object::new(b"abc", ObjectKind::Tree).data;
        assert_eq!(result, b"tree 3\0abc");
    }

    #[test]
    fn test_binary_content() {
        let expected = vec![
            b'b', b'l', b'o', b'b', b' ', b'4', 0, 0x00, 0x01, 0xFF, 0x7F,
        ];

        let result = Object::new(&[0x00, 0x01, 0xFF, 0x7F], ObjectKind::Blob).data;
        assert_eq!(result, expected);
    }

    #[test]
    fn test_content_with_null_bytes() {
        let result = Object::new(b"a\0b\0c", ObjectKind::Blob).data;
        assert_eq!(result, b"blob 5\0a\0b\0c");
    }

    #[test]
    fn test_multibyte_utf8() {
        let mut expected = b"blob 15\0".to_vec();
        expected.extend_from_slice("こんにちは".as_bytes());

        let result = Object::new("こんにちは".as_bytes(), ObjectKind::Blob).data;
        assert_eq!(result, expected);
    }

    #[test]
    fn test_large_content() {
        let result = Object::new(&vec![b'x'; 10_000], ObjectKind::Blob).data;

        assert!(result.starts_with(b"blob 10000\0"));
        assert_eq!(&result[11..], vec![b'x'; 10_000].as_slice());
    }

    #[test]
    fn test_header_format() {
        let result = Object::new(b"abc", ObjectKind::Blob).data;

        assert_eq!(&result[..7], b"blob 3\0");
        assert_eq!(&result[7..], b"abc");
    }

    #[test]
    fn test_length_matches_content() {
        let result = Object::new(b"abcdef", ObjectKind::Blob).data;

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
