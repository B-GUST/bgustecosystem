use anyhow::{Result, anyhow};
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation, Algorithm};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, ToSchema)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
    pub iat: usize,
    pub jti: String,
    pub client_id: Option<String>,
    pub project_id: Option<String>,
    pub scope: Option<Vec<String>>,
}

pub fn jwt_secret() -> String {
    std::env::var("JWT_SECRET").unwrap_or_else(|_| {
        if cfg!(debug_assertions) {
            "dev_jwt_secret_bgust_2026_min_32_chars!!".to_string()
        } else {
            panic!("JWT_SECRET must be set in production")
        }
    })
}

pub fn create_jwt(sub: &str) -> Result<String> {
    let secret = jwt_secret();
    let now = Utc::now();
    let expiration = now
        .checked_add_signed(Duration::hours(2))
        .ok_or_else(|| anyhow!("Token expiration overflow"))?
        .timestamp();

    let claims = Claims {
        sub: sub.to_string(),
        exp: expiration as usize,
        iat: now.timestamp() as usize,
        jti: Uuid::new_v4().to_string(),
        client_id: None,
        project_id: None,
        scope: None,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )?;
    Ok(token)
}

pub fn create_jwt_with_claims(
    sub: &str,
    client_id: Option<String>,
    project_id: Option<String>,
    scope: Option<Vec<String>>,
) -> Result<String> {
    let secret = jwt_secret();
    let now = Utc::now();
    let expiration = now
        .checked_add_signed(Duration::hours(2))
        .ok_or_else(|| anyhow!("Token expiration overflow"))?
        .timestamp();

    let claims = Claims {
        sub: sub.to_string(),
        exp: expiration as usize,
        iat: now.timestamp() as usize,
        jti: Uuid::new_v4().to_string(),
        client_id,
        project_id,
        scope,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )?;
    Ok(token)
}

pub fn validate_jwt(token: &str) -> Result<Claims> {
    let secret = jwt_secret();
    let key = DecodingKey::from_secret(secret.as_bytes());
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;

    let token_data = decode::<Claims>(token, &key, &validation)
        .map_err(|e| anyhow!("JWT validation failed: {}", e))?;
    Ok(token_data.claims)
}

#[derive(Debug)]
pub enum AuthError {
    MissingToken,
    InvalidToken(String),
    ExpiredToken,
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AuthError::MissingToken => (StatusCode::UNAUTHORIZED, "Missing authorization header".to_string()),
            AuthError::InvalidToken(ref e) => (StatusCode::UNAUTHORIZED, format!("Invalid token: {}", e)),
            AuthError::ExpiredToken => (StatusCode::UNAUTHORIZED, "Token expired".to_string()),
        };
        (status, axum::Json(serde_json::json!({ "error": message }))).into_response()
    }
}

pub async fn auth_middleware(
    mut req: Request<Body>,
    next: Next,
) -> Result<Response, AuthError> {
    let auth_header = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or(AuthError::MissingToken)?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| AuthError::InvalidToken("Invalid auth scheme, expected Bearer".into()))?;

    let claims = validate_jwt(token).map_err(|e| {
        let msg = e.to_string();
        if msg.contains("expired") {
            AuthError::ExpiredToken
        } else {
            AuthError::InvalidToken(msg)
        }
    })?;

    req.extensions_mut().insert(claims);
    Ok(next.run(req).await)
}


