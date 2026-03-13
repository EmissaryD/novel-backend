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
    dto::{CreateForeshadowingRequest, UpdateForeshadowingRequest},
    model::ForeshadowingDto,
};

pub async fn create(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<CreateForeshadowingRequest>,
) -> AppResult<Json<ApiResponse<ForeshadowingDto>>> {
    let foreshadowing = state
        .foreshadowings
        .create(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::created("创建伏笔成功", foreshadowing)))
}

pub async fn list(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Query(pagination): Query<PaginationQuery>,
) -> AppResult<Json<ApiResponse<crate::common::pagination::PaginatedResponse<ForeshadowingDto>>>> {
    let list = state
        .foreshadowings
        .list_paginated(current_user.user_id, novel_id, pagination)
        .await?;
    Ok(Json(ApiResponse::success("获取伏笔列表成功", list)))
}

pub async fn get(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<ForeshadowingDto>>> {
    let foreshadowing = state
        .foreshadowings
        .get(current_user.user_id, novel_id, id)
        .await?;
    Ok(Json(ApiResponse::success(
        "获取伏笔详情成功",
        foreshadowing,
    )))
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
    Json(payload): Json<UpdateForeshadowingRequest>,
) -> AppResult<Json<ApiResponse<ForeshadowingDto>>> {
    let foreshadowing = state
        .foreshadowings
        .update(current_user.user_id, novel_id, id, payload)
        .await?;
    Ok(Json(ApiResponse::success("更新伏笔成功", foreshadowing)))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<()>>> {
    state
        .foreshadowings
        .delete(current_user.user_id, novel_id, id)
        .await?;
    Ok(Json(ApiResponse::message(
        axum::http::StatusCode::OK,
        "删除伏笔成功",
    )))
}
