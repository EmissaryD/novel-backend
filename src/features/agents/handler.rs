use std::{convert::Infallible, sync::Arc};

use axum::{
    Json,
    extract::{Path, Query, State},
    response::{
        IntoResponse,
        sse::{Event, KeepAlive, Sse},
    },
};

use crate::{
    common::{
        error::AppResult, extractor::CurrentUser, pagination::PaginatedResponse,
        response::ApiResponse,
    },
    state::AppState,
};

use super::dto::{
    AgentJobEventsQuery, AgentJobEventsResponse, AgentJobListItemResponse, AgentJobResponse,
    AgentJobResumePreviewResponse, ChapterStateUpdateResponse, CreationPipelinePreviewResponse,
    CreationPlanResponse, CreationRunResponse, DraftChapterRequest,
    ExecuteNovelRevisionPlanRequest, ExecuteNovelRevisionPlanResponse, ExportNovelQuery,
    ExportNovelResponse, PlanNovelRevisionRequest, PlanNovelRevisionResponse, QaNovelRequest,
    QaNovelResponse, ReviseChapterRequest, ReviseChapterResponse, RunChapterBatchRequest,
    RunChapterBatchResponse, RunCreationPipelineRequest, RunCreationRequest,
    UpdateChapterStateRequest,
};

pub async fn plan(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
) -> AppResult<Json<ApiResponse<CreationPlanResponse>>> {
    let plan = state
        .creation_agents
        .plan(current_user.user_id, novel_id)
        .await?;
    Ok(Json(ApiResponse::success("获取创作流程成功", plan)))
}

pub async fn run(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<RunCreationRequest>,
) -> AppResult<Json<ApiResponse<CreationRunResponse>>> {
    let result = state
        .creation_agents
        .run(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::success("创作流程已执行", result)))
}

pub async fn export_novel(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Query(query): Query<ExportNovelQuery>,
) -> AppResult<Json<ApiResponse<ExportNovelResponse>>> {
    let result = state
        .creation_agents
        .export_novel(current_user.user_id, novel_id, query)
        .await?;
    Ok(Json(ApiResponse::success("小说章节已汇编", result)))
}

pub async fn qa_novel(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<QaNovelRequest>,
) -> AppResult<Json<ApiResponse<QaNovelResponse>>> {
    let result = state
        .creation_agents
        .qa_novel(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::success("整书 QA 已完成", result)))
}

pub async fn plan_novel_revision(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<PlanNovelRevisionRequest>,
) -> AppResult<Json<ApiResponse<PlanNovelRevisionResponse>>> {
    let result = state
        .creation_agents
        .plan_novel_revision(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::success("整书修订计划已生成", result)))
}

pub async fn execute_revision_plan(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<ExecuteNovelRevisionPlanRequest>,
) -> AppResult<Json<ApiResponse<ExecuteNovelRevisionPlanResponse>>> {
    let result = state
        .creation_agents
        .execute_revision_plan(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::success("整书修订计划已执行", result)))
}

pub async fn draft_chapter(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, chapter_index)): Path<(i32, i32)>,
    Json(payload): Json<DraftChapterRequest>,
) -> AppResult<Json<ApiResponse<super::dto::DraftChapterResponse>>> {
    let result = state
        .creation_agents
        .draft_chapter(current_user.user_id, novel_id, chapter_index, payload)
        .await?;
    Ok(Json(ApiResponse::success("章节正文已生成", result)))
}

pub async fn run_chapter_batch(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<RunChapterBatchRequest>,
) -> AppResult<Json<ApiResponse<RunChapterBatchResponse>>> {
    let result = state
        .creation_agents
        .run_chapter_batch(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::success("批量章节流程已执行", result)))
}

pub async fn stream_chapter_batch(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<RunChapterBatchRequest>,
) -> AppResult<impl IntoResponse> {
    let rx = state
        .creation_agents
        .stream_chapter_batch(current_user.user_id, novel_id, payload)
        .await?;

    let stream = async_stream::stream! {
        let mut rx = rx;
        while let Some(event) = rx.recv().await {
            let json = serde_json::to_string(&event)
                .unwrap_or_else(|_| r#"{"type":"error","message":"序列化失败"}"#.to_string());
            yield Ok::<Event, Infallible>(Event::default().data(json));
        }
    };

    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}

pub async fn create_chapter_batch_job(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<RunChapterBatchRequest>,
) -> AppResult<Json<ApiResponse<AgentJobResponse>>> {
    let result = state
        .creation_agents
        .create_chapter_batch_job(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::success("章节批处理任务已创建", result)))
}

pub async fn create_creation_run_job(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<RunCreationRequest>,
) -> AppResult<Json<ApiResponse<AgentJobResponse>>> {
    let result = state
        .creation_agents
        .create_creation_run_job(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::success("基础创作任务已创建", result)))
}

pub async fn create_full_pipeline_job(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<RunCreationPipelineRequest>,
) -> AppResult<Json<ApiResponse<AgentJobResponse>>> {
    let result = state
        .creation_agents
        .create_full_pipeline_job(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::success(
        "完整创作流水线任务已创建",
        result,
    )))
}

