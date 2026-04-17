use std::fs::OpenOptions;
use std::io::{Read, Write};
use crate::table::Row;

pub struct Storage {
    path: String,
}

impl Storage {
    pub fn new(path: &str) -> Self {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();

        Self {
            path: path.to_string(),
        }
    }

    pub fn append(&self, row: &Row) {
        let mut file = OpenOptions::new()
            .append(true)
            .open(&self.path)
            .unwrap();

        let bytes = bincode::serialize(row).unwrap();
        let len = bytes.len() as u64;

        file.write_all(&len.to_le_bytes()).unwrap();
        file.write_all(&bytes).unwrap();
    }

    pub fn load_all(&self) -> Vec<Row> {
        let mut file = match OpenOptions::new()
            .read(true)
            .open(&self.path)
        {
            Ok(f) => f,
            Err(_) => return Vec::new(),
        };

        let mut rows = Vec::new();

        loop {
            let mut len_buf = [0u8; 8];

            if file.read_exact(&mut len_buf).is_err() {
                break;
            }

            let len = u64::from_le_bytes(len_buf);
            let mut data = vec![0u8; len as usize];

            if file.read_exact(&mut data).is_err() {
                break;
            }

            if let Ok(row) = bincode::deserialize::<Row>(&data) {
                rows.push(row);
            }
        }

        rows
    }
}
