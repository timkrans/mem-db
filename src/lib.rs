use std::sync::Arc;
use tokio::sync::RwLock;

pub mod db;
pub mod table;
pub mod value;
pub mod vector;
pub mod query;
pub mod storage;

pub type SharedDB = Arc<RwLock<db::Database>>;
