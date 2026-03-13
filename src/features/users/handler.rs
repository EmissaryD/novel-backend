use std::sync::Arc;

use axum::{Json, extract::State};

use crate::{
    common::{error::AppResult, extractor::CurrentUser, response::ApiResponse},
    features::users::UserProfile,
    state::AppState,
};

pub async fn me(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
) -> AppResult<Json<ApiResponse<UserProfile>>> {
    tracing::debug!(
        user_id = %current_user.user_id,
        username = %current_user.username,
        email = %current_user.email,
        session_id = %current_user.session_id,
        "load current user profile"
    );

    let profile = state.users.get_profile(current_user.user_id).await?;
    Ok(Json(ApiResponse::success("获取当前用户成功", profile)))
}
