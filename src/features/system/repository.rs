use async_trait::async_trait;
use sqlx::PgPool;

use crate::common::error::AppResult;
use crate::features::system::SystemSetting;

#[async_trait]
pub trait SystemSettingRepo: Send + Sync {
    async fn get(&self, key: &str) -> AppResult<Option<SystemSetting>>;
    async fn set(&self, key: &str, value: &str) -> AppResult<SystemSetting>;
}

pub type SharedSystemSettingRepository = std::sync::Arc<dyn SystemSettingRepo>;

#[derive(Debug, Clone)]
pub struct SystemSettingRepository {
    db: PgPool,
}

impl SystemSettingRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}

#[async_trait]
impl SystemSettingRepo for SystemSettingRepository {
    async fn get(&self, key: &str) -> AppResult<Option<SystemSetting>> {
        sqlx::query_as::<_, SystemSetting>(
            r#"
            SELECT key, value, description, created_at, updated_at
            FROM system_settings
            WHERE key = $1
            "#,
        )
        .bind(key)
        .fetch_optional(&self.db)
        .await
        .map_err(Into::into)
    }

    async fn set(&self, key: &str, value: &str) -> AppResult<SystemSetting> {
        sqlx::query_as::<_, SystemSetting>(
            r#"
            INSERT INTO system_settings (key, value)
            VALUES ($1, $2)
            ON CONFLICT (key) DO UPDATE SET value = $2
            RETURNING key, value, description, created_at, updated_at
            "#,
        )
        .bind(key)
        .bind(value)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }
}
