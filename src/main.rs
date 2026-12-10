#[macro_use]
extern crate rocket;

use rango::configure;

#[main]
async fn main() -> Result<(), rocket::Error> {
    configure().await?.launch().await?;
    Ok(())
}
