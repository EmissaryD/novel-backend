use std::fmt;

use crate::common::error::{AppError, AppResult};

#[derive(Clone)]
pub struct AppConfig {
    pub app_name: String,
    pub app_env: String,
    pub log_level: String,
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub auth: AuthConfig,
    pub cors: CorsConfig,
    pub ai: AiConfig,
}

impl fmt::Debug for AppConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppConfig")
            .field("app_name", &self.app_name)
            .field("app_env", &self.app_env)
            .field("log_level", &self.log_level)
            .field("server", &self.server)
            .field("database", &self.database)
            .field("redis", &self.redis)
            .field("auth", &self.auth)
            .field("cors", &self.cors)
            .field("ai", &self.ai)
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Clone)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
}

impl fmt::Debug for DatabaseConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DatabaseConfig")
            .field("url", &"[REDACTED]")
            .field("max_connections", &self.max_connections)
            .finish()
    }
}

#[derive(Clone)]
pub struct RedisConfig {
    pub url: String,
    pub pool_size: usize,
}

impl fmt::Debug for RedisConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RedisConfig")
            .field("url", &"[REDACTED]")
            .field("pool_size", &self.pool_size)
            .finish()
    }
}

#[derive(Clone)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_issuer: String,
    pub jwt_audience: String,
    pub access_ttl_secs: i64,
    pub session_ttl_secs: i64,
    pub session_cookie_name: String,
    pub session_cookie_secure: bool,
    pub session_cookie_domain: Option<String>,
}

impl fmt::Debug for AuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthConfig")
            .field("jwt_secret", &"[REDACTED]")
            .field("jwt_issuer", &self.jwt_issuer)
            .field("jwt_audience", &self.jwt_audience)
            .field("access_ttl_secs", &self.access_ttl_secs)
            .field("session_ttl_secs", &self.session_ttl_secs)
            .field("session_cookie_name", &self.session_cookie_name)
            .field("session_cookie_secure", &self.session_cookie_secure)
            .field("session_cookie_domain", &self.session_cookie_domain)
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct CorsConfig {
    pub allow_origins: Vec<String>,
    pub allow_headers: Vec<String>,
}

#[derive(Clone)]
pub struct AiConfig {
    pub api_key: String,
    pub base_url: String,
    pub model: String,
}

impl fmt::Debug for AiConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AiConfig")
            .field("api_key", &"[REDACTED]")
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .finish()
    }
}

impl AppConfig {
    pub fn from_env() -> AppResult<Self> {
        dotenvy::dotenv().ok();

        let app_env = env_or("APP_ENV", "local");
        let is_prod =
            app_env.eq_ignore_ascii_case("prod") || app_env.eq_ignore_ascii_case("production");

        let app_secret = if is_prod {
            env_required("APP_SECRET")?
        } else {
            env_or("APP_SECRET", "change-me-in-production")
        };
        let jwt_secret = env_optional("JWT_SECRET").unwrap_or_else(|| app_secret.clone());

        Ok(Self {
            app_name: env_or("APP_NAME", "novel"),
            app_env,
            log_level: env_or("APP_LOG_LEVEL", "info"),
            server: ServerConfig {
                host: env_or("APP_HOST", "0.0.0.0"),
                port: env_parse_or("APP_PORT", 3000_u16)?,
            },
            database: DatabaseConfig {
                url: env_required("DATABASE_URL")?,
                max_connections: env_parse_or("DATABASE_MAX_CONNECTIONS", 10_u32)?,
            },
            redis: RedisConfig {
                url: env_or("REDIS_URL", "redis://127.0.0.1:6379/0"),
                pool_size: env_parse_or("REDIS_POOL_SIZE", 6_usize)?,
            },
            auth: AuthConfig {
                jwt_secret,
                jwt_issuer: env_or("JWT_ISSUER", "novel"),
                jwt_audience: env_or("JWT_AUDIENCE", "novel-client"),
                access_ttl_secs: env_parse_or("JWT_ACCESS_TTL_SECS", 15 * 60_i64)?,
                session_ttl_secs: env_parse_or("SESSION_TTL_SECS", 7 * 24 * 60 * 60_i64)?,
                session_cookie_name: env_or("SESSION_COOKIE_NAME", "axum.sid"),
                session_cookie_secure: env_bool_or("SESSION_COOKIE_SECURE", false),
                session_cookie_domain: env_optional("SESSION_COOKIE_DOMAIN"),
            },
            cors: CorsConfig {
                allow_origins: env_list_or(
                    "APP_ALLOW_ORIGINS",
                    vec!["http://localhost:3000".to_string()],
                ),
                allow_headers: env_list_or(
                    "APP_ALLOW_HEADERS",
                    vec!["content-type".to_string(), "authorization".to_string()],
                ),
            },
            ai: AiConfig {
                api_key: env_required("OPENAI_API_KEY")?,
                base_url: env_or("OPENAI_BASE_URL", "https://api.openai.com/v1"),
                model: env_or("OPENAI_MODEL", "gpt-4o"),
            },
        })
    }

    pub fn bind_address(&self) -> String {
        format!("{}:{}", self.server.host, self.server.port)
    }

    pub fn is_production(&self) -> bool {
        self.app_env.eq_ignore_ascii_case("prod") || self.app_env.eq_ignore_ascii_case("production")
    }
}

fn env_required(key: &str) -> AppResult<String> {
    env_optional(key).ok_or_else(|| AppError::bad_request(format!("缺少环境变量 {key}")))
}

fn env_optional(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .filter(|value| !value.trim().is_empty())
}

fn env_or(key: &str, default: &str) -> String {
    env_optional(key).unwrap_or_else(|| default.to_string())
}

fn env_parse_or<T>(key: &str, default: T) -> AppResult<T>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    match env_optional(key) {
        Some(value) => value
            .parse::<T>()
            .map_err(|err| AppError::bad_request(format!("环境变量 {key} 解析失败: {err}"))),
        None => Ok(default),
    }
}

fn env_bool_or(key: &str, default: bool) -> bool {
    env_optional(key)
        .map(|value| {
            matches!(
                value.to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            )
        })
        .unwrap_or(default)
}

fn env_list_or(key: &str, default: Vec<String>) -> Vec<String> {
    env_optional(key)
        .map(|value| {
            value
                .split('|')
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        })
        .filter(|items| !items.is_empty())
        .unwrap_or(default)
}