pub async fn preview_full_pipeline(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<RunCreationPipelineRequest>,
) -> AppResult<Json<ApiResponse<CreationPipelinePreviewResponse>>> {
    let result = state
        .creation_agents
        .preview_full_pipeline(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::success(
        "完整创作流水线预览已生成",
        result,
    )))
}

pub async fn create_novel_qa_job(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<QaNovelRequest>,
) -> AppResult<Json<ApiResponse<AgentJobResponse>>> {
    let result = state
        .creation_agents
        .create_novel_qa_job(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::success("整书 QA 任务已创建", result)))
}

pub async fn create_revision_plan_job(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<PlanNovelRevisionRequest>,
) -> AppResult<Json<ApiResponse<AgentJobResponse>>> {
    let result = state
        .creation_agents
        .create_revision_plan_job(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::success("整书修订计划任务已创建", result)))
}

pub async fn create_revision_run_job(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<ExecuteNovelRevisionPlanRequest>,
) -> AppResult<Json<ApiResponse<AgentJobResponse>>> {
    let result = state
        .creation_agents
        .create_revision_run_job(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::success("整书修订执行任务已创建", result)))
}

pub async fn list_jobs(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Query(query): Query<super::dto::AgentJobsQuery>,
) -> AppResult<Json<ApiResponse<PaginatedResponse<AgentJobListItemResponse>>>> {
    let result = state
        .creation_agents
        .list_jobs(current_user.user_id, novel_id, query)
        .await?;
    Ok(Json(ApiResponse::success("获取任务列表成功", result)))
}

pub async fn get_job(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, job_id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<AgentJobResponse>>> {
    let result = state
        .creation_agents
        .get_job(current_user.user_id, novel_id, job_id)
        .await?;
    Ok(Json(ApiResponse::success("获取任务成功", result)))
}

pub async fn cancel_job(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, job_id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<AgentJobResponse>>> {
    let result = state
        .creation_agents
        .cancel_job(current_user.user_id, novel_id, job_id)
        .await?;
    Ok(Json(ApiResponse::success("任务取消已处理", result)))
}

pub async fn retry_job(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, job_id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<AgentJobResponse>>> {
    let result = state
        .creation_agents
        .retry_job(current_user.user_id, novel_id, job_id)
        .await?;
    Ok(Json(ApiResponse::success("重试任务已创建", result)))
}

pub async fn preview_job_resume(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, job_id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<AgentJobResumePreviewResponse>>> {
    let result = state
        .creation_agents
        .preview_job_resume(current_user.user_id, novel_id, job_id)
        .await?;
    Ok(Json(ApiResponse::success("任务续跑预览已生成", result)))
}

pub async fn resume_job(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, job_id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<AgentJobResponse>>> {
    let result = state
        .creation_agents
        .resume_job(current_user.user_id, novel_id, job_id)
        .await?;
    Ok(Json(ApiResponse::success("续跑任务已创建", result)))
}

pub async fn list_job_events(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, job_id)): Path<(i32, i32)>,
    Query(query): Query<AgentJobEventsQuery>,
) -> AppResult<Json<ApiResponse<AgentJobEventsResponse>>> {
    let result = state
        .creation_agents
        .list_job_events(current_user.user_id, novel_id, job_id, query)
        .await?;
    Ok(Json(ApiResponse::success("获取任务事件成功", result)))
}

pub async fn stream_job_events(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, job_id)): Path<(i32, i32)>,
    Query(query): Query<AgentJobEventsQuery>,
) -> AppResult<impl IntoResponse> {
    let rx = state
        .creation_agents
        .stream_job_events(current_user.user_id, novel_id, job_id, query)
        .await?;

    let stream = async_stream::stream! {
        let mut rx = rx;
        while let Some(event) = rx.recv().await {
            let json = serde_json::to_string(&event)
                .unwrap_or_else(|_| r#"{"event_type":"stream_error","payload":{"type":"stream_error","message":"序列化失败"}}"#.to_string());
            yield Ok::<Event, Infallible>(Event::default().event(event.event_type).data(json));
        }
    };

    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}

pub async fn update_chapter_state(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, chapter_index)): Path<(i32, i32)>,
    Json(payload): Json<UpdateChapterStateRequest>,
) -> AppResult<Json<ApiResponse<ChapterStateUpdateResponse>>> {
    let result = state
        .creation_agents
        .update_chapter_state(current_user.user_id, novel_id, chapter_index, payload)
        .await?;
    Ok(Json(ApiResponse::success("章节状态已回写", result)))
}

pub async fn revise_chapter(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, chapter_index)): Path<(i32, i32)>,
    Json(payload): Json<ReviseChapterRequest>,
) -> AppResult<Json<ApiResponse<ReviseChapterResponse>>> {
    let result = state
        .creation_agents
        .revise_chapter(current_user.user_id, novel_id, chapter_index, payload)
        .await?;
    Ok(Json(ApiResponse::success("章节正文已修订", result)))
}

pub async fn qa_chapter(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, chapter_index)): Path<(i32, i32)>,
    Json(payload): Json<super::dto::QaChapterRequest>,
) -> AppResult<Json<ApiResponse<super::dto::QaChapterResponse>>> {
    let result = state
        .creation_agents
        .qa_chapter(current_user.user_id, novel_id, chapter_index, payload)
        .await?;
    Ok(Json(ApiResponse::success("章节 QA 已完成", result)))
}
