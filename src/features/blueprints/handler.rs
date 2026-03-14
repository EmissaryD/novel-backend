use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
    response::{
        IntoResponse,
        sse::{Event, KeepAlive, Sse},
    },
};
use futures::TryStreamExt;

use crate::{
    common::{error::AppResult, extractor::CurrentUser, response::ApiResponse},
    state::AppState,
};

use super::{
    dto::{
        CreateBlueprintRequest, GenerateBlueprintRequest, SendMessageRequest,
        UpdateBlueprintRequest,
    },
    model::{BlueprintDto, ConceptMessageDto},
};

pub async fn create(
    State(state): State<Arc<AppState>>,
    current_user: CurrentUser,
    Path(novel_id): Path<i32>,
    Json(payload): Json<CreateBlueprintRequest>,
) -> AppResult<Json<ApiResponse<(BlueprintDto, ConceptMessageDto)>>> {
    let blueprint = state
        .blueprints
        .create(novel_id, current_user.user_id, payload)
        .await?;
    Ok(Json(ApiResponse::created("创建蓝图成功", blueprint)))
}

pub async fn get(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    Path(blueprint_id): Path<i32>,
) -> AppResult<Json<ApiResponse<BlueprintDto>>> {
    let blueprint = state.blueprints.get(blueprint_id).await?;
    Ok(Json(ApiResponse::success("获取蓝图成功", blueprint)))
}

pub async fn list_by_novel(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    Path(novel_id): Path<i32>,
) -> AppResult<Json<ApiResponse<Vec<BlueprintDto>>>> {
    let blueprints = state.blueprints.list_by_novel(novel_id).await?;
    Ok(Json(ApiResponse::success("获取蓝图列表成功", blueprints)))
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    Path(blueprint_id): Path<i32>,
    Json(payload): Json<UpdateBlueprintRequest>,
) -> AppResult<Json<ApiResponse<BlueprintDto>>> {
    let blueprint = state.blueprints.update(blueprint_id, payload).await?;
    Ok(Json(ApiResponse::success("更新蓝图成功", blueprint)))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    Path(blueprint_id): Path<i32>,
) -> AppResult<Json<ApiResponse<()>>> {
    state.blueprints.delete(blueprint_id).await?;
    Ok(Json(ApiResponse::message(
        axum::http::StatusCode::OK,
        "删除蓝图成功",
    )))
}

// ── Concept Dialogue ──

pub async fn list_messages(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    Path(blueprint_id): Path<i32>,
) -> AppResult<Json<ApiResponse<Vec<ConceptMessageDto>>>> {
    let messages = state.blueprints.list_messages(blueprint_id).await?;
    Ok(Json(ApiResponse::success("获取对话消息成功", messages)))
}

pub async fn send_message(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    Path(blueprint_id): Path<i32>,
    Json(payload): Json<SendMessageRequest>,
) -> AppResult<Json<ApiResponse<(ConceptMessageDto, ConceptMessageDto)>>> {
    let messages = state.blueprints.send_message(blueprint_id, payload).await?;
    Ok(Json(ApiResponse::success("发送消息成功", messages)))
}

/// 流式发送消息（SSE）
pub async fn send_message_stream(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    Path(blueprint_id): Path<i32>,
    Json(payload): Json<SendMessageRequest>,
) -> AppResult<impl IntoResponse> {
    // 先保存用户消息
    let _ = state
        .blueprints
        .save_user_message(blueprint_id, &payload.content)
        .await;

    let content = payload.content;

    let stream = async_stream::try_stream! {
        // 在stream内部获取数据，避免clone大对象
        let (history, checklist, blueprint) = async {
            let bp = state.blueprints.get_raw(blueprint_id).await?;
            let hist = state.blueprints.list_messages(blueprint_id).await?.iter().map(|m| m.into()).collect();
            let chk = state.blueprints.build_checklist_from_blueprint(&bp);
            AppResult::Ok((hist, chk, bp))
        }.await.map_err(|e| -> Box<dyn std::error::Error + Send + Sync> { e.to_string().into() })?;

        // 获取流式响应
        let mut stream_rx = state.blueprints
            .process_concept_dialogue_stream(history, checklist, content)
            .await
            .map_err(|e| -> Box<dyn std::error::Error + Send + Sync> { e.to_string().into() })?;

        let mut full_response = String::new();

        while let Some(result) = stream_rx.recv().await {
            match result {
                Ok(text) => {
                    full_response.push_str(&text);
                    yield Event::default().data(&text);
                }
                Err(e) => {
                    yield Event::default().data(format!("{{\"error\": \"{}\"}}", e));
                    return;
                }
            }
        }

        // 解析并更新蓝图
        let (updated_checklist, blueprint_updates) = state.blueprints
            .parse_response(&full_response, &blueprint)
            .await
            .unwrap_or_else(|_| (state.blueprints.build_checklist_from_blueprint(&blueprint), None));

        // 保存 AI 消息
        let _ = state.blueprints
            .save_ai_message(blueprint_id, &full_response, &updated_checklist)
            .await;

        // 更新蓝图
        if let Some(updates) = blueprint_updates {
            let _ = state.blueprints.update_blueprint(blueprint_id, updates).await;
        }

        yield Event::default().data("[DONE]");
    };

    Ok(Sse::new(stream.map_err(|e: axum::BoxError| e)).keep_alive(KeepAlive::default()))
}

