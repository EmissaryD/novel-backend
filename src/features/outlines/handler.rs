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
    dto::{CreateOutlineRequest, UpdateOutlineRequest},
    model::OutlineDto,
};

pub async fn create(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<CreateOutlineRequest>,
) -> AppResult<Json<ApiResponse<OutlineDto>>> {
    let o = state
        .outlines
        .create(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::created("创建大纲成功", o)))
}

pub async fn list(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Query(pagination): Query<PaginationQuery>,
) -> AppResult<Json<ApiResponse<crate::common::pagination::PaginatedResponse<OutlineDto>>>> {
    let list = state
        .outlines
        .list_paginated(current_user.user_id, novel_id, pagination)
        .await?;
    Ok(Json(ApiResponse::success("获取大纲列表成功", list)))
}

pub async fn get(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<OutlineDto>>> {
    let o = state
        .outlines
        .get(current_user.user_id, novel_id, id)
        .await?;
    Ok(Json(ApiResponse::success("获取大纲详情成功", o)))
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
    Json(payload): Json<UpdateOutlineRequest>,
) -> AppResult<Json<ApiResponse<OutlineDto>>> {
    let o = state
        .outlines
        .update(current_user.user_id, novel_id, id, payload)
        .await?;
    Ok(Json(ApiResponse::success("更新大纲成功", o)))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<()>>> {
    state
        .outlines
        .delete(current_user.user_id, novel_id, id)
        .await?;
    Ok(Json(ApiResponse::message(
        axum::http::StatusCode::OK,
        "删除大纲成功",
    )))
}
