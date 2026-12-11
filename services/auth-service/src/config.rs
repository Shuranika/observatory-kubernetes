#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub port: String,
    pub jwt_secret: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            database_url: std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://obs_user:obs_password@localhost:5432/auth_db".into()),
            port: std::env::var("PORT").unwrap_or_else(|_| "8001".into()),
            jwt_secret: std::env::var("JWT_SECRET")
                .unwrap_or_else(|_| "super-secret-observatory-key-2026".into()),
        }
    }
}