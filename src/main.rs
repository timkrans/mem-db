use std::collections::HashMap;

use mem_db::db::Database;
use mem_db::value::Value;
use mem_db::query::tokenizer::tokenize;
use mem_db::query::parser::parse;

fn main() {
    let mut db = Database::new();
    db.create_table("memory", vec![
        "content".into(),
        "tag".into(),
        "embedding".into(),
    ]);

    let mut row = HashMap::new();
    row.insert("content".into(), Value::Text("Rust is powerful".into()));
    row.insert("tag".into(), Value::Text("notes".into()));
    row.insert("embedding".into(), Value::Vector(vec![0.1, 0.2, 0.3]));

    db.insert("memory", row.clone());
    
    row.insert("content".into(), Value::Text("How to cook pasta".into()));
    row.insert("tag".into(), Value::Text("question".into()));
    row.insert("embedding".into(), Value::Vector(vec![0.1, 0.2, 0.3]));

    db.insert("memory", row);



    let sql = r#"
        SELECT content FROM memory
        WHERE tag = "notes"
        ORDER BY similarity DESC
        LIMIT 5
    "#;

    let tokens = tokenize(sql);
    let query = parse(tokens);

    let results = db.execute(query, Some(vec![0.1, 0.2, 0.3]));
    println!("Query with cosine similarity");

    for r in results {
        println!("{:?}", r);
    }

    let sql = r#"
        SELECT content FROM memory
        ORDER BY similarity DESC
        LIMIT 5
    "#;

    let tokens = tokenize(sql);
    let query = parse(tokens);

    let results = db.execute(query, Some(vec![0.1, 0.2, 0.3]));
    println!("Just selecting 5 with similarity");
    for r in results {
        println!("{:?}", r);
    }

}
