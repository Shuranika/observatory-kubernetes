#[derive(Clone)]
pub struct Config {
    pub mongo_uri: String,
    pub mongo_db_name: String,
    pub rabbitmq_url: String,
    pub port: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            mongo_uri: std::env::var("MONGO_URI")
                .unwrap_or_else(|_| "mongodb://localhost:27017".into()),
            mongo_db_name: std::env::var("MONGO_DB_NAME")
                .unwrap_or_else(|_| "notifications_db".into()),
            rabbitmq_url: std::env::var("RABBITMQ_URL")
                .unwrap_or_else(|_| "amqp://obs_user:obs_password@localhost:5672/%2f".into()),
            port: std::env::var("PORT").unwrap_or_else(|_| "8006".into()),
        }
    }
}