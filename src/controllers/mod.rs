mod users;

use actix_web::web;

pub fn controller(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/user")
            .service(users::register)
            .service(users::authentication), // .service(user::update),
    );
}
