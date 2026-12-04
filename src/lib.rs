pub mod controllers;
pub mod models;

use rusql_alchemy::{Database, db::Connection};

pub async fn database() -> Result<Database, rusql_alchemy::Error> {
    Database::new("sqlite://test.db").await
}

#[derive(Clone)]
pub struct AppState {
    pub conn: Connection,
}

impl AppState {
    pub fn new(conn: Connection) -> Self {
        Self { conn }
    }
}
