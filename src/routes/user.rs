use rocket::State;
use rocket::http::Status;
use rocket::serde::json::{
    Json,
    serde_json::{Value, json},
};
use rusql_alchemy::prelude::*;

use crate::{config::state::AppState, models::user::User};

#[post("/user", format = "json", data = "<user>")]
pub async fn register(user: Json<User>, state: &State<AppState>) -> Result<Value, Status> {
    let ref conn = state.conn;
    let user = user.into_inner();
    match User::get(kwargs!(email = user.email), conn).await.unwrap() {
        Some(_) => Err(Status::Conflict),
        None => {
            let new_user = user.save(conn).await.unwrap();
            Ok(json!({"user": new_user}))
        }
    }
}
