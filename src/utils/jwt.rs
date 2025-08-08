use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation, TokenData};
use serde::{Deserialize, Serialize};
use chrono::{Duration, Utc};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,  // User ID
    pub email: String,
    pub role: String,
    pub exp: usize,   // Expiry time
    pub iat: usize,   // Issued at
}

impl Claims {
    pub fn new(user_id: Uuid, email: String, role: String) -> Self {
        let now = Utc::now();
        let exp = (now + Duration::hours(24)).timestamp() as usize;
        let iat = now.timestamp() as usize;

        Claims {
            sub: user_id.to_string(),
            email,
            role,
            exp,
            iat,
        }
    }
}

pub fn create_jwt(claims: &Claims, secret: &str) -> Result<String, jsonwebtoken::errors::Error> {
    let key = EncodingKey::from_secret(secret.as_ref());
    encode(&Header::default(), claims, &key)
}

pub fn verify_jwt(token: &str, secret: &str) -> Result<TokenData<Claims>, jsonwebtoken::errors::Error> {
    let key = DecodingKey::from_secret(secret.as_ref());
    decode::<Claims>(token, &key, &Validation::default())
}

pub fn extract_user_id_from_token(token: &str, secret: &str) -> Result<Uuid, Box<dyn std::error::Error>> {
    let token_data = verify_jwt(token, secret)?;
    let user_id = Uuid::parse_str(&token_data.claims.sub)?;
    Ok(user_id)
}
