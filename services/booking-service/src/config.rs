#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub port: String,
    pub rabbitmq_url: String,
    pub auth_service_url: String,
    pub telescope_service_url: String,
    pub celestial_service_url: String,
    pub weather_service_url: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            database_url: std::env::var("DATABASE_URL").unwrap_or_else(|_| {
                "postgres://obs_user:obs_password@localhost:5432/bookings_db".into()
            }),
            port: std::env::var("PORT").unwrap_or_else(|_| "8005".into()),
            rabbitmq_url: std::env::var("RABBITMQ_URL")
                .unwrap_or_else(|_| "amqp://obs_user:obs_password@localhost:5672/%2f".into()),
            auth_service_url: std::env::var("AUTH_SERVICE_URL")
                .unwrap_or_else(|_| "http://localhost:8001".into()),
            telescope_service_url: std::env::var("TELESCOPE_SERVICE_URL")
                .unwrap_or_else(|_| "http://localhost:8002".into()),
            celestial_service_url: std::env::var("CELESTIAL_SERVICE_URL")
                .unwrap_or_else(|_| "http://localhost:8003".into()),
            weather_service_url: std::env::var("WEATHER_SERVICE_URL")
                .unwrap_or_else(|_| "http://localhost:8004".into()),
        }
    }
}