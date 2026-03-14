use std::sync::Arc;

use axum::{Json, extract::State};

use crate::{
    common::{error::AppResult, extractor::CurrentUser, response::ApiResponse},
    state::AppState,
};

use super::{
    dto::{CreateToolRequest, UpdateToolRequest},
    model::AiToolDto,
};

pub async fn list(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
) -> AppResult<Json<ApiResponse<Vec<AiToolDto>>>> {
    let tools = state.tools.list().await?;
    Ok(Json(ApiResponse::success("获取工具列表成功", tools)))
}

pub async fn get(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    axum::extract::Path(tool_id): axum::extract::Path<i32>,
) -> AppResult<Json<ApiResponse<AiToolDto>>> {
    let tool = state.tools.get(tool_id).await?;
    Ok(Json(ApiResponse::success("获取工具成功", tool)))
}

pub async fn create(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    Json(payload): Json<CreateToolRequest>,
) -> AppResult<Json<ApiResponse<AiToolDto>>> {
    let tool = state.tools.create(payload).await?;
    Ok(Json(ApiResponse::created("创建工具成功", tool)))
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    axum::extract::Path(tool_id): axum::extract::Path<i32>,
    Json(payload): Json<UpdateToolRequest>,
) -> AppResult<Json<ApiResponse<AiToolDto>>> {
    let tool = state.tools.update(tool_id, payload).await?;
    Ok(Json(ApiResponse::success("更新工具成功", tool)))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    axum::extract::Path(tool_id): axum::extract::Path<i32>,
) -> AppResult<Json<ApiResponse<()>>> {
    state.tools.delete(tool_id).await?;
    Ok(Json(ApiResponse::message(
        axum::http::StatusCode::OK,
        "删除工具成功",
    )))
}
