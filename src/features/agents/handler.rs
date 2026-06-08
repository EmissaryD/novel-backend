use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
};

use crate::{
    common::{error::AppResult, extractor::CurrentUser, response::ApiResponse},
    state::AppState,
};

use super::dto::{
    CreationPlanResponse, CreationRunResponse, DraftChapterRequest, RunCreationRequest,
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
