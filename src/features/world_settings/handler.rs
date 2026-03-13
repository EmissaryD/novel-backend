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
    dto::{CreateWorldSettingRequest, UpdateWorldSettingRequest},
    model::WorldSettingDto,
};

pub async fn create(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<CreateWorldSettingRequest>,
) -> AppResult<Json<ApiResponse<WorldSettingDto>>> {
    let setting = state
        .world_settings
        .create(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::created("创建世界观设定成功", setting)))
}

pub async fn list(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Query(pagination): Query<PaginationQuery>,
) -> AppResult<Json<ApiResponse<crate::common::pagination::PaginatedResponse<WorldSettingDto>>>> {
    let list = state
        .world_settings
        .list_paginated(current_user.user_id, novel_id, pagination)
        .await?;
    Ok(Json(ApiResponse::success("获取世界观设定列表成功", list)))
}

pub async fn get(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<WorldSettingDto>>> {
    let setting = state
        .world_settings
        .get(current_user.user_id, novel_id, id)
        .await?;
    Ok(Json(ApiResponse::success(
        "获取世界观设定详情成功",
        setting,
    )))
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
    Json(payload): Json<UpdateWorldSettingRequest>,
) -> AppResult<Json<ApiResponse<WorldSettingDto>>> {
    let setting = state
        .world_settings
        .update(current_user.user_id, novel_id, id, payload)
        .await?;
    Ok(Json(ApiResponse::success("更新世界观设定成功", setting)))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<()>>> {
    state
        .world_settings
        .delete(current_user.user_id, novel_id, id)
        .await?;
    Ok(Json(ApiResponse::message(
        axum::http::StatusCode::OK,
        "删除世界观设定成功",
    )))
}
