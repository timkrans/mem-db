use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MemoryNode {
    pub id: Uuid,
    pub content: String,
    pub embedding: Vec<f32>,
    pub created_at: u64,
}
