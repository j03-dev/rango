use std::io;

use actix_web::{App, HttpServer, web};
use rango::{AppState, controllers, database};

#[actix_web::main]
async fn main() -> io::Result<()> {
    let database = database().await.map_err(io::Error::other)?;
    let app_state = AppState::new(database.conn);
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(app_state.clone()))
            .configure(controllers::controller)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
