use actix_web::{web, middleware::from_fn};
use crate::handlers::user;
use crate::utils::middleware::jwt_middleware;

pub fn user_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/users")
            .wrap(from_fn(jwt_middleware))
            .route("/profile", web::get().to(user::get_profile))
    );
}
