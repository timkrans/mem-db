use std::collections::BTreeMap;
use serde::{Serialize, Deserialize};
use crate::value::Value;

pub type Row = BTreeMap<String, Value>;

#[derive(Serialize, Deserialize)]
pub struct Table {
    pub name: String,
    pub columns: Vec<String>,
    pub rows: Vec<Row>,
}

impl Table {
    pub fn new(name: &str, columns: Vec<String>) -> Self {
        Self {
            name: name.to_string(),
            columns,
            rows: Vec::new(),
        }
    }
}
