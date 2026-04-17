use actix_web::{web, HttpResponse, Responder};
use std::collections::BTreeMap;

use mem_db::SharedDB;
use mem_db::value::Value;

use mem_db::query::tokenizer::tokenize;
use mem_db::query::parser::parse;

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .route("/create_table", web::post().to(create_table))
            .route("/insert/{table}", web::post().to(insert_row))
            .route("/query/{table}", web::post().to(query_table)),
    );
}

/* ---------------- CREATE TABLE ---------------- */

#[derive(serde::Deserialize)]
pub struct CreateTableReq {
    pub name: String,
    pub columns: Vec<String>,
}

pub async fn create_table(
    db: web::Data<SharedDB>,
    req: web::Json<CreateTableReq>,
) -> impl Responder {
    let mut guard = db.write().await;
    let db = &mut *guard;

    db.create_table(&req.name, req.columns.clone());

    HttpResponse::Ok().json("table created")
}

/* ---------------- INSERT ---------------- */

#[derive(serde::Deserialize)]
pub struct InsertReq {
    pub row: BTreeMap<String, Value>,
}

pub async fn insert_row(
    db: web::Data<SharedDB>,
    path: web::Path<String>,
    req: web::Json<InsertReq>,
) -> impl Responder {
    let table = path.into_inner();

    let mut guard = db.write().await;
    let db = &mut *guard;

    db.insert(&table, req.row.clone());

    HttpResponse::Ok().json("inserted")
}

/* ---------------- QUERY ---------------- */

#[derive(serde::Deserialize)]
pub struct QueryReq {
    pub sql: String,
    pub embedding: Option<Vec<f32>>,
}

pub async fn query_table(
    db: web::Data<SharedDB>,
    path: web::Path<String>,
    req: web::Json<QueryReq>,
) -> impl Responder {
    let table = path.into_inner();

    let tokens = tokenize(&req.sql);
    let mut query = parse(tokens);
    query.table = table;

    let guard = db.read().await;
    let db = &*guard;

    let result = db.execute(query, req.embedding.clone());

    HttpResponse::Ok().json(result)
}
