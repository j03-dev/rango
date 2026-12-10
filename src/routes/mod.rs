use rocket::fairing::AdHoc;

mod user;

pub async fn routes() -> AdHoc {
    AdHoc::on_ignite("routes", |rocket| async {
        rocket.mount("/api", routes![user::register])
    })
}
