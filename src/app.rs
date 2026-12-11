use std::io;

use rocket::{Build, Error, Rocket, error};

use crate::config::state::AppState;
use crate::config::{database, env};
use crate::routes;

pub async fn configure() -> Result<Rocket<Build>, Error> {
    env::setup();
    let database = database::db()
        .await
        .map_err(|err| Error::from(error::ErrorKind::Io(io::Error::other(err))))?;

    let build = rocket::build()
        .manage(AppState::new(database.conn))
        .attach(routes::routes().await);
    Ok(build)
}
