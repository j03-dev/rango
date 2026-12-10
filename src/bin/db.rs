use rango::config::database;
#[allow(unused_imports)]
use rango::models::*;

#[tokio::main]
async fn main() -> Result<(), rusql_alchemy::Error> {
    let database = database::db().await?;
    rusql_alchemy_migration::cli(&database, "migrations", std::env::args().skip(1)).await?;
    Ok(())
}
