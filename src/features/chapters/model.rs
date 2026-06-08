use serde::Serialize;
use sqlx::FromRow;
use time::OffsetDateTime;

// ── Chapter ──

#[derive(Debug, Clone, FromRow)]
pub struct Chapter {
    pub id: i32,
    pub novel_id: i32,
    pub outline_id: Option<i32>,
    pub chapter_index: i32,
    pub title: Option<String>,
    pub summary: Option<String>,
    pub main_text: Option<String>,
    pub word_count: i32,
    pub status: String,
    pub version: i32,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChapterDto {
    pub id: i32,
    pub novel_id: i32,
    pub outline_id: Option<i32>,
    pub chapter_index: i32,
    pub title: Option<String>,
    pub summary: Option<String>,
    pub main_text: Option<String>,
    pub word_count: i32,
    pub status: String,
    pub version: i32,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<Chapter> for ChapterDto {
    fn from(c: Chapter) -> Self {
        Self {
            id: c.id,
            novel_id: c.novel_id,
            outline_id: c.outline_id,
            chapter_index: c.chapter_index,
            title: c.title,
            summary: c.summary,
            main_text: c.main_text,
            word_count: c.word_count,
            status: c.status,
            version: c.version,
            created_at: c.created_at,
            updated_at: c.updated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ChapterSummaryDto {
    pub id: i32,
    pub novel_id: i32,
    pub chapter_index: i32,
    pub title: Option<String>,
    pub summary: Option<String>,
    pub word_count: i32,
    pub status: String,
    pub version: i32,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<Chapter> for ChapterSummaryDto {
    fn from(c: Chapter) -> Self {
        Self {
            id: c.id,
            novel_id: c.novel_id,
            chapter_index: c.chapter_index,
            title: c.title,
            summary: c.summary,
            word_count: c.word_count,
            status: c.status,
            version: c.version,
            created_at: c.created_at,
            updated_at: c.updated_at,
        }
    }
}

// ── ChapterVersion ──

#[derive(Debug, Clone, FromRow)]
pub struct ChapterVersion {
    pub id: i32,
    pub chapter_id: i32,
    pub version: i32,
    pub main_text: Option<String>,
    pub summary: Option<String>,
    pub change_note: Option<String>,
    pub model_name: Option<String>,
    pub prompt: Option<String>,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChapterVersionDto {
    pub id: i32,
    pub chapter_id: i32,
    pub version: i32,
    pub main_text: Option<String>,
    pub summary: Option<String>,
    pub change_note: Option<String>,
    pub model_name: Option<String>,
    pub prompt: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

impl From<ChapterVersion> for ChapterVersionDto {
    fn from(v: ChapterVersion) -> Self {
        Self {
            id: v.id,
            chapter_id: v.chapter_id,
            version: v.version,
            main_text: v.main_text,
            summary: v.summary,
            change_note: v.change_note,
            model_name: v.model_name,
            prompt: v.prompt,
            created_at: v.created_at,
        }
    }
}
