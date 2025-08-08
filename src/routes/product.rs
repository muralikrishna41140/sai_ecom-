use actix_web::{web, middleware::from_fn};
use crate::handlers::product;
use crate::utils::middleware::jwt_middleware;

pub fn product_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/products")
            .route("", web::get().to(product::get_products))
            .route("/{id}", web::get().to(product::get_product))
            .service(
                web::scope("")
                    .wrap(from_fn(jwt_middleware))
                    .route("", web::post().to(product::create_product))
                    .route("/{id}", web::put().to(product::update_product))
                    .route("/{id}", web::delete().to(product::delete_product))
            )
    )
    .service(
        web::scope("/categories")
            .route("", web::get().to(product::get_categories))
            .service(
                web::scope("")
                    .wrap(from_fn(jwt_middleware))
                    .route("", web::post().to(product::create_category))
            )
    );
}
