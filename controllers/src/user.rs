use crate::{custom_response::Response, AppState};

use super::custom_response::custom_msg;

use argon2::{
    password_hash::phc::PasswordHash,
    password_hash::{PasswordHasher, PasswordVerifier},
    Argon2,
};
use models::Token;
use models::User_ as UserModel;

use rocket::{
    http::Status,
    response::status::Custom,
    serde::json::{json, Json},
    State,
};
use rocket_security::{generate_jwt, Auth, Claims};
use rusql_alchemy::prelude::*;
use serde::Deserialize;

const ONE_WEEK: usize = 24 * 7;

fn hash_password(password: &str) -> String {
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes())
        .expect("failed to hash the password")
        .to_string()
}

#[post("/", format = "json", data = "<new_user>")]
pub async fn register(new_user: Json<UserModel>, app_state: &State<AppState>) -> Response {
    let ref conn = app_state.conn;
    match UserModel::get(kwargs!(email = new_user.email), &conn)
        .await
        .map_err(|err| custom_msg(Status::InternalServerError, err.to_string()))?
    {
        Some(_) => Err(custom_msg(
            Status::BadRequest,
            "User is already exist or password is not match",
        )),
        None => {
            let mut user = new_user;
            user.password = hash_password(&user.password);

            if user.save(conn).await.is_ok() {
                Ok(custom_msg(Status::Created, "User created successfully"))
            } else {
                Err(custom_msg(
                    Status::InternalServerError,
                    "Failed to create new user",
                ))
            }
        }
    }
}

#[derive(Deserialize)]
pub struct Credential {
    pub email: String,
    pub password: String,
}

#[post("/auth", format = "json", data = "<cred>")]
pub async fn authentication(cred: Json<Credential>, app_state: &State<AppState>) -> Response {
    let conn = app_state.conn.clone();
    if let Ok(Some(user)) = UserModel::get(kwargs!(email == cred.email), &conn).await {
        let parsed_hash = PasswordHash::new(&user.password).unwrap();
        if Argon2::default()
            .verify_password(cred.password.as_bytes(), &parsed_hash)
            .is_ok()
        {
            let claims = Claims {
                sub: user.id.unwrap().to_string(),
                exp: ONE_WEEK,
                ..Default::default()
            };
            let token = generate_jwt(claims).unwrap();
            if let Ok(None) = Token::get(kwargs!(owner == user.id), &conn).await {
                Token::create(kwargs!(token = token), &conn).await.ok();
            }
            return Ok(Custom(Status::Ok, json!({"user": user, "token": token})));
        }
    }
    Err(custom_msg(
        Status::Unauthorized,
        "email or password is invalid",
    ))
}

#[get("/")]
pub async fn retrieve(auth: Auth, app_state: &State<AppState>) -> Response {
    let conn = app_state.conn.clone();
    let id: i32 = auth.subject.parse().unwrap();
    if let Ok(Some(user)) = UserModel::get(kwargs!(id == id), &conn).await {
        Ok(Custom(Status::Ok, json!(user)))
    } else {
        Err(custom_msg(Status::NotFound, "User not found"))
    }
}

#[derive(Deserialize, Clone)]
pub struct UpdateUser {
    pub username: Option<String>,
    pub email: Option<String>,
    pub password: Option<String>,
}

#[patch("/", format = "json", data = "<update_user>")]
pub async fn update(
    update_user: Json<UpdateUser>,
    auth: Auth,
    app_state: &State<AppState>,
) -> Response {
    let conn = app_state.conn.clone();
    let id: i32 = auth.subject.parse().unwrap();
    if let Ok(Some(mut user)) = UserModel::get(kwargs!(id == id), &conn).await {
        if let Some(email) = update_user.email.clone() {
            user.email = email;
        }
        if let Some(username) = update_user.username.clone() {
            user.username = username;
        }
        if let Some(password) = update_user.password.clone() {
            user.password = password;
        }
        user.update(&conn).await.ok();
        Ok(custom_msg(Status::Accepted, "User updated"))
    } else {
        Err(custom_msg(Status::NotFound, "User not found"))
    }
}
