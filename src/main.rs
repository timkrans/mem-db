use actix_web::{web, App, HttpServer};
use std::sync::Arc;
use tokio::sync::RwLock;

use mem_db::db::Database;

mod routes;

pub type SharedDB = Arc<RwLock<Database>>;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let db = Database::new();

    let shared_db: SharedDB = Arc::new(RwLock::new(db));

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(shared_db.clone()))
            .configure(routes::init)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
