use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::OffsetDateTime;

#[derive(Debug, Clone, FromRow)]
pub struct PlotPoint {
    pub id: i32,
    pub novel_id: i32,
    pub chapter_id: Option<i32>,
    pub outline_id: Option<i32>,
    pub title: String,
    pub r#type: Option<String>,
    pub content: Option<String>,
    pub status: String,
    pub related_character_id: Option<i32>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlotPointDto {
    pub id: i32,
    pub novel_id: i32,
    pub chapter_id: Option<i32>,
    pub outline_id: Option<i32>,
    pub title: String,
    #[serde(rename = "type")]
    pub r#type: Option<String>,
    pub content: Option<String>,
    pub status: String,
    pub related_character_id: Option<i32>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<PlotPoint> for PlotPointDto {
    fn from(p: PlotPoint) -> Self {
        Self {
            id: p.id,
            novel_id: p.novel_id,
            chapter_id: p.chapter_id,
            outline_id: p.outline_id,
            title: p.title,
            r#type: p.r#type,
            content: p.content,
            status: p.status,
            related_character_id: p.related_character_id,
            created_at: p.created_at,
            updated_at: p.updated_at,
        }
    }
}
