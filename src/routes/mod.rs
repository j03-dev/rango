use rocket::fairing::AdHoc;
use rocket::serde::json::{Json, Value};

use crate::error::error_body;

mod auth;
mod user;

// Error catchers keep framework-generated responses (missing routes, malformed
// JSON, failed request guards, ...) in the same JSON shape as `ApiError`.

#[catch(400)]
fn bad_request() -> Json<Value> {
    Json(error_body("bad_request", "Bad request"))
}

#[catch(401)]
fn unauthorized() -> Json<Value> {
    Json(error_body("unauthorized", "Authentication required"))
}

#[catch(404)]
fn not_found() -> Json<Value> {
    Json(error_body("not_found", "Resource not found"))
}

#[catch(422)]
fn unprocessable_entity() -> Json<Value> {
    Json(error_body(
        "unprocessable_entity",
        "The request body is invalid",
    ))
}

#[catch(500)]
fn internal_server_error() -> Json<Value> {
    Json(error_body("internal_error", "Internal server error"))
}

pub async fn routes() -> AdHoc {
    AdHoc::on_ignite("routes", |rocket| async {
        rocket
            .register(
                "/",
                catchers![
                    bad_request,
                    unauthorized,
                    not_found,
                    unprocessable_entity,
                    internal_server_error
                ],
            )
            .mount("/api/v1/auth", routes![auth::register, auth::login])
            .mount("/api/v1/user", routes![user::me])
    })
}
