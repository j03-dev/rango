use std::time::Duration;

use rocket::State;
use rocket::serde::json::{
    Json,
    serde_json::{Value, json},
};
use rocket_security::Claims;
use rusql_alchemy::prelude::*;

use crate::error::ApiError;
use crate::{config::state::AppState, models::user::User};

#[post("/register", format = "json", data = "<user>")]
pub async fn register(user: Json<User>, state: &State<AppState>) -> Result<Value, ApiError> {
    let conn = &state.conn;
    let user = user.into_inner();

    if User::get(kwargs!(email = user.email.clone()), conn)
        .await?
        .is_some()
    {
        return Err(ApiError::Conflict(
            "A user with this email already exists".to_owned(),
        ));
    }

    if User::get(kwargs!(name = user.name.clone()), conn)
        .await?
        .is_some()
    {
        return Err(ApiError::Conflict(
            "A user with this name already exists".to_owned(),
        ));
    }

    let new_user = user.save(conn).await?;
    Ok(json!({ "user": new_user }))
}

#[derive(serde::Deserialize)]
pub struct Cred {
    pub email: String,
    pub password: String,
}

#[post("/login", format = "json", data = "<cred>")]
pub async fn login(cred: Json<Cred>, state: &State<AppState>) -> Result<Value, ApiError> {
    let conn = &state.conn;
    let cred = cred.into_inner();

    let Some(user) = User::get(kwargs!(email = cred.email), conn).await? else {
        return Err(ApiError::InvalidCredentials);
    };

    if user.password != cred.password {
        return Err(ApiError::InvalidCredentials);
    }

    let user_id = user.id.ok_or(ApiError::MissingUserId)?;
    let claims = Claims::new(user_id.to_string(), Duration::from_secs(3600))?;
    let token = rocket_security::generate_jwt(&claims)?;

    Ok(json!({ "token": token }))
}
