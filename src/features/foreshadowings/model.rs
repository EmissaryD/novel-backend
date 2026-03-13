use serde::Serialize;
use sqlx::FromRow;
use time::OffsetDateTime;

#[derive(Debug, Clone, FromRow)]
pub struct Foreshadowing {
    pub id: i32,
    pub novel_id: i32,
    pub title: String,
    pub content: String,
    pub category: Option<String>,
    pub importance: String,
    pub source_outline_id: Option<i32>,
    pub source_chapter_id: Option<i32>,
    pub source_text_excerpt: Option<String>,
    pub expected_payoff: Option<String>,
    pub payoff_outline_id: Option<i32>,
    pub payoff_chapter_id: Option<i32>,
    pub actual_payoff_text: Option<String>,
    pub status: String,
    pub related_character_id: Option<i32>,
    pub related_item_id: Option<i32>,
    pub notes: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct ForeshadowingDto {
    pub id: i32,
    pub novel_id: i32,
    pub title: String,
    pub content: String,
    pub category: Option<String>,
    pub importance: String,
    pub source_outline_id: Option<i32>,
    pub source_chapter_id: Option<i32>,
    pub source_text_excerpt: Option<String>,
    pub expected_payoff: Option<String>,
    pub payoff_outline_id: Option<i32>,
    pub payoff_chapter_id: Option<i32>,
    pub actual_payoff_text: Option<String>,
    pub status: String,
    pub related_character_id: Option<i32>,
    pub related_item_id: Option<i32>,
    pub notes: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<Foreshadowing> for ForeshadowingDto {
    fn from(f: Foreshadowing) -> Self {
        Self {
            id: f.id,
            novel_id: f.novel_id,
            title: f.title,
            content: f.content,
            category: f.category,
            importance: f.importance,
            source_outline_id: f.source_outline_id,
            source_chapter_id: f.source_chapter_id,
            source_text_excerpt: f.source_text_excerpt,
            expected_payoff: f.expected_payoff,
            payoff_outline_id: f.payoff_outline_id,
            payoff_chapter_id: f.payoff_chapter_id,
            actual_payoff_text: f.actual_payoff_text,
            status: f.status,
            related_character_id: f.related_character_id,
            related_item_id: f.related_item_id,
            notes: f.notes,
            created_at: f.created_at,
            updated_at: f.updated_at,
        }
    }
}
