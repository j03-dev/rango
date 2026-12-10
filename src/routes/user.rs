use crate::{config::state::AppState, models::user::User};
use rocket::State;
use rocket::http::Status;
use rocket::serde::json::serde_json::{Value, json};
use rocket_security::Auth;
use rusql_alchemy::prelude::*;

#[get("/")]
pub async fn me(auth: Auth, state: &State<AppState>) -> Result<Value, Status> {
    let ref conn = state.conn;
    let user_id = auth.subject.parse::<i32>().unwrap();
    match User::get(kwargs!(id = user_id), conn).await.unwrap() {
        Some(user) => Ok(json!({"user": user})),
        None => Err(Status::NotFound),
    }
}
