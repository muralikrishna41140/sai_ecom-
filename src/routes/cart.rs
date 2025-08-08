use actix_web::{web, middleware::from_fn};
use crate::handlers::cart;
use crate::utils::middleware::jwt_middleware;

pub fn cart_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/cart")
            .wrap(from_fn(jwt_middleware))
            .route("", web::get().to(cart::get_cart))
            .route("/add", web::post().to(cart::add_to_cart))
            .route("/update/{item_id}", web::put().to(cart::update_cart_item))
            .route("/remove/{item_id}", web::delete().to(cart::remove_cart_item))
            .route("/clear", web::delete().to(cart::clear_cart))
    );
}
