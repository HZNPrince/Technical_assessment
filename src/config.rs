use anyhow::{Context, Result};

#[derive(Clone, Debug)]
pub struct Config {
    pub app_host: String,
    pub app_port: u16,
    pub database_url: String,
    pub redis_url: String,
    pub jwt_secret: String,
    pub jwt_expires_seconds: i64,
    pub two_fa_code_ttl_seconds: i64,
    pub seed_admin_email: String,
    pub seed_admin_password: String,
    pub seed_admin_full_name: String,
    pub seed_staff_email: String,
    pub seed_staff_password: String,
    pub seed_staff_full_name: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Ok(Self {
            app_host: env_or("APP_HOST", "127.0.0.1"),
            app_port: env_or("APP_PORT", "3000").parse().context("APP_PORT must be a u16")?,
            database_url: env_required("DATABASE_URL")?,
            redis_url: env_required("REDIS_URL")?,
            jwt_secret: env_required("JWT_SECRET")?,
            jwt_expires_seconds: env_or("JWT_EXPIRES_SECONDS", "3600")
                .parse()
                .context("JWT_EXPIRES_SECONDS must be an integer")?,
            two_fa_code_ttl_seconds: env_or("TWO_FA_CODE_TTL_SECONDS", "300")
                .parse()
                .context("TWO_FA_CODE_TTL_SECONDS must be an integer")?,
            seed_admin_email: env_or("SEED_ADMIN_EMAIL", "admin@example.com"),
            seed_admin_password: env_or("SEED_ADMIN_PASSWORD", "password123"),
            seed_admin_full_name: env_or("SEED_ADMIN_FULL_NAME", "Admin"),
            seed_staff_email: env_or("SEED_STAFF_EMAIL", "jamesbond@example.com"),
            seed_staff_password: env_or("SEED_STAFF_PASSWORD", "password123"),
            seed_staff_full_name: env_or("SEED_STAFF_FULL_NAME", "James Bond"),
        })
    }
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn env_required(key: &str) -> Result<String> {
    std::env::var(key).with_context(|| format!("{key} is required"))
}
