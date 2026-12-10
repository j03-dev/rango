use rusql_alchemy::Database;

pub async fn db() -> Result<Database, rusql_alchemy::Error> {
    let database = Database::new_local("test.db").await?;
    Ok(database)
}
