use rango::configure;

#[rocket::main]
async fn main() -> Result<(), rocket::Error> {
    configure().await?.launch().await?;
    Ok(())
}
