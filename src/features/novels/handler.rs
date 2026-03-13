use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, Query, State},
};

use crate::{
    common::{
        error::AppResult, extractor::CurrentUser, pagination::PaginationQuery,
        response::ApiResponse,
    },
    state::AppState,
};

use super::{
    dto::{CreateNovelRequest, UpdateNovelRequest, UpsertWritingConfigRequest},
    model::{NovelDetail, NovelSummary, WritingConfigDto},
};

pub async fn create(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Json(payload): Json<CreateNovelRequest>,
) -> AppResult<Json<ApiResponse<NovelDetail>>> {
    let novel = state.novels.create(current_user.user_id, payload).await?;
    Ok(Json(ApiResponse::created("创建小说成功", novel)))
}

pub async fn list(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Query(pagination): Query<PaginationQuery>,
) -> AppResult<Json<ApiResponse<crate::common::pagination::PaginatedResponse<NovelSummary>>>> {
    let novels = state
        .novels
        .list_paginated(current_user.user_id, pagination)
        .await?;
    Ok(Json(ApiResponse::success("获取小说列表成功", novels)))
}

pub async fn get(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
) -> AppResult<Json<ApiResponse<NovelDetail>>> {
    let novel = state.novels.get(current_user.user_id, novel_id).await?;
    Ok(Json(ApiResponse::success("获取小说详情成功", novel)))
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<UpdateNovelRequest>,
) -> AppResult<Json<ApiResponse<NovelDetail>>> {
    let novel = state
        .novels
        .update(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::success("更新小说成功", novel)))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
) -> AppResult<Json<ApiResponse<()>>> {
    state.novels.delete(current_user.user_id, novel_id).await?;
    Ok(Json(ApiResponse::message(
        axum::http::StatusCode::OK,
        "删除小说成功",
    )))
}

// ── WritingConfig ──

pub async fn get_writing_config(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
) -> AppResult<Json<ApiResponse<WritingConfigDto>>> {
    let config = state
        .novels
        .get_writing_config(current_user.user_id, novel_id)
        .await?;
    Ok(Json(ApiResponse::success("获取写作配置成功", config)))
}

pub async fn upsert_writing_config(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<UpsertWritingConfigRequest>,
) -> AppResult<Json<ApiResponse<WritingConfigDto>>> {
    let config = state
        .novels
        .upsert_writing_config(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::success("更新写作配置成功", config)))
}
