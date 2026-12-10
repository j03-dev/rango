use rusql_alchemy::db::Connection;

pub struct AppState {
    pub conn: Connection,
}

impl AppState {
    pub fn new(conn: Connection) -> Self {
        Self { conn }
    }
}
