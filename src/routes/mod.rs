use rocket::fairing::AdHoc;

mod auth;
mod user;

pub async fn routes() -> AdHoc {
    AdHoc::on_ignite("routes", |rocket| async {
        rocket
            .mount("/api/v1/auth", routes![auth::register, auth::login])
            .mount("/api/v1/user", routes![user::me])
    })
}
