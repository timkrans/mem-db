use std::fs::{OpenOptions};
use std::io::{Write, Read};
use crate::node::MemoryNode;

pub struct Storage {
    path: String,
}

impl Storage {
    pub fn new(path: &str) -> Self {
        Self { path: path.to_string() }
    }

    pub fn append(&self, node: &MemoryNode) {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .unwrap();

        let bytes = bincode::serialize(node).unwrap();
        let len = bytes.len() as u64;

        file.write_all(&len.to_le_bytes()).unwrap();
        file.write_all(&bytes).unwrap();
    }

    pub fn load_all(&self) -> Vec<MemoryNode> {
        let mut file = OpenOptions::new()
            .read(true)
            .open(&self.path)
            .unwrap();

        let mut nodes = Vec::new();

        loop {
            let mut len_buf = [0u8; 8];
            if file.read_exact(&mut len_buf).is_err() {
                break;
            }

            let len = u64::from_le_bytes(len_buf);
            let mut data = vec![0u8; len as usize];

            file.read_exact(&mut data).unwrap();

            let node: MemoryNode = bincode::deserialize(&data).unwrap();
            nodes.push(node);
        }

        nodes
    }
}
