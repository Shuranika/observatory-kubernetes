use crate::{
    models::{AuthResponse, Claims, LoginRequest, RegisterRequest, ValidateResponse},
    repository::AuthRepository,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use sha2::{Digest, Sha256};
use shared::error::AppError;

#[derive(Clone)]
pub struct AuthService {
    repo: AuthRepository,
    jwt_secret: String,
}

impl AuthService {
    pub fn new(repo: AuthRepository, jwt_secret: String) -> Self {
        Self { repo, jwt_secret }
    }

    fn hash_password(password: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(password.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    fn issue_token(&self, user_id: String, email: String, role: String) -> Result<String, AppError> {
        let exp = (Utc::now() + Duration::hours(24)).timestamp() as usize;
        let claims = Claims {
            sub: user_id,
            email,
            role,
            exp,
        };
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::Internal(e.to_string()))
    }

    pub async fn register(&self, req: RegisterRequest) -> Result<AuthResponse, AppError> {
        if !req.email.contains('@') || req.password.len() < 4 {
            return Err(AppError::BadRequest(
                "Invalid email or password too short (min 4 chars)".into(),
            ));
        }
        let role = req.role.unwrap_or_else(|| "observer".into());
        let hash = Self::hash_password(&req.password);
        let user = self.repo.create_user(&req.email, &hash, &role).await?;
        let token = self.issue_token(user.id.to_string(), user.email.clone(), user.role.clone())?;

        Ok(AuthResponse {
            user_id: user.id,
            email: user.email,
            role: user.role,
            token,
        })
    }

    pub async fn login(&self, req: LoginRequest) -> Result<AuthResponse, AppError> {
        let user = self
            .repo
            .find_by_email(&req.email)
            .await?
            .ok_or(AppError::Unauthorized)?;

        if user.password_hash != Self::hash_password(&req.password) {
            return Err(AppError::Unauthorized);
        }

        let token = self.issue_token(user.id.to_string(), user.email.clone(), user.role.clone())?;
        Ok(AuthResponse {
            user_id: user.id,
            email: user.email,
            role: user.role,
            token,
        })
    }

    pub fn validate_token(&self, auth_header: Option<&str>) -> Result<ValidateResponse, AppError> {
        let token = auth_header
            .and_then(|h| h.strip_prefix("Bearer "))
            .ok_or(AppError::Unauthorized)?;

        let decoded = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| AppError::Unauthorized)?;

        Ok(ValidateResponse {
            valid: true,
            user_id: decoded.claims.sub,
            role: decoded.claims.role,
        })
    }
}