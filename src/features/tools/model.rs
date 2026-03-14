use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::OffsetDateTime;

#[derive(Debug, Clone, FromRow)]
pub struct AiTool {
    pub id: i32,
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
    pub is_builtin: bool,
    pub is_enabled: bool,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct AiToolDto {
    pub id: i32,
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
    pub is_builtin: bool,
    pub is_enabled: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<AiTool> for AiToolDto {
    fn from(value: AiTool) -> Self {
        Self {
            id: value.id,
            name: value.name,
            description: value.description,
            parameters: value.parameters,
            is_builtin: value.is_builtin,
            is_enabled: value.is_enabled,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}
