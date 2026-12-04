use actix_web::{Responder, Result, error, post, web};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use rusql_alchemy::prelude::*;

use crate::AppState;
use crate::models::User;

fn hash_password(password: &str) -> String {
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes())
        .expect("failed to hash the password")
        .to_string()
}

#[post("/")]
pub async fn register(
    new_user: web::Json<User>,
    data: web::Data<AppState>,
) -> Result<impl Responder> {
    let ref conn = data.conn;

    if User::get(kwargs!(email = new_user.email), &conn)
        .await
        .map_err(error::ErrorInternalServerError)?
        .is_none()
    {
        let mut user = new_user.into_inner();
        user.password = hash_password(&user.password);
        user.save(conn)
            .await
            .map_err(error::ErrorInternalServerError)?;
        Ok(web::Json(user))
    } else {
        Err(error::ErrorConflict("user already exist"))
    }
}

#[derive(serde::Deserialize)]
struct Credential {
    email: String,
    password: String,
}

#[post("/auth")]
pub async fn authentication(
    cred: web::Json<Credential>,
    data: web::Data<AppState>,
) -> Result<impl Responder> {
    let ref conn = data.conn;
    if let Some(user) = User::get(kwargs!(email == cred.email), &conn)
        .await
        .map_err(error::ErrorInternalServerError)?
    {
        let parsed_hash = PasswordHash::new(&user.password).unwrap();
        if Argon2::default()
            .verify_password(cred.password.as_bytes(), &parsed_hash)
            .is_ok()
        {
            return Ok(web::Json("authenticated"));
        }
    }
    Err(error::ErrorNotFound("user not found"))
}

// #[get("/")]
// pub async fn retrieve(auth: Auth, app_state: &State<AppState>) -> Response {
//     let conn = app_state.conn.clone();
//     let id: i32 = auth.subject.parse().unwrap();
//     if let Ok(Some(user)) = UserModel::get(kwargs!(id == id), &conn).await {
//         Ok(Custom(Status::Ok, json!(user)))
//     } else {
//         Err(custom_msg(Status::NotFound, "User not found"))
//     }
// }

// #[derive(Deserialize, Clone)]
// pub struct UpdateUser {
//     pub username: Option<String>,
//     pub email: Option<String>,
//     pub password: Option<String>,
// }

// #[patch("/", format = "json", data = "<update_user>")]
// pub async fn update(
//     update_user: Json<UpdateUser>,
//     auth: Auth,
//     app_state: &State<AppState>,
// ) -> Response {
//     let conn = app_state.conn.clone();
//     let id: i32 = auth.subject.parse().unwrap();
//     if let Ok(Some(mut user)) = UserModel::get(kwargs!(id == id), &conn).await {
//         if let Some(email) = update_user.email.clone() {
//             user.email = email;
//         }
//         if let Some(username) = update_user.username.clone() {
//             user.username = username;
//         }
//         if let Some(password) = update_user.password.clone() {
//             user.password = password;
//         }
//         user.update(&conn).await.ok();
//         Ok(custom_msg(Status::Accepted, "User updated"))
//     } else {
//         Err(custom_msg(Status::NotFound, "User not found"))
//     }
// }
