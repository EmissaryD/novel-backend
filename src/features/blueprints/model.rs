use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::OffsetDateTime;

#[derive(Debug, Clone, FromRow)]
pub struct Blueprint {
    pub id: i32,
    pub novel_id: i32,
    pub status: String,
    pub title: Option<String>,
    pub initial_spark: Option<String>,
    pub genre: Option<String>,
    pub tone: Option<String>,
    pub prose_style: Option<String>,
    pub protagonist_name: Option<String>,
    pub protagonist_drive: Option<String>,
    pub protagonist_flaw: Option<String>,
    pub central_conflict: Option<String>,
    pub antagonist: Option<String>,
    pub inciting_incident: Option<String>,
    pub core_theme: Option<String>,
    pub working_titles: Option<Vec<String>>,
    pub expected_chapters: Option<i32>,
    pub final_blueprint: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct BlueprintDto {
    pub id: i32,
    pub novel_id: i32,
    pub status: String,
    pub title: Option<String>,
    pub initial_spark: Option<String>,
    pub genre: Option<String>,
    pub tone: Option<String>,
    pub prose_style: Option<String>,
    pub protagonist_name: Option<String>,
    pub protagonist_drive: Option<String>,
    pub protagonist_flaw: Option<String>,
    pub central_conflict: Option<String>,
    pub antagonist: Option<String>,
    pub inciting_incident: Option<String>,
    pub core_theme: Option<String>,
    pub working_titles: Option<Vec<String>>,
    pub expected_chapters: Option<i32>,
    pub final_blueprint: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<Blueprint> for BlueprintDto {
    fn from(value: Blueprint) -> Self {
        Self {
            id: value.id,
            novel_id: value.novel_id,
            status: value.status,
            title: value.title,
            initial_spark: value.initial_spark,
            genre: value.genre,
            tone: value.tone,
            prose_style: value.prose_style,
            protagonist_name: value.protagonist_name,
            protagonist_drive: value.protagonist_drive,
            protagonist_flaw: value.protagonist_flaw,
            central_conflict: value.central_conflict,
            antagonist: value.antagonist,
            inciting_incident: value.inciting_incident,
            core_theme: value.core_theme,
            working_titles: value.working_titles,
            expected_chapters: value.expected_chapters,
            final_blueprint: value.final_blueprint,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

impl From<BlueprintDto> for Blueprint {
    fn from(value: BlueprintDto) -> Self {
        Self {
            id: value.id,
            novel_id: value.novel_id,
            status: value.status,
            title: value.title,
            initial_spark: value.initial_spark,
            genre: value.genre,
            tone: value.tone,
            prose_style: value.prose_style,
            protagonist_name: value.protagonist_name,
            protagonist_drive: value.protagonist_drive,
            protagonist_flaw: value.protagonist_flaw,
            central_conflict: value.central_conflict,
            antagonist: value.antagonist,
            inciting_incident: value.inciting_incident,
            core_theme: value.core_theme,
            working_titles: value.working_titles,
            expected_chapters: value.expected_chapters,
            final_blueprint: value.final_blueprint,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

// ── Concept Message ──

#[derive(Debug, Clone, FromRow)]
pub struct ConceptMessage {
    pub id: i32,
    pub blueprint_id: i32,
    pub role: String,
    pub content: String,
    pub checklist_snapshot: Option<serde_json::Value>,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConceptMessageDto {
    pub id: i32,
    pub blueprint_id: i32,
    pub role: String,
    pub content: String,
    pub checklist_snapshot: Option<serde_json::Value>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

impl From<ConceptMessage> for ConceptMessageDto {
    fn from(value: ConceptMessage) -> Self {
        Self {
            id: value.id,
            blueprint_id: value.blueprint_id,
            role: value.role,
            content: value.content,
            checklist_snapshot: value.checklist_snapshot,
            created_at: value.created_at,
        }
    }
}

impl From<ConceptMessageDto> for ConceptMessage {
    fn from(value: ConceptMessageDto) -> Self {
        Self {
            id: value.id,
            blueprint_id: value.blueprint_id,
            role: value.role,
            content: value.content,
            checklist_snapshot: value.checklist_snapshot,
            created_at: value.created_at,
        }
    }
}

impl From<&ConceptMessageDto> for ConceptMessage {
    fn from(value: &ConceptMessageDto) -> Self {
        Self {
            id: value.id,
            blueprint_id: value.blueprint_id,
            role: value.role.clone(),
            content: value.content.clone(),
            checklist_snapshot: value.checklist_snapshot.clone(),
            created_at: value.created_at,
        }
    }
}

// ── Checklist for concept dialogue ──

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConceptChecklist {
    pub initial_spark: bool,
    pub genre: bool,
    pub tone: bool,
    pub prose_style: bool,
    pub protagonist: bool,
    pub central_conflict: bool,
    pub antagonist: bool,
    pub inciting_incident: bool,
    pub core_theme: bool,
    pub working_titles: bool,
    pub expected_chapters: bool,
}

impl ConceptChecklist {
    pub fn is_complete(&self) -> bool {
        self.initial_spark
            && self.genre
            && self.tone
            && self.prose_style
            && self.protagonist
            && self.central_conflict
            && self.antagonist
            && self.inciting_incident
            && self.core_theme
            && self.working_titles
            && self.expected_chapters
    }
}
