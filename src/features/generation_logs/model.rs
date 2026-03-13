use serde::Serialize;
use sqlx::FromRow;
use time::OffsetDateTime;

#[derive(Debug, Clone, FromRow)]
pub struct GenerationLog {
    pub id: i32,
    pub novel_id: i32,
    pub chapter_id: Option<i32>,
    pub outline_id: Option<i32>,
    pub action: Option<String>,
    pub input_prompt: Option<String>,
    pub output_text: Option<String>,
    pub model_name: Option<String>,
    pub status: Option<String>,
    pub error_message: Option<String>,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct GenerationLogDto {
    pub id: i32,
    pub novel_id: i32,
    pub chapter_id: Option<i32>,
    pub outline_id: Option<i32>,
    pub action: Option<String>,
    pub input_prompt: Option<String>,
    pub output_text: Option<String>,
    pub model_name: Option<String>,
    pub status: Option<String>,
    pub error_message: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

impl From<GenerationLog> for GenerationLogDto {
    fn from(l: GenerationLog) -> Self {
        Self {
            id: l.id,
            novel_id: l.novel_id,
            chapter_id: l.chapter_id,
            outline_id: l.outline_id,
            action: l.action,
            input_prompt: l.input_prompt,
            output_text: l.output_text,
            model_name: l.model_name,
            status: l.status,
            error_message: l.error_message,
            created_at: l.created_at,
        }
    }
}
