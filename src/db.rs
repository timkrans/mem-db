use std::collections::HashMap;

use crate::table::{Table, Row};
use crate::value::Value;
use crate::vector::cosine_similarity;
use crate::query::parser::SqlQuery;

pub struct Database {
    pub tables: HashMap<String, Table>,
}

impl Database {
    pub fn new() -> Self {
        Self {
            tables: HashMap::new(),
        }
    }

    pub fn create_table(&mut self, name: &str, columns: Vec<String>) {
        self.tables.insert(name.to_string(), Table::new(name, columns));
    }

    pub fn insert(&mut self, table: &str, row: Row) {
        if let Some(t) = self.tables.get_mut(table) {
            t.insert(row);
        }
    }

    pub fn execute(
        &self,
        query: SqlQuery,
        embedding: Option<Vec<f32>>,
    ) -> Vec<&Row> {
        let table = self.tables.get(&query.table).unwrap();

        let mut rows: Vec<&Row> = table.rows.iter().collect();

        // WHERE
        if let Some((col, val)) = &query.where_clause {
            rows = rows.into_iter()
                .filter(|r| r.get(col) == Some(val))
                .collect();
        }

        // ORDER BY
        if let Some(col) = &query.order_by {
            if col == "similarity" {
                if let Some(embed) = &embedding {
                    rows.sort_by(|a, b| {
                        let va = match a.get("embedding") {
                            Some(Value::Vector(v)) => v,
                            _ => return std::cmp::Ordering::Equal,
                        };

                        let vb = match b.get("embedding") {
                            Some(Value::Vector(v)) => v,
                            _ => return std::cmp::Ordering::Equal,
                        };

                        let sa = cosine_similarity(va, embed);
                        let sb = cosine_similarity(vb, embed);

                        sb.partial_cmp(&sa).unwrap()
                    });
                }
            } else {
                rows.sort_by(|a, b| {
                    let va = a.get(col);
                    let vb = b.get(col);
                    format!("{:?}", vb).cmp(&format!("{:?}", va))
                });
            }
        }

        rows.truncate(query.limit);
        rows
    }
}
