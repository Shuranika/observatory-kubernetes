#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub port: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            database_url: std::env::var("DATABASE_URL").unwrap_or_else(|_| {
                "postgres://obs_user:obs_password@localhost:5432/telescopes_db".into()
            }),
            port: std::env::var("PORT").unwrap_or_else(|_| "8002".into()),
        }
    }
}