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
    dto::{CreateChapterRequest, UpdateChapterRequest},
    model::{ChapterDto, ChapterSummaryDto, ChapterVersionDto},
};

pub async fn create(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<CreateChapterRequest>,
) -> AppResult<Json<ApiResponse<ChapterDto>>> {
    let c = state
        .chapters
        .create(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::created("创建章节成功", c)))
}

pub async fn list(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Query(pagination): Query<PaginationQuery>,
) -> AppResult<Json<ApiResponse<crate::common::pagination::PaginatedResponse<ChapterSummaryDto>>>> {
    let list = state
        .chapters
        .list_paginated(current_user.user_id, novel_id, pagination)
        .await?;
    Ok(Json(ApiResponse::success("获取章节列表成功", list)))
}

pub async fn get(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<ChapterDto>>> {
    let c = state
        .chapters
        .get(current_user.user_id, novel_id, id)
        .await?;
    Ok(Json(ApiResponse::success("获取章节详情成功", c)))
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
    Json(payload): Json<UpdateChapterRequest>,
) -> AppResult<Json<ApiResponse<ChapterDto>>> {
    let c = state
        .chapters
        .update(current_user.user_id, novel_id, id, payload)
        .await?;
    Ok(Json(ApiResponse::success("更新章节成功", c)))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<()>>> {
    state
        .chapters
        .delete(current_user.user_id, novel_id, id)
        .await?;
    Ok(Json(ApiResponse::message(
        axum::http::StatusCode::OK,
        "删除章节成功",
    )))
}

pub async fn list_versions(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, chapter_id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<Vec<ChapterVersionDto>>>> {
    let list = state
        .chapters
        .list_versions(current_user.user_id, novel_id, chapter_id)
        .await?;
    Ok(Json(ApiResponse::success("获取版本列表成功", list)))
}

pub async fn get_version(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, chapter_id, version)): Path<(i32, i32, i32)>,
) -> AppResult<Json<ApiResponse<ChapterVersionDto>>> {
    let v = state
        .chapters
        .get_version(current_user.user_id, novel_id, chapter_id, version)
        .await?;
    Ok(Json(ApiResponse::success("获取版本详情成功", v)))
}
