use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CreationStage {
    Novel,
    World,
    Cast,
    Locations,
    Items,
    Outline,
    PlotPoints,
    Foreshadowings,
    ChapterDraft,
    ChapterState,
    ChapterRevision,
}

impl CreationStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Novel => "novel",
            Self::World => "world",
            Self::Cast => "cast",
            Self::Locations => "locations",
            Self::Items => "items",
            Self::Outline => "outline",
            Self::PlotPoints => "plot_points",
            Self::Foreshadowings => "foreshadowings",
            Self::ChapterDraft => "chapter_draft",
            Self::ChapterState => "chapter_state",
            Self::ChapterRevision => "chapter_revision",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Novel => "项目定位",
            Self::World => "世界设定",
            Self::Cast => "人物与势力",
            Self::Locations => "地点网络",
            Self::Items => "关键物品",
            Self::Outline => "章节纲",
            Self::PlotPoints => "剧情点",
            Self::Foreshadowings => "伏笔规划",
            Self::ChapterDraft => "章节正文",
            Self::ChapterState => "章节状态回写",
            Self::ChapterRevision => "章节修订",
        }
    }
}

pub fn default_bootstrap_stages() -> Vec<CreationStage> {
    vec![
        CreationStage::Novel,
        CreationStage::World,
        CreationStage::Cast,
        CreationStage::Locations,
        CreationStage::Items,
        CreationStage::Outline,
        CreationStage::PlotPoints,
        CreationStage::Foreshadowings,
    ]
}

#[derive(Debug, Deserialize)]
pub struct RunCreationRequest {
    pub stages: Option<Vec<CreationStage>>,
    pub chapter_count: Option<i32>,
    pub extra_instructions: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DraftChapterRequest {
    pub extra_instructions: Option<String>,
    pub target_words: Option<i32>,
    pub overwrite: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateChapterStateRequest {
    pub extra_instructions: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ReviseChapterRequest {
    pub focus: Option<Vec<String>>,
    pub extra_instructions: Option<String>,
    pub target_words: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct CreationPlanResponse {
    pub novel_id: i32,
    pub stages: Vec<CreationPlanStage>,
}

#[derive(Debug, Serialize)]
pub struct CreationPlanStage {
    pub stage: CreationStage,
    pub title: &'static str,
    pub description: &'static str,
    pub writes: Vec<&'static str>,
    pub dependencies: Vec<CreationStage>,
    pub approval_gate: bool,
}

#[derive(Debug, Serialize)]
pub struct CreationRunResponse {
    pub novel_id: i32,
    pub stages: Vec<AgentStageResult>,
    pub generation_log_id: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct AgentStageResult {
    pub stage: CreationStage,
    pub status: String,
    pub summary: String,
    pub records: Vec<AgentRecord>,
}

#[derive(Debug, Serialize)]
pub struct AgentRecord {
    pub kind: String,
    pub id: i32,
    pub name: Option<String>,
    pub action: String,
}

#[derive(Debug, Serialize)]
pub struct DraftChapterResponse {
    pub novel_id: i32,
    pub chapter_id: i32,
    pub chapter_index: i32,
    pub title: Option<String>,
    pub word_count: i32,
    pub status: String,
    pub version: i32,
    pub generation_log_id: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct ChapterStateUpdateResponse {
    pub novel_id: i32,
    pub chapter_id: i32,
    pub chapter_index: i32,
    pub updates: Vec<AgentStageResult>,
    pub generation_log_id: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct ReviseChapterResponse {
    pub novel_id: i32,
    pub chapter_id: i32,
    pub chapter_index: i32,
    pub title: Option<String>,
    pub word_count: i32,
    pub status: String,
    pub version: i32,
    pub change_note: Option<String>,
    pub generation_log_id: Option<i32>,
}
