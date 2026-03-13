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
    dto::{CreatePlotPointRequest, UpdatePlotPointRequest},
    model::PlotPointDto,
};

pub async fn create(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<CreatePlotPointRequest>,
) -> AppResult<Json<ApiResponse<PlotPointDto>>> {
    let plot_point = state
        .plot_points
        .create(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::created("创建剧情点成功", plot_point)))
}

pub async fn list(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Query(pagination): Query<PaginationQuery>,
) -> AppResult<Json<ApiResponse<crate::common::pagination::PaginatedResponse<PlotPointDto>>>> {
    let list = state
        .plot_points
        .list_paginated(current_user.user_id, novel_id, pagination)
        .await?;
    Ok(Json(ApiResponse::success("获取剧情点列表成功", list)))
}

pub async fn get(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<PlotPointDto>>> {
    let plot_point = state
        .plot_points
        .get(current_user.user_id, novel_id, id)
        .await?;
    Ok(Json(ApiResponse::success("获取剧情点详情成功", plot_point)))
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
    Json(payload): Json<UpdatePlotPointRequest>,
) -> AppResult<Json<ApiResponse<PlotPointDto>>> {
    let plot_point = state
        .plot_points
        .update(current_user.user_id, novel_id, id, payload)
        .await?;
    Ok(Json(ApiResponse::success("更新剧情点成功", plot_point)))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<()>>> {
    state
        .plot_points
        .delete(current_user.user_id, novel_id, id)
        .await?;
    Ok(Json(ApiResponse::message(
        axum::http::StatusCode::OK,
        "删除剧情点成功",
    )))
}
