use serde::Serialize;
use sqlx::FromRow;
use time::OffsetDateTime;

#[derive(Debug, Clone, FromRow)]
pub struct Outline {
    pub id: i32,
    pub novel_id: i32,
    pub chapter_index: i32,
    pub title: Option<String>,
    pub summary: Option<String>,
    pub goal: Option<String>,
    pub conflict: Option<String>,
    pub turning_point: Option<String>,
    pub result: Option<String>,
    pub foreshadowing: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct OutlineDto {
    pub id: i32,
    pub novel_id: i32,
    pub chapter_index: i32,
    pub title: Option<String>,
    pub summary: Option<String>,
    pub goal: Option<String>,
    pub conflict: Option<String>,
    pub turning_point: Option<String>,
    pub result: Option<String>,
    pub foreshadowing: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<Outline> for OutlineDto {
    fn from(o: Outline) -> Self {
        Self {
            id: o.id,
            novel_id: o.novel_id,
            chapter_index: o.chapter_index,
            title: o.title,
            summary: o.summary,
            goal: o.goal,
            conflict: o.conflict,
            turning_point: o.turning_point,
            result: o.result,
            foreshadowing: o.foreshadowing,
            created_at: o.created_at,
            updated_at: o.updated_at,
        }
    }
}
