use std::{convert::Infallible, sync::Arc};

use axum::{
    Json,
    extract::{Path, State},
    response::{
        IntoResponse,
        sse::{Event, KeepAlive, Sse},
    },
};

use crate::{
    common::{error::AppResult, extractor::CurrentUser, response::ApiResponse},
    state::AppState,
};

use super::dto::{
    ChapterStateUpdateResponse, CreationPlanResponse, CreationRunResponse, DraftChapterRequest,
    ReviseChapterRequest, ReviseChapterResponse, RunChapterBatchRequest, RunChapterBatchResponse,
    RunCreationRequest, UpdateChapterStateRequest,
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
