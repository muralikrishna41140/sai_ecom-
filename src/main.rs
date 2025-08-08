mod config;
mod db;
mod models;
mod handlers;
mod routes;
mod utils;

use actix_web::{web, App, HttpServer, HttpResponse, middleware::Logger};
use actix_cors::Cors;

use config::Config;
use db::{create_connection_pool, run_migrations};
use routes::{
    user::user_routes,
    auth::auth_routes,
    product::product_routes,
    cart::cart_routes,
    order::order_routes,
};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    // Load configuration
    let config = Config::new().expect("Failed to load configuration");
    
    println!("Starting eCommerce backend server...");
    
    // Create database connection pool
    let pool = create_connection_pool(&config)
        .await
        .expect("Failed to create database connection pool");

    // Run database migrations
    run_migrations(&pool)
        .await
        .expect("Failed to run database migrations");

    let bind_address = format!("{}:{}", config.host, config.port);
    println!("Server starting on: http://{}", bind_address);

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(config.clone()))
            .wrap(cors)
            .wrap(Logger::default())
            .route("/health", web::get().to(|| async { HttpResponse::Ok().json(serde_json::json!({"status": "ok"})) }))
            .service(
                web::scope("/api/v1")
                    .configure(auth_routes)
                    .configure(user_routes)
                    .configure(product_routes)
                    .configure(cart_routes)
                    .configure(order_routes)
            )
    })
    .bind(&bind_address)?
    .run()
    .await
}
