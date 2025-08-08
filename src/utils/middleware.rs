use actix_web::{
    dev::{ServiceRequest, ServiceResponse},
    Error, HttpMessage, web,
    middleware::Next,
};
use actix_web::body::MessageBody;
use actix_web::error::ErrorUnauthorized;
use uuid::Uuid;

use crate::utils::jwt::verify_jwt;
use crate::config::Config;

pub async fn jwt_middleware(
    req: ServiceRequest,
    next: Next<impl MessageBody>,
) -> Result<ServiceResponse<impl MessageBody>, Error> {
    // Get authorization header
    let auth_header = req.headers().get("Authorization");
    
    if let Some(auth_value) = auth_header {
        if let Ok(auth_str) = auth_value.to_str() {
            if auth_str.starts_with("Bearer ") {
                let token = &auth_str[7..];
                
                // Get config from app data
                if let Some(config) = req.app_data::<web::Data<Config>>() {
                    match verify_jwt(token, &config.jwt_secret) {
                        Ok(token_data) => {
                            // Parse user_id from claims
                            if let Ok(user_id) = Uuid::parse_str(&token_data.claims.sub) {
                                // Insert user data into request extensions
                                req.extensions_mut().insert(user_id);
                                req.extensions_mut().insert(token_data.claims.role.clone());
                                
                                // Continue to next middleware/handler
                                return next.call(req).await;
                            }
                        }
                        Err(_) => {
                            return Err(ErrorUnauthorized("Invalid token"));
                        }
                    }
                }
            }
        }
    }
    
    Err(ErrorUnauthorized("Authorization token required"))
}
