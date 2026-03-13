use serde::Serialize;
use sqlx::FromRow;
use time::OffsetDateTime;

#[derive(Debug, Clone, FromRow)]
pub struct Force {
    pub id: i32,
    pub novel_id: i32,
    pub name: String,
    pub description: Option<String>,
    pub ideology: Option<String>,
    pub attitude: Option<String>,
    pub position: Option<String>,
    pub leader_character_id: Option<i32>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct ForceDto {
    pub id: i32,
    pub novel_id: i32,
    pub name: String,
    pub description: Option<String>,
    pub ideology: Option<String>,
    pub attitude: Option<String>,
    pub position: Option<String>,
    pub leader_character_id: Option<i32>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<Force> for ForceDto {
    fn from(f: Force) -> Self {
        Self {
            id: f.id,
            novel_id: f.novel_id,
            name: f.name,
            description: f.description,
            ideology: f.ideology,
            attitude: f.attitude,
            position: f.position,
            leader_character_id: f.leader_character_id,
            created_at: f.created_at,
            updated_at: f.updated_at,
        }
    }
}
