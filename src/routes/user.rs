use rocket::State;
use rocket::serde::json::serde_json::{Value, json};
use rocket_security::Auth;
use rusql_alchemy::prelude::*;

use crate::error::ApiError;
use crate::{config::state::AppState, models::user::User};

#[get("/")]
pub async fn me(auth: Auth, state: &State<AppState>) -> Result<Value, ApiError> {
    let conn = &state.conn;
    let user_id = auth
        .subject
        .parse::<i32>()
        .map_err(|_| ApiError::Unauthorized)?;

    let user = User::get(kwargs!(id = user_id), conn)
        .await?
        .ok_or_else(|| ApiError::NotFound("User not found".to_owned()))?;

    Ok(json!({ "user": user }))
}
