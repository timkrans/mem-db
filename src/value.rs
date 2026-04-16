use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f32),
    Text(String),
    Bool(bool),
    Vector(Vec<f32>),
    Null,
}
