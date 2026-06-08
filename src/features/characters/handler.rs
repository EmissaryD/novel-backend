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
    dto::{
        CreateCharacterRequest, CreateRelationshipRequest, UpdateCharacterRequest,
        UpdateRelationshipRequest,
    },
    model::{CharacterDto, CharacterRelationshipDto},
};

pub async fn create(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<CreateCharacterRequest>,
) -> AppResult<Json<ApiResponse<CharacterDto>>> {
    let c = state
        .characters
        .create(current_user.user_id, novel_id, payload)
        .await?;
    Ok(Json(ApiResponse::created("创建角色成功", c)))
}

pub async fn list(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Query(pagination): Query<PaginationQuery>,
) -> AppResult<Json<ApiResponse<crate::common::pagination::PaginatedResponse<CharacterDto>>>> {
    let list = state
        .characters
        .list_paginated(current_user.user_id, novel_id, pagination)
        .await?;
    Ok(Json(ApiResponse::success("获取角色列表成功", list)))
}

pub async fn get(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<CharacterDto>>> {
    let c = state
        .characters
        .get(current_user.user_id, novel_id, id)
        .await?;
    Ok(Json(ApiResponse::success("获取角色详情成功", c)))
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
    Json(payload): Json<UpdateCharacterRequest>,
) -> AppResult<Json<ApiResponse<CharacterDto>>> {
    let c = state
        .characters
        .update(current_user.user_id, novel_id, id, payload)
        .await?;
    Ok(Json(ApiResponse::success("更新角色成功", c)))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<()>>> {
    state
        .characters
        .delete(current_user.user_id, novel_id, id)
        .await?;
    Ok(Json(ApiResponse::message(
        axum::http::StatusCode::OK,
        "删除角色成功",
    )))
}

// ── Relationships ──

pub async fn create_relationship(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, character_id)): Path<(i32, i32)>,
    Json(payload): Json<CreateRelationshipRequest>,
) -> AppResult<Json<ApiResponse<CharacterRelationshipDto>>> {
    let r = state
        .characters
        .create_relationship(current_user.user_id, novel_id, character_id, payload)
        .await?;
    Ok(Json(ApiResponse::created("创建角色关系成功", r)))
}

pub async fn list_relationships(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, character_id)): Path<(i32, i32)>,
) -> AppResult<Json<ApiResponse<Vec<CharacterRelationshipDto>>>> {
    let list = state
        .characters
        .list_relationships(current_user.user_id, novel_id, character_id)
        .await?;
    Ok(Json(ApiResponse::success("获取角色关系列表成功", list)))
}

pub async fn update_relationship(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, character_id, rel_id)): Path<(i32, i32, i32)>,
    Json(payload): Json<UpdateRelationshipRequest>,
) -> AppResult<Json<ApiResponse<CharacterRelationshipDto>>> {
    let r = state
        .characters
        .update_relationship(
            current_user.user_id,
            novel_id,
            character_id,
            rel_id,
            payload,
        )
        .await?;
    Ok(Json(ApiResponse::success("更新角色关系成功", r)))
}

pub async fn delete_relationship(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path((novel_id, character_id, rel_id)): Path<(i32, i32, i32)>,
) -> AppResult<Json<ApiResponse<()>>> {
    state
        .characters
        .delete_relationship(current_user.user_id, novel_id, character_id, rel_id)
        .await?;
    Ok(Json(ApiResponse::message(
        axum::http::StatusCode::OK,
        "删除角色关系成功",
    )))
}