pub async fn generate_blueprint(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    Path(blueprint_id): Path<i32>,
    Json(payload): Json<GenerateBlueprintRequest>,
) -> AppResult<Json<ApiResponse<BlueprintDto>>> {
    let blueprint = state
        .blueprints
        .generate_blueprint(blueprint_id, payload)
        .await?;
    Ok(Json(ApiResponse::success("生成蓝图成功", blueprint)))
}

/// 流式生成蓝图（SSE）
pub async fn generate_blueprint_stream(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    Path(blueprint_id): Path<i32>,
) -> AppResult<impl IntoResponse> {
    let stream = async_stream::try_stream! {
        // 获取原始蓝图并检查清单是否完成
        let blueprint = state.blueprints.get_raw(blueprint_id).await
            .map_err(|e| -> Box<dyn std::error::Error + Send + Sync> { e.to_string().into() })?;

        let checklist = state.blueprints.build_checklist_from_blueprint(&blueprint);

        if !checklist.is_complete() {
            yield Event::default().data("{\"error\": \"清单尚未完成，请继续对话完善所有要素\"}");
            return;
        }

        let mut stream_rx = state.blueprints.generate_final_blueprint_stream(&blueprint).await
            .map_err(|e| -> Box<dyn std::error::Error + Send + Sync> { e.to_string().into() })?;

        let mut full_response = String::new();

        while let Some(result) = stream_rx.recv().await {
            match result {
                Ok(text) => {
                    full_response.push_str(&text);
                    yield Event::default().data(&text);
                }
                Err(e) => {
                    yield Event::default().data(format!("{{\"error\": \"{}\"}}", e));
                    return;
                }
            }
        }

        // 更新蓝图状态
        let _ = state.blueprints
            .update_blueprint(
                blueprint_id,
                super::repository::BlueprintUpdates {
                    final_blueprint: Some(full_response),
                    status: Some("completed".to_string()),
                    title: None,
                    initial_spark: None,
                    genre: None,
                    tone: None,
                    prose_style: None,
                    protagonist_name: None,
                    protagonist_drive: None,
                    protagonist_flaw: None,
                    central_conflict: None,
                    antagonist: None,
                    inciting_incident: None,
                    core_theme: None,
                    working_titles: None,
                    expected_chapters: None,
                },
            )
            .await;

        yield Event::default().data("[DONE]");
    };

    Ok(Sse::new(stream.map_err(|e: axum::BoxError| e)).keep_alive(KeepAlive::default()))
}

/// 将蓝图应用到小说（流式SSE）
pub async fn apply_blueprint_to_novel(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    Path(blueprint_id): Path<i32>,
    Json(payload): Json<super::dto::ApplyToNovelRequest>,
) -> AppResult<impl IntoResponse> {
    let stream_rx = state
        .blueprints
        .apply_to_novel_stream(blueprint_id, payload)
        .await?;

    let stream = async_stream::try_stream! {
        let mut rx = stream_rx;

        while let Some(event) = rx.recv().await {
            let json = serde_json::to_string(&event)
                .unwrap_or_else(|_| r#"{"type":"Error","message":"序列化失败"}"#.to_string());
            yield Event::default().data(&json);
        }

        yield Event::default().data("[DONE]");
    };

    Ok(Sse::new(stream.map_err(|e: axum::BoxError| e)).keep_alive(KeepAlive::default()))
}

/// 检查蓝图完成状态
pub async fn check_completion_status(
    State(state): State<Arc<AppState>>,
    _current_user: CurrentUser,
    Path(blueprint_id): Path<i32>,
) -> AppResult<Json<ApiResponse<super::dto::BlueprintCompletionStatus>>> {
    let status = state
        .blueprints
        .check_completion_status(blueprint_id)
        .await?;
    Ok(Json(ApiResponse::success("获取蓝图完成状态成功", status)))
}
