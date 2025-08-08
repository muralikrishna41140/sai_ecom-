use dotenvy::dotenv;
use std::env;

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub secret_key: String,
    pub jwt_secret: String,
    pub host: String,
    pub port: u16,
}

impl Config {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        dotenv().ok();

        let database_url = env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set in .env file");
        
        let secret_key = env::var("SECRET_KEY")
            .expect("SECRET_KEY must be set in .env file");
        
        let jwt_secret = env::var("JWT_SECRET")
            .unwrap_or_else(|_| secret_key.clone());
        
        let host = env::var("HOST")
            .unwrap_or_else(|_| "127.0.0.1".to_string());
        
        let port = env::var("PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse::<u16>()
            .expect("PORT must be a valid number");

        Ok(Config {
            database_url,
            secret_key,
            jwt_secret,
            host,
            port,
        })
    }
}
