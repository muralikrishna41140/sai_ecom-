use actix_web::{web, middleware::from_fn};
use crate::handlers::order;
use crate::utils::middleware::jwt_middleware;

pub fn order_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/orders")
            .wrap(from_fn(jwt_middleware))
            .route("", web::post().to(order::create_order))
            .route("", web::get().to(order::get_user_orders))
            .route("/{id}", web::get().to(order::get_order))
            .route("/admin/all", web::get().to(order::get_all_orders))
            .route("/admin/{id}/status", web::put().to(order::update_order_status))
    );
}
