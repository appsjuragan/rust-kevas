
use std::{fs::OpenOptions, io::Write, path::Path};
use bytes::Bytes;

pub struct Wal { file: std::fs::File }

impl Wal {
    pub fn open(path: impl AsRef<Path>) -> Self {
        let f = OpenOptions::new().create(true).append(true).open(path).unwrap();
        Self { file: f }
    }
    pub fn append(&mut self, k: &Bytes, v: &Bytes) {
        self.file.write_all(k).unwrap();
        self.file.write_all(v).unwrap();
        self.file.flush().unwrap();
    }
}
