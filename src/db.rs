use uuid::Uuid;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::node::MemoryNode;
use crate::storage::Storage;
use crate::vector::cosine_similarity;

pub struct MemoryDB {
    storage: Storage,
    nodes: Vec<MemoryNode>,
}

impl MemoryDB {
    pub fn new(path: &str) -> Self {
        let storage = Storage::new(path);

        let nodes = if std::path::Path::new(path).exists() {
            storage.load_all()
        } else {
            Vec::new()
        };

        Self { storage, nodes }
    }

    pub fn insert(&mut self, content: String, embedding: Vec<f32>) {
        let node = MemoryNode {
            id: Uuid::new_v4(),
            content,
            embedding,
            created_at: now(),
        };

        self.storage.append(&node);
        self.nodes.push(node);
    }

    pub fn search(&self, query: &[f32], k: usize) -> Vec<&MemoryNode> {
        let mut scored: Vec<_> = self.nodes.iter()
            .map(|n| {
                let score = cosine_similarity(&n.embedding, query);
                (n, score)
            })
            .collect();

        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

        scored.into_iter()
            .take(k)
            .map(|(n, _)| n)
            .collect()
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}
