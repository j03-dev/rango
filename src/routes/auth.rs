use crate::{config::state::AppState, models::user::User};
use rocket::State;
use rocket::http::Status;
use rocket::serde::json::{
    Json,
    serde_json::{Value, json},
};
use rocket_security::Claims;
use rusql_alchemy::prelude::*;

#[post("/register", format = "json", data = "<user>")]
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

#[derive(serde::Deserialize)]
pub struct Cred {
    pub email: String,
    pub password: String,
}

#[post("/login", format = "json", data = "<cred>")]
pub async fn login(cred: Json<Cred>, state: &State<AppState>) -> Result<Value, Status> {
    let ref conn = state.conn;
    let cred = cred.into_inner();
    if let Some(user) = User::get(kwargs!(email = cred.email), conn).await.unwrap()
        && user.password == cred.password
    {
        let claims = Claims {
            sub: user.id.unwrap().to_string(),
            exp: 3600,
            ..Default::default()
        };
        let token = rocket_security::generate_jwt(claims).unwrap();
        Ok(json!({"token": token}))
    } else {
        Err(Status::Unauthorized)
    }
}
