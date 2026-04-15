use mem_db::db::MemoryDB;

fn main() {
    let mut db = MemoryDB::new("memory.bin");

    // fake embeddings for now
    db.insert("Rust ownership rules".into(), vec![0.1, 0.2, 0.3]);
    db.insert("How to cook pasta".into(), vec![0.9, 0.1, 0.2]);

    let results = db.search(&vec![0.1, 0.2, 0.25], 2);

    for r in results {
        println!("Found: {}", r.content);
    }
}
