use std::env;
use tracing::debug;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    Local,
    Dev,
    Prod,
}

impl Environment {
    pub fn current() -> Self {
        match env::var("APP_ENV")
            .unwrap_or_else(|_| "local".to_string())
            .as_str()
        {
            "dev" => Environment::Dev,
            "prod" => Environment::Prod,
            "deployed" => Environment::Dev, // backwards compat
            _ => Environment::Local,
        }
    }

    pub fn is_local(self) -> bool {
        self == Environment::Local
    }

    pub fn is_deployed(self) -> bool {
        self == Environment::Dev || self == Environment::Prod
    }
}

pub fn database_path() -> String {
    env::var("DATABASE_PATH").unwrap_or_else(|_| "app.db".to_string())
}

pub fn app_port() -> u16 {
    env::var("APP_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(5173)
}

pub fn is_auth_disabled() -> bool {
    env::var("AUTH_DISABLED")
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false)
}

pub fn setup_env() {
    // Always try to load .env first — APP_ENV itself might be defined there.
    // dotenvy won't override existing env vars and silently ignores missing files.
    dotenvy::dotenv().ok();

    if Environment::current().is_local() {
        debug!("Loaded .env file for local development");
    }
}
