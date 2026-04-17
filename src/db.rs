use std::collections::HashMap;

use crate::storage::Storage;
use crate::table::{Table, Row};
use crate::query::parser::SqlQuery;
use crate::value::Value;
use crate::vector::cosine_similarity;

pub struct Database {
    pub tables: HashMap<String, Table>,
    pub storage: HashMap<String, Storage>,
}

impl Database {
    pub fn new() -> Self {
        Self {
            tables: HashMap::new(),
            storage: HashMap::new(),
        }
    }

    pub fn create_table(&mut self, name: &str, columns: Vec<String>) {
        let storage = Storage::new(&format!("{}.db", name));
        let rows = storage.load_all();

        let table = Table {
            name: name.to_string(),
            columns,
            rows,
        };

        self.tables.insert(name.to_string(), table);
        self.storage.insert(name.to_string(), storage);
    }

    pub fn insert(&mut self, table: &str, row: Row) {
        let Some(t) = self.tables.get_mut(table) else {
            return;
        };

        if !t.rows.contains(&row) {
            t.rows.push(row.clone());

            if let Some(storage) = self.storage.get(table) {
                storage.append(&row);
            }
        }
    }

    pub fn execute(
        &self,
        query: SqlQuery,
        embedding: Option<Vec<f32>>,
    ) -> Vec<Row> {
        let table = self.tables.get(&query.table).unwrap();

        let mut rows = table.rows.clone();

        if let Some((col, val)) = &query.where_clause {
            rows = rows
                .into_iter()
                .filter(|r| r.get(col) == Some(val))
                .collect();
        }

        if let Some(col) = &query.order_by {
            if col == "similarity" {
                if let Some(embed) = &embedding {
                    rows.sort_by(|a, b| {
                        let sa = match a.get("embedding") {
                            Some(Value::Vector(v)) => cosine_similarity(v, embed),
                            _ => 0.0,
                        };

                        let sb = match b.get("embedding") {
                            Some(Value::Vector(v)) => cosine_similarity(v, embed),
                            _ => 0.0,
                        };

                        sb.partial_cmp(&sa).unwrap()
                    });
                }
            }
        }

        rows.truncate(query.limit);
        rows
    }
}
