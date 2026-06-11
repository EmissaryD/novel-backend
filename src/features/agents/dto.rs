use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;

use crate::common::pagination::PaginationQuery;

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
    ChapterQa,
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
            Self::ChapterQa => "chapter_qa",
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
            Self::ChapterQa => "章节质量检查",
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunCreationRequest {
    pub stages: Option<Vec<CreationStage>>,
    pub chapter_count: Option<i32>,
    pub extra_instructions: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DraftChapterRequest {
    pub extra_instructions: Option<String>,
    pub target_words: Option<i32>,
    pub overwrite: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateChapterStateRequest {
    pub extra_instructions: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReviseChapterRequest {
    pub focus: Option<Vec<String>>,
    pub extra_instructions: Option<String>,
    pub target_words: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunChapterBatchRequest {
    pub start_chapter_index: i32,
    pub end_chapter_index: i32,
    pub draft: Option<bool>,
    pub qa: Option<bool>,
    pub state_update: Option<bool>,
    pub revise: Option<bool>,
    pub state_update_after_revision: Option<bool>,
    pub continue_on_error: Option<bool>,
    pub overwrite: Option<bool>,
    pub target_words: Option<i32>,
    pub draft_extra_instructions: Option<String>,
    pub qa_focus: Option<Vec<String>>,
    pub qa_extra_instructions: Option<String>,
    pub state_extra_instructions: Option<String>,
    pub revision_focus: Option<Vec<String>>,
    pub revision_extra_instructions: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunCreationPipelineRequest {
    pub creation_run: Option<bool>,
    pub chapter_batch: Option<bool>,
    pub novel_qa: Option<bool>,
    pub revision_plan: Option<bool>,
    pub revision_run: Option<bool>,
    pub export: Option<bool>,
    pub continue_on_error: Option<bool>,
    pub creation_run_request: Option<RunCreationRequest>,
    pub chapter_batch_request: Option<RunChapterBatchRequest>,
    pub novel_qa_request: Option<QaNovelRequest>,
    pub revision_plan_request: Option<PlanNovelRevisionRequest>,
    pub revision_run_request: Option<ExecuteNovelRevisionPlanRequest>,
    pub export_query: Option<ExportNovelQuery>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CreationPipelineStep {
    CreationRun,
    ChapterBatch,
    NovelQa,
    RevisionPlan,
    RevisionRun,
    Export,
}

impl CreationPipelineStep {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CreationRun => "creation_run",
            Self::ChapterBatch => "chapter_batch",
            Self::NovelQa => "novel_qa",
            Self::RevisionPlan => "revision_plan",
            Self::RevisionRun => "revision_run",
            Self::Export => "export",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::CreationRun => "基础创作",
            Self::ChapterBatch => "章节流水线",
            Self::NovelQa => "整书 QA",
            Self::RevisionPlan => "修订计划",
            Self::RevisionRun => "执行修订",
            Self::Export => "章节导出",
        }
    }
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

#[derive(Debug, Clone, Deserialize)]
pub struct QaChapterRequest {
    pub focus: Option<Vec<String>>,
    pub extra_instructions: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct QaChapterResponse {
    pub novel_id: i32,
    pub chapter_id: i32,
    pub chapter_index: i32,
    pub overall_score: i32,
    pub summary: String,
    pub issues: Vec<ChapterQaIssue>,
    pub suggestions: Vec<String>,
    pub generation_log_id: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QaNovelRequest {
    pub focus: Option<Vec<String>>,
    pub extra_instructions: Option<String>,
    pub start_chapter_index: Option<i32>,
    pub end_chapter_index: Option<i32>,
    pub max_chapters: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct QaNovelResponse {
    pub novel_id: i32,
    pub checked_chapters: usize,
    pub word_count: i32,
    pub overall_score: i32,
    pub summary: String,
    pub issues: Vec<NovelQaIssue>,
    pub suggestions: Vec<String>,
    pub generation_log_id: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NovelQaIssue {
    pub category: String,
    pub severity: String,
    pub message: String,
    pub chapter_index: Option<i32>,
    pub related_entity: Option<String>,
    pub evidence: Option<String>,
    pub suggestion: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanNovelRevisionRequest {
    pub focus: Option<Vec<String>>,
    pub extra_instructions: Option<String>,
    pub start_chapter_index: Option<i32>,
    pub end_chapter_index: Option<i32>,
    pub max_chapters: Option<i32>,
    pub qa_summary: Option<String>,
    pub qa_issues: Option<Vec<NovelQaIssue>>,
}

#[derive(Debug, Serialize)]
pub struct PlanNovelRevisionResponse {
    pub novel_id: i32,
    pub planned_chapters: usize,
    pub summary: String,
    pub tasks: Vec<NovelRevisionTask>,
    pub generation_log_id: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NovelRevisionTask {
    pub chapter_index: i32,
    pub priority: String,
    pub category: String,
    pub problem: String,
    pub revision_goal: String,
    pub constraints: Vec<String>,
    pub depends_on_chapters: Vec<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecuteNovelRevisionPlanRequest {
    pub tasks: Vec<NovelRevisionTask>,
    pub continue_on_error: Option<bool>,
    pub state_update_after_revision: Option<bool>,
    pub target_words: Option<i32>,
    pub revision_focus: Option<Vec<String>>,
    pub revision_extra_instructions: Option<String>,
    pub state_extra_instructions: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ExecuteNovelRevisionPlanResponse {
    pub novel_id: i32,
    pub planned_chapters: usize,
    pub task_count: usize,
    pub completed_steps: u32,
    pub failed_steps: u32,
    pub chapters: Vec<BatchChapterResult>,
}

#[derive(Debug, Serialize)]
pub struct CreationPipelineResponse {
    pub novel_id: i32,
    pub status: String,
    pub completed_steps: u32,
    pub failed_steps: u32,
    pub stages: Vec<CreationPipelineStageResult>,
}

#[derive(Debug, Serialize)]
pub struct CreationPipelinePreviewResponse {
    pub novel_id: i32,
    pub start_chapter_index: i32,
    pub end_chapter_index: i32,
    pub continue_on_error: bool,
    pub progress_total: i32,
    pub stages: Vec<CreationPipelinePreviewStage>,
}

#[derive(Debug, Serialize)]
pub struct CreationPipelinePreviewStage {
    pub step: CreationPipelineStep,
    pub title: &'static str,
    pub progress_weight: i32,
    pub status: String,
    pub message: String,
    pub request: Option<Value>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreationPipelineStageResult {
    pub step: CreationPipelineStep,
    pub title: &'static str,
    pub status: String,
    pub message: String,
    pub result: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterQaIssue {
    pub category: String,
    pub severity: String,
    pub message: String,
    pub evidence: Option<String>,
    pub suggestion: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BatchChapterStep {
    Draft,
    Qa,
    StateUpdate,
    Revise,
    StateUpdateAfterRevision,
}

impl BatchChapterStep {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Qa => "qa",
            Self::StateUpdate => "state_update",
            Self::Revise => "revise",
            Self::StateUpdateAfterRevision => "state_update_after_revision",
        }
    }
}

#[derive(Debug, Serialize)]
pub struct RunChapterBatchResponse {
    pub novel_id: i32,
    pub start_chapter_index: i32,
    pub end_chapter_index: i32,
    pub completed_steps: u32,
    pub failed_steps: u32,
    pub chapters: Vec<BatchChapterResult>,
}

#[derive(Debug, Serialize)]
pub struct BatchChapterResult {
    pub chapter_index: i32,
    pub steps: Vec<BatchStepResult>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BatchStepResult {
    pub step: BatchChapterStep,
    pub status: String,
    pub message: String,
    pub chapter_id: Option<i32>,
    pub version: Option<i32>,
    pub generation_log_id: Option<i32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BatchChapterEvent {
    Started {
        novel_id: i32,
        start_chapter_index: i32,
        end_chapter_index: i32,
    },
    ChapterStarted {
        chapter_index: i32,
    },
    StepFinished {
        chapter_index: i32,
        result: BatchStepResult,
    },
    ChapterFinished {
        chapter_index: i32,
        steps: Vec<BatchStepResult>,
    },
    Error {
        chapter_index: Option<i32>,
        step: Option<BatchChapterStep>,
        message: String,
    },
    Finished {
        completed_steps: u32,
        failed_steps: u32,
    },
}

#[derive(Debug, Deserialize)]
pub struct AgentJobEventsQuery {
    pub after_event_id: Option<i32>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct AgentJobsQuery {
    #[serde(flatten)]
    pub pagination: PaginationQuery,
    pub status: Option<String>,
    pub job_type: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AgentJobResponse {
    pub id: i32,
    pub novel_id: i32,
    pub user_id: uuid::Uuid,
    pub job_type: String,
    pub status: String,
    pub progress_completed: i32,
    pub progress_total: i32,
    pub request_payload: Value,
    pub result_payload: Option<Value>,
    pub error_message: Option<String>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub started_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub finished_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Serialize)]
pub struct AgentJobListItemResponse {
    pub id: i32,
    pub novel_id: i32,
    pub user_id: uuid::Uuid,
    pub job_type: String,
    pub status: String,
    pub progress_completed: i32,
    pub progress_total: i32,
    pub has_result_payload: bool,
    pub error_message: Option<String>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub started_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub finished_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Serialize)]
pub struct AgentJobEventsResponse {
    pub job_id: i32,
    pub after_event_id: i32,
    pub limit: i64,
    pub next_after_event_id: i32,
    pub has_more: bool,
    pub events: Vec<AgentJobEventResponse>,
}

#[derive(Debug, Serialize)]
pub struct AgentJobResumePreviewResponse {
    pub job_id: i32,
    pub job_type: String,
    pub status: String,
    pub resumable: bool,
    pub reason: Option<String>,
    pub resume_job_type: Option<String>,
    pub resume_endpoint: Option<String>,
    pub request_payload: Option<Value>,
    pub completed_stages: Vec<String>,
    pub completed_chapters: Vec<i32>,
}

#[derive(Debug, Serialize)]
pub struct AgentJobEventResponse {
    pub id: i32,
    pub job_id: i32,
    pub event_type: String,
    pub payload: Value,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportNovelQuery {
    pub format: Option<String>,
    pub status: Option<String>,
    pub include_empty: Option<bool>,
    pub include_metadata: Option<bool>,
    pub start_chapter_index: Option<i32>,
    pub end_chapter_index: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct ExportNovelResponse {
    pub novel_id: i32,
    pub title: String,
    pub format: String,
    pub chapter_count: usize,
    pub word_count: i32,
    pub content: String,
}
