use actix_web::{web, HttpResponse, Result};
use bcrypt::{hash, verify, DEFAULT_COST};
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::models::user::{User, UserRole};
use crate::utils::jwt::{create_jwt, Claims};
use crate::config::Config;

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub name: String,
    pub role: Option<String>, // Optional role field
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub user: UserResponse,
    pub token: String,
}

#[derive(Serialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub role: UserRole,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

pub async fn register(
    pool: web::Data<PgPool>,
    user_data: web::Json<RegisterRequest>,
    config: web::Data<Config>,
) -> Result<HttpResponse> {
    // Check if user already exists
    let existing_user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE email = $1"
    )
    .bind(&user_data.email)
    .fetch_optional(pool.get_ref())
    .await;

    match existing_user {
        Ok(Some(_)) => {
            return Ok(HttpResponse::BadRequest().json(serde_json::json!({
                "error": "User with this email already exists"
            })));
        }
        Ok(None) => {},
        Err(e) => {
            eprintln!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Internal server error"
            })));
        }
    }

    // Hash password
    let hashed_password = match hash(&user_data.password, DEFAULT_COST) {
        Ok(hash) => hash,
        Err(e) => {
            eprintln!("Password hashing error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to process password"
            })));
        }
    };

    // Create user
    let user_id = Uuid::new_v4();
    let now = Utc::now();

    // Determine user role from request or default to Customer
    let user_role = match user_data.role.as_deref() {
        Some("admin") => UserRole::Admin,
        Some("customer") | None => UserRole::Customer,
        _ => UserRole::Customer, // Default to customer for invalid roles
    };

    let user = match sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (id, email, password, name, role, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING *
        "#
    )
    .bind(user_id)
    .bind(&user_data.email)
    .bind(hashed_password)
    .bind(&user_data.name)
    .bind(user_role) // Use the determined role
    .bind(now)
    .bind(now)
    .fetch_one(pool.get_ref())
    .await
    {
        Ok(user) => user,
        Err(e) => {
            eprintln!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to create user"
            })));
        }
    };

    // Generate JWT token
    let claims = Claims::new(user.id, user.email.clone(), user.role.to_string());
    let token = match create_jwt(&claims, &config.jwt_secret) {
        Ok(token) => token,
        Err(e) => {
            eprintln!("JWT generation error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to generate token"
            })));
        }
    };

    let response = AuthResponse {
        user: UserResponse {
            id: user.id,
            email: user.email,
            name: user.name,
            role: user.role,
            created_at: user.created_at,
        },
        token,
    };

    Ok(HttpResponse::Created().json(response))
}

pub async fn login(
    pool: web::Data<PgPool>,
    credentials: web::Json<LoginRequest>,
    config: web::Data<Config>,
) -> Result<HttpResponse> {
    // Find user by email
    let user = match sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE email = $1"
    )
    .bind(&credentials.email)
    .fetch_optional(pool.get_ref())
    .await
    {
        Ok(Some(user)) => user,
        Ok(None) => {
            return Ok(HttpResponse::Unauthorized().json(serde_json::json!({
                "error": "Invalid email or password"
            })));
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Internal server error"
            })));
        }
    };

    // Verify password
    let password_valid = match verify(&credentials.password, &user.password) {
        Ok(valid) => valid,
        Err(e) => {
            eprintln!("Password verification error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Authentication failed"
            })));
        }
    };

    if !password_valid {
        return Ok(HttpResponse::Unauthorized().json(serde_json::json!({
            "error": "Invalid email or password"
        })));
    }

    // Generate JWT token
    let claims = Claims::new(user.id, user.email.clone(), user.role.to_string());
    let token = match create_jwt(&claims, &config.jwt_secret) {
        Ok(token) => token,
        Err(e) => {
            eprintln!("JWT generation error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to generate token"
            })));
        }
    };

    let response = AuthResponse {
        user: UserResponse {
            id: user.id,
            email: user.email,
            name: user.name,
            role: user.role,
            created_at: user.created_at,
        },
        token,
    };

    Ok(HttpResponse::Ok().json(response))
}
