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
    dto::{CreateForceRequest, UpdateForceRequest},
    model::ForceDto,
};

pub async fn create(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<CreateForceRequest>,
) -> AppResult<Json<ApiResponse<ForceDto>>> {
    let f = state
        .forces
        .create(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::created("创建势力成功", f)))
}

pub async fn list(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Query(pagination): Query<PaginationQuery>,
) -> AppResult<Json<ApiResponse<crate::common::pagination::PaginatedResponse<ForceDto>>>> {
    let list = state
        .forces
        .list_paginated(current_user.user_id, novel_id, pagination)
        .await?;
    Ok(Json(ApiResponse::success("获取势力列表成功", list)))
}

pub async fn get(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<ForceDto>>> {
    let f = state.forces.get(current_user.user_id, novel_id, id).await?;
    Ok(Json(ApiResponse::success("获取势力详情成功", f)))
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
    Json(payload): Json<UpdateForceRequest>,
) -> AppResult<Json<ApiResponse<ForceDto>>> {
    let f = state
        .forces
        .update(current_user.user_id, novel_id, id, payload)
        .await?;
    Ok(Json(ApiResponse::success("更新势力成功", f)))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<()>>> {
    state
        .forces
        .delete(current_user.user_id, novel_id, id)
        .await?;
    Ok(Json(ApiResponse::message(
        axum::http::StatusCode::OK,
        "删除势力成功",
    )))
}
