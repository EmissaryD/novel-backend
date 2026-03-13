use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct Novel {
    pub id: i32,
    pub user_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub genre: Option<String>,
    pub topic: Option<String>,
    pub worldview: Option<String>,
    pub outline: Option<String>,
    pub protagonist_id: Option<i32>,
    pub status: String,
    pub total_chapters: i32,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct NovelSummary {
    pub id: i32,
    pub user_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub genre: Option<String>,
    pub status: String,
    pub total_chapters: i32,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct NovelDetail {
    pub id: i32,
    pub user_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub genre: Option<String>,
    pub topic: Option<String>,
    pub worldview: Option<String>,
    pub outline: Option<String>,
    pub protagonist_id: Option<i32>,
    pub status: String,
    pub total_chapters: i32,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<Novel> for NovelSummary {
    fn from(n: Novel) -> Self {
        Self {
            id: n.id,
            user_id: n.user_id,
            name: n.name,
            description: n.description,
            genre: n.genre,
            status: n.status,
            total_chapters: n.total_chapters,
            created_at: n.created_at,
            updated_at: n.updated_at,
        }
    }
}

impl From<Novel> for NovelDetail {
    fn from(n: Novel) -> Self {
        Self {
            id: n.id,
            user_id: n.user_id,
            name: n.name,
            description: n.description,
            genre: n.genre,
            topic: n.topic,
            worldview: n.worldview,
            outline: n.outline,
            protagonist_id: n.protagonist_id,
            status: n.status,
            total_chapters: n.total_chapters,
            created_at: n.created_at,
            updated_at: n.updated_at,
        }
    }
}

// ── Writing Config ──

#[derive(Debug, Clone, FromRow)]
pub struct WritingConfig {
    pub id: i32,
    pub novel_id: i32,
    pub language: String,
    pub style: Option<String>,
    pub tense: Option<String>,
    pub perspective: Option<String>,
    pub target_words_per_chapter: i32,
    pub model_name: Option<String>,
    pub temperature: Option<rust_decimal::Decimal>,
    pub extra_prompt: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct WritingConfigDto {
    pub id: i32,
    pub novel_id: i32,
    pub language: String,
    pub style: Option<String>,
    pub tense: Option<String>,
    pub perspective: Option<String>,
    pub target_words_per_chapter: i32,
    pub model_name: Option<String>,
    pub temperature: Option<rust_decimal::Decimal>,
    pub extra_prompt: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<WritingConfig> for WritingConfigDto {
    fn from(c: WritingConfig) -> Self {
        Self {
            id: c.id,
            novel_id: c.novel_id,
            language: c.language,
            style: c.style,
            tense: c.tense,
            perspective: c.perspective,
            target_words_per_chapter: c.target_words_per_chapter,
            model_name: c.model_name,
            temperature: c.temperature,
            extra_prompt: c.extra_prompt,
            created_at: c.created_at,
            updated_at: c.updated_at,
        }
    }
}
