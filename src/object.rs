use std::{
    fs::{File, create_dir},
    io::Write,
    path::Path,
};

use anyhow::Context;
use flate2::Compression;
use sha1::{Digest, Sha1};

pub(crate) struct Object {
    data: Vec<u8>,
}

impl Object {
    pub(crate) fn new(content: &[u8]) -> Self {
        let mut data = Vec::new();

        data.extend_from_slice(b"blob ");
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
        create_dir(&object_dir)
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

    fn get_content_object(content: &[u8]) -> Vec<u8> {
        Object::new(content).data
    }

    #[test]
    fn test_empty_content() {
        assert_eq!(get_content_object(b""), b"blob 0\0".to_vec());
    }

    #[test]
    fn test_simple_content() {
        assert_eq!(get_content_object(b"hello"), b"blob 5\0hello".to_vec());
    }

    #[test]
    fn test_binary_content() {
        let expected = vec![
            b'b', b'l', b'o', b'b', b' ', b'4', 0, 0x00, 0x01, 0xFF, 0x7F,
        ];

        assert_eq!(get_content_object(&[0x00, 0x01, 0xFF, 0x7F]), expected);
    }

    #[test]
    fn test_content_with_null_bytes() {
        assert_eq!(get_content_object(b"a\0b\0c"), b"blob 5\0a\0b\0c".to_vec());
    }

    #[test]
    fn test_multibyte_utf8() {
        let mut expected = b"blob 15\0".to_vec();
        expected.extend_from_slice("こんにちは".as_bytes());

        assert_eq!(get_content_object("こんにちは".as_bytes()), expected);
    }

    #[test]
    fn test_large_content() {
        let result = get_content_object(&vec![b'x'; 10_000]);

        assert!(result.starts_with(b"blob 10000\0"));
        assert_eq!(&result[11..], vec![b'x'; 10_000].as_slice());
    }

    #[test]
    fn test_header_format() {
        let result = get_content_object(b"abc");

        assert_eq!(&result[..7], b"blob 3\0");
        assert_eq!(&result[7..], b"abc");
    }

    #[test]
    fn test_length_matches_content() {
        let result = get_content_object(b"abcdef");

        let nul = result.iter().position(|&b| b == 0).unwrap();

        let header = std::str::from_utf8(&result[..nul]).unwrap();
        let len: usize = header.strip_prefix("blob ").unwrap().parse().unwrap();

        assert_eq!(len, b"abcdef".len());
        assert_eq!(&result[nul + 1..], b"abcdef");
    }
}
