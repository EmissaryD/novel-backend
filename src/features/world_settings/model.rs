use serde::Serialize;
use sqlx::FromRow;
use time::OffsetDateTime;

#[derive(Debug, Clone, FromRow)]
pub struct WorldSetting {
    pub id: i32,
    pub novel_id: i32,
    pub category: Option<String>,
    pub name: String,
    pub content: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorldSettingDto {
    pub id: i32,
    pub novel_id: i32,
    pub category: Option<String>,
    pub name: String,
    pub content: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<WorldSetting> for WorldSettingDto {
    fn from(w: WorldSetting) -> Self {
        Self {
            id: w.id,
            novel_id: w.novel_id,
            category: w.category,
            name: w.name,
            content: w.content,
            created_at: w.created_at,
            updated_at: w.updated_at,
        }
    }
}
