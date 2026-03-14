use std::sync::Arc;

use axum::{
    extract::{Path, State},
    Json,
};
use serde::Deserialize;

use crate::{
    common::{
        error::{AppError, AppResult},
        extractor::CurrentUser,
        response::ApiResponse,
    },
    features::system::{SettingResponse, UpdateSettingRequest},
    state::AppState,
};

pub async fn get_setting(
    State(state): State<Arc<AppState>>,
    Path(key): Path<String>,
) -> AppResult<Json<ApiResponse<SettingResponse>>> {
    let setting = state.system.get_setting(&key).await?;
    Ok(Json(ApiResponse::success("获取成功", setting)))
}

#[derive(Debug, Deserialize)]
pub struct SetSettingPayload {
    pub value: String,
}

pub async fn set_setting(
    current_user: CurrentUser,
    State(state): State<Arc<AppState>>,
    Path(key): Path<String>,
    Json(payload): Json<SetSettingPayload>,
) -> AppResult<Json<ApiResponse<SettingResponse>>> {
    if !current_user.is_admin {
        return Err(AppError::forbidden("仅管理员可以修改系统设置"));
    }

    let setting = state.system.set_setting(&key, &payload.value).await?;
    Ok(Json(ApiResponse::success("设置已更新", setting)))
}