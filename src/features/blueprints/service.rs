use serde::de::DeserializeOwned;
use tokio::sync::mpsc;
use uuid::Uuid;
use validator::Validate;

use crate::{
    common::error::{AppError, AppResult},
    features::tools::ToolService,
    pkg::ai::{AiService, ChatMessage, StreamEvent, ToolCall},
};

use super::{
    dto::{
        CreateBlueprintRequest, GenerateBlueprintRequest, SendMessageRequest,
        UpdateBlueprintRequest,
    },
    model::{Blueprint, BlueprintDto, ConceptChecklist, ConceptMessage, ConceptMessageDto},
    repository::{BlueprintPatchUpdates, BlueprintRepository, BlueprintUpdates},
};

/// 辅助函数：将 JSON Value 转换为字符串
fn json_to_string(value: serde_json::Value) -> AppResult<String> {
    serde_json::to_string(&value).map_err(|e| AppError::internal(format!("JSON序列化失败: {}", e)))
}

fn clean_str(value: &str) -> Option<&str> {
    let value = value.trim();
    if value.is_empty() { None } else { Some(value) }
}

fn select_novel_name(custom_name: Option<String>, extracted_name: String) -> String {
    custom_name
        .as_deref()
        .and_then(clean_str)
        .or_else(|| clean_str(&extracted_name))
        .unwrap_or("未命名小说")
        .to_string()
}

fn parse_json_response<T: DeserializeOwned>(response: &str) -> AppResult<T> {
    let json = extract_json_candidate(response)
        .ok_or_else(|| AppError::bad_request("AI响应中没有JSON对象"))?;
    serde_json::from_str(json).map_err(|e| AppError::bad_request(format!("JSON解析失败: {}", e)))
}

fn extract_json_candidate(response: &str) -> Option<&str> {
    let trimmed = response.trim();
    for (start, ch) in trimmed.char_indices() {
        if !matches!(ch, '{' | '[') {
            continue;
        }

        let candidate = &trimmed[start..];
        let mut stream =
            serde_json::Deserializer::from_str(candidate).into_iter::<serde_json::Value>();
        if let Some(Ok(_)) = stream.next() {
            let end = stream.byte_offset();
            if end > 0 {
                return Some(candidate[..end].trim());
            }
        }
    }
    None
}

#[derive(Clone)]
pub struct BlueprintService {
    repo: BlueprintRepository,
    ai: AiService,
    tools: ToolService,
}

impl BlueprintService {
    pub fn new(repo: BlueprintRepository, ai: AiService, tools: ToolService) -> Self {
        Self { repo, ai, tools }
    }

    pub async fn create(
        &self,
        novel_id: i32,
        user_id: Uuid,
        req: CreateBlueprintRequest,
    ) -> AppResult<(BlueprintDto, ConceptMessageDto)> {
        self.verify_novel_owner(user_id, novel_id).await?;

        // 创建蓝图
        let blueprint = self.repo.create(novel_id).await?;

        // 生成开场白
        let opener = self.generate_opener().await?;

        // 保存 AI 消息
        let checklist = ConceptChecklist::default();
        let message = self
            .repo
            .create_message(
                blueprint.id,
                "assistant",
                &opener,
                Some(serde_json::to_value(&checklist).unwrap_or_default()),
            )
            .await?;

        // 如果用户提供了初始消息，处理它
        if let Some(initial_msg) = req.initial_message {
            let (_, response_msg) = self
                .send_message(
                    user_id,
                    novel_id,
                    blueprint.id,
                    SendMessageRequest {
                        content: initial_msg,
                    },
                )
                .await?;
            return Ok((blueprint.into(), response_msg));
        }

        Ok((blueprint.into(), message.into()))
    }

    pub async fn get(
        &self,
        user_id: Uuid,
        novel_id: i32,
        blueprint_id: i32,
    ) -> AppResult<BlueprintDto> {
        let blueprint = self
            .find_accessible_blueprint(user_id, novel_id, blueprint_id)
            .await?;
        Ok(blueprint.into())
    }

    pub async fn list_by_novel(
        &self,
        user_id: Uuid,
        novel_id: i32,
    ) -> AppResult<Vec<BlueprintDto>> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let blueprints = self.repo.list_by_novel(novel_id).await?;
        Ok(blueprints.into_iter().map(Into::into).collect())
    }

    /// 构建清单状态（公开方法）
    pub fn build_checklist_from_blueprint(&self, blueprint: &Blueprint) -> ConceptChecklist {
        ConceptChecklist {
            initial_spark: blueprint.initial_spark.is_some(),
            genre: blueprint.genre.is_some(),
            tone: blueprint.tone.is_some(),
            prose_style: blueprint.prose_style.is_some(),
            protagonist: blueprint.protagonist_name.is_some()
                && blueprint.protagonist_drive.is_some()
                && blueprint.protagonist_flaw.is_some(),
            central_conflict: blueprint.central_conflict.is_some(),
            antagonist: blueprint.antagonist.is_some(),
            inciting_incident: blueprint.inciting_incident.is_some(),
            core_theme: blueprint.core_theme.is_some(),
            working_titles: blueprint.working_titles.is_some(),
            expected_chapters: blueprint.expected_chapters.is_some(),
        }
    }

    /// 检查蓝图完成状态
    pub async fn check_completion_status(
        &self,
        user_id: Uuid,
        novel_id: i32,
        blueprint_id: i32,
    ) -> AppResult<super::dto::BlueprintCompletionStatus> {
        let blueprint = self
            .find_accessible_blueprint(user_id, novel_id, blueprint_id)
            .await?;
        let checklist = self.build_checklist_from_blueprint(&blueprint);

        let all_items = [
            ("核心火花", checklist.initial_spark),
            ("类型", checklist.genre),
            ("基调", checklist.tone),
            ("文风笔触", checklist.prose_style),
            ("主角设定", checklist.protagonist),
            ("核心冲突", checklist.central_conflict),
            ("对立面", checklist.antagonist),
            ("催化事件", checklist.inciting_incident),
            ("核心主题", checklist.core_theme),
            ("备选标题", checklist.working_titles),
            ("预期篇幅", checklist.expected_chapters),
        ];

        let completed_items: Vec<String> = all_items
            .iter()
            .filter(|(_, done)| *done)
            .map(|(name, _)| name.to_string())
            .collect();

        let missing_items: Vec<String> = all_items
            .iter()
            .filter(|(_, done)| !*done)
            .map(|(name, _)| name.to_string())
            .collect();

        let total = all_items.len();
        let completed = completed_items.len();
        let percentage = ((completed as f32 / total as f32) * 100.0) as u8;

        Ok(super::dto::BlueprintCompletionStatus {
            is_complete: checklist.is_complete(),
            completion_percentage: percentage,
            completed_items,
            missing_items,
            checklist,
        })
    }

    /// 保存用户消息
    pub async fn save_user_message(
        &self,
        blueprint_id: i32,
        content: &str,
    ) -> AppResult<ConceptMessageDto> {
        let message = self
            .repo
            .create_message(blueprint_id, "user", content, None)
            .await?;
        Ok(message.into())
    }

    /// 保存 AI 消息
    pub async fn save_ai_message(
        &self,
        blueprint_id: i32,
        content: &str,
        checklist: &ConceptChecklist,
    ) -> AppResult<ConceptMessageDto> {
        let message = self
            .repo
            .create_message(
                blueprint_id,
                "assistant",
                content,
                Some(serde_json::to_value(checklist).unwrap_or_default()),
            )
            .await?;
        Ok(message.into())
    }

    /// 解析响应并提取信息
    pub async fn parse_response(
        &self,
        response: &str,
        blueprint: &Blueprint,
    ) -> AppResult<(ConceptChecklist, Option<BlueprintUpdates>)> {
        self.parse_user_response(response, blueprint).await
    }

    /// 更新蓝图
    pub async fn update_blueprint(
        &self,
        blueprint_id: i32,
        updates: BlueprintUpdates,
    ) -> AppResult<BlueprintDto> {
        let blueprint = self.repo.update(blueprint_id, updates).await?;
        Ok(blueprint.into())
    }

    pub async fn update(
        &self,
        user_id: Uuid,
        novel_id: i32,
        blueprint_id: i32,
        req: UpdateBlueprintRequest,
    ) -> AppResult<BlueprintDto> {
        req.validate().map_err(AppError::validation)?;
        if req
            .expected_chapters
            .value()
            .is_some_and(|chapters| *chapters < 1)
        {
            return Err(AppError::bad_request("预期章节数量必须大于 0"));
        }
        self.find_accessible_blueprint(user_id, novel_id, blueprint_id)
            .await?;
        let blueprint = self
            .repo
            .update_patch(
                blueprint_id,
                BlueprintPatchUpdates {
                    title: req.title,
                    initial_spark: req.initial_spark,
                    genre: req.genre,
                    tone: req.tone,
                    prose_style: req.prose_style,
                    protagonist_name: req.protagonist_name,
                    protagonist_drive: req.protagonist_drive,
                    protagonist_flaw: req.protagonist_flaw,
                    central_conflict: req.central_conflict,
                    antagonist: req.antagonist,
                    inciting_incident: req.inciting_incident,
                    core_theme: req.core_theme,
                    working_titles: req.working_titles,
                    expected_chapters: req.expected_chapters,
                    final_blueprint: req.final_blueprint,
                    status: req.status,
                },
            )
            .await?;
        Ok(blueprint.into())
    }

    pub async fn delete(&self, user_id: Uuid, novel_id: i32, blueprint_id: i32) -> AppResult<()> {
        self.find_accessible_blueprint(user_id, novel_id, blueprint_id)
            .await?;
        self.repo.delete(blueprint_id).await
    }

    // ── Concept Dialogue ──

    pub async fn list_messages(
        &self,
        user_id: Uuid,
        novel_id: i32,
        blueprint_id: i32,
    ) -> AppResult<Vec<ConceptMessageDto>> {
        self.verify_access(user_id, novel_id, blueprint_id).await?;
        self.list_messages_internal(blueprint_id).await
    }

    /// 内部使用，跳过权限检查（调用方需先验证权限）
    pub async fn list_messages_internal(
        &self,
        blueprint_id: i32,
    ) -> AppResult<Vec<ConceptMessageDto>> {
        let messages = self.repo.list_messages(blueprint_id).await?;
        Ok(messages.into_iter().map(Into::into).collect())
    }

    pub async fn send_message(
        &self,
        user_id: Uuid,
        novel_id: i32,
        blueprint_id: i32,
        req: SendMessageRequest,
    ) -> AppResult<(ConceptMessageDto, ConceptMessageDto)> {
        let blueprint = self
            .find_accessible_blueprint(user_id, novel_id, blueprint_id)
            .await?;

        let history = self.repo.list_messages(blueprint_id).await?;

        // 保存用户消息
        let user_message = self
            .repo
            .create_message(blueprint_id, "user", &req.content, None)
            .await?;

        let checklist = self.build_checklist_from_blueprint(&blueprint);

        // 构建提示词并发送请求（支持工具调用）
        let response = self
            .process_concept_dialogue(history, checklist, req.content, blueprint_id)
            .await?;

        // 获取更新后的蓝图状态
        let updated_blueprint = self.find_by_id(blueprint_id).await?;
        let updated_checklist = self.build_checklist_from_blueprint(&updated_blueprint);

        // 保存 AI 回复
        let ai_message = self
            .repo
            .create_message(
                blueprint_id,
                "assistant",
                &response,
                Some(serde_json::to_value(&updated_checklist).unwrap_or_default()),
            )
            .await?;

        Ok((user_message.into(), ai_message.into()))
    }

    pub async fn generate_blueprint(
        &self,
        user_id: Uuid,
        novel_id: i32,
        blueprint_id: i32,
        req: GenerateBlueprintRequest,
    ) -> AppResult<BlueprintDto> {
        let blueprint = self
            .find_accessible_blueprint(user_id, novel_id, blueprint_id)
            .await?;
        let checklist = self.build_checklist_from_blueprint(&blueprint);

        if !checklist.is_complete() {
            return Err(AppError::bad_request(
                "清单尚未完成，请继续对话完善所有要素",
            ));
        }

        // 生成最终蓝图
        let final_blueprint = self
            .generate_final_blueprint(&blueprint, req.extra_instructions.as_deref())
            .await?;

        let updated = self
            .repo
            .update(
                blueprint_id,
                BlueprintUpdates {
                    final_blueprint: Some(final_blueprint),
                    status: Some("completed".to_string()),
                    title: blueprint.title,
                    initial_spark: blueprint.initial_spark,
                    genre: blueprint.genre,
                    tone: blueprint.tone,
                    prose_style: blueprint.prose_style,
                    protagonist_name: blueprint.protagonist_name,
                    protagonist_drive: blueprint.protagonist_drive,
                    protagonist_flaw: blueprint.protagonist_flaw,
                    central_conflict: blueprint.central_conflict,
                    antagonist: blueprint.antagonist,
                    inciting_incident: blueprint.inciting_incident,
                    core_theme: blueprint.core_theme,
                    working_titles: blueprint.working_titles,
                    expected_chapters: blueprint.expected_chapters,
                },
            )
            .await?;

        Ok(updated.into())
    }

    /// 获取原始 Blueprint 模型（用于需要 &Blueprint 的内部操作）
    pub async fn get_raw(&self, blueprint_id: i32) -> AppResult<Blueprint> {
        self.find_by_id(blueprint_id).await
    }

    // ── Private helpers ──

    async fn find_by_id(&self, id: i32) -> AppResult<Blueprint> {
        self.repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("蓝图不存在"))
    }

    async fn find_blueprint_in_novel(
        &self,
        blueprint_id: i32,
        novel_id: i32,
    ) -> AppResult<Blueprint> {
        let blueprint = self.find_by_id(blueprint_id).await?;
        if blueprint.novel_id != novel_id {
            return Err(AppError::not_found("蓝图不存在"));
        }
        Ok(blueprint)
    }

    async fn find_accessible_blueprint(
        &self,
        user_id: Uuid,
        novel_id: i32,
        blueprint_id: i32,
    ) -> AppResult<Blueprint> {
        let blueprint = self.find_blueprint_in_novel(blueprint_id, novel_id).await?;
        self.verify_novel_owner(user_id, novel_id).await?;
        Ok(blueprint)
    }

    async fn verify_novel_owner(&self, user_id: Uuid, novel_id: i32) -> AppResult<()> {
        let novel = self
            .repo
            .find_novel_by_id(novel_id)
            .await?
            .ok_or_else(|| AppError::not_found("小说不存在"))?;
        if novel.user_id != user_id {
            return Err(AppError::forbidden("无权操作该小说的蓝图"));
        }
        Ok(())
    }

    /// 验证用户对蓝图的访问权限
    pub async fn verify_access(
        &self,
        user_id: Uuid,
        novel_id: i32,
        blueprint_id: i32,
    ) -> AppResult<()> {
        self.find_accessible_blueprint(user_id, novel_id, blueprint_id)
            .await
            .map(|_| ())
    }

    async fn generate_opener(&self) -> AppResult<String> {
        let system_prompt = include_str!("prompts/concept_dialogue.txt");

        let messages = vec![
            ChatMessage::system(system_prompt),
            ChatMessage::user("开始对话"),
        ];

        let result = self.ai.chat(messages, None, Some(0.8), Some(500)).await?;

        match result {
            crate::pkg::ai::ChatResult::Content(content) => Ok(content),
            _ => Ok(
                "你好！我是文思，你的小说概念构建伙伴。告诉我，你脑海中有什么灵感火花？"
                    .to_string(),
            ),
        }
    }

    async fn process_concept_dialogue(
        &self,
        history: Vec<ConceptMessage>,
        checklist: ConceptChecklist,
        user_input: String,
        blueprint_id: i32,
    ) -> AppResult<String> {
        let system_prompt = include_str!("prompts/concept_dialogue.txt");

        let mut messages = vec![ChatMessage::system(system_prompt)];

        // 添加历史消息
        for msg in history {
            match msg.role.as_str() {
                "user" => messages.push(ChatMessage::user(msg.content)),
                "assistant" => messages.push(ChatMessage::assistant(msg.content)),
                _ => {}
            }
        }

        // 添加当前清单状态
        let checklist_info = format!(
            "\n\n【当前清单状态】\n\
            核心火花: {}\n\
            类型与基调: {}, {}\n\
            文风笔触: {}\n\
            主角: {}\n\
            核心冲突: {}\n\
            对立面: {}\n\
            催化事件: {}\n\
            核心主题: {}\n\
            备选标题: {}\n\
            预期篇幅: {}",
            if checklist.initial_spark {
                "✓"
            } else {
                "○"
            },
            if checklist.genre { "✓" } else { "○" },
            if checklist.tone { "✓" } else { "○" },
            if checklist.prose_style { "✓" } else { "○" },
            if checklist.protagonist { "✓" } else { "○" },
            if checklist.central_conflict {
                "✓"
            } else {
                "○"
            },
            if checklist.antagonist { "✓" } else { "○" },
            if checklist.inciting_incident {
                "✓"
            } else {
                "○"
            },
            if checklist.core_theme { "✓" } else { "○" },
            if checklist.working_titles {
                "✓"
            } else {
                "○"
            },
            if checklist.expected_chapters {
                "✓"
            } else {
                "○"
            },
        );

        messages.push(ChatMessage::user(format!(
            "{}{}",
            user_input, checklist_info
        )));

        // 获取工具定义
        let tools = self.tools.get_definitions().await.ok();

        // 工具调用循环
        loop {
            let result = self
                .ai
                .chat(messages.clone(), tools.clone(), Some(0.7), Some(1000))
                .await?;

            match result {
                crate::pkg::ai::ChatResult::Content(content) => return Ok(content),
                crate::pkg::ai::ChatResult::ToolCalls(tool_calls) => {
                    // 执行工具调用
                    let tool_results = self.execute_tool_calls(&tool_calls, blueprint_id).await?;

                    // 添加 assistant 消息（带 tool_calls）
                    messages.push(ChatMessage::assistant_tool_calls(tool_calls));

                    // 添加 tool 响应消息
                    for (tool_call_id, result) in tool_results {
                        messages.push(ChatMessage::tool(&tool_call_id, result));
                    }
                    // 继续循环，让 AI 基于工具结果继续生成
                }
            }
        }
    }

    /// 执行工具调用
    async fn execute_tool_calls(
        &self,
        tool_calls: &[ToolCall],
        blueprint_id: i32,
    ) -> AppResult<Vec<(String, String)>> {
        let mut results = Vec::new();

        for tc in tool_calls {
            let result = self.execute_single_tool(tc, blueprint_id).await;
            let response = match result {
                Ok(json) => json,
                Err(e) => serde_json::to_string(&serde_json::json!({
                    "success": false,
                    "error": e.to_string()
                }))
                .unwrap_or_else(|_| r#"{"success": false, "error": "未知错误"}"#.to_string()),
            };
            results.push((tc.id.clone(), response));
        }

        Ok(results)
    }

    /// 执行单个工具
    async fn execute_single_tool(
        &self,
        tool_call: &ToolCall,
        blueprint_id: i32,
    ) -> AppResult<String> {
        match tool_call.function.name.as_str() {
            "update_blueprint_field" => {
                self.execute_update_blueprint_field(&tool_call.function.arguments, blueprint_id)
                    .await
            }
            "update_multiple_fields" => {
                self.execute_update_multiple_fields(&tool_call.function.arguments, blueprint_id)
                    .await
            }
            "get_blueprint_status" => self.execute_get_blueprint_status(blueprint_id).await,
            "suggest_next_question" => {
                self.execute_suggest_next_question(&tool_call.function.arguments, blueprint_id)
                    .await
            }
            "set_working_titles" => {
                self.execute_set_working_titles(&tool_call.function.arguments, blueprint_id)
                    .await
            }
            "set_expected_chapters" => {
                self.execute_set_expected_chapters(&tool_call.function.arguments, blueprint_id)
                    .await
            }
            _ => json_to_string(serde_json::json!({
                "success": false,
                "error": format!("未知工具: {}", tool_call.function.name)
            })),
        }
    }

    /// 执行 update_blueprint_field 工具
    async fn execute_update_blueprint_field(
        &self,
        arguments: &str,
        blueprint_id: i32,
    ) -> AppResult<String> {
        #[derive(serde::Deserialize)]
        struct Args {
            field: String,
            value: String,
        }

        let args: Args = serde_json::from_str(arguments)
            .map_err(|e| AppError::bad_request(format!("参数解析失败: {}", e)))?;

        let updates = match args.field.as_str() {
            "initial_spark" => BlueprintUpdates {
                initial_spark: Some(args.value),
                ..Default::default()
            },
            "genre" => BlueprintUpdates {
                genre: Some(args.value),
                ..Default::default()
            },
            "tone" => BlueprintUpdates {
                tone: Some(args.value),
                ..Default::default()
            },
            "prose_style" => BlueprintUpdates {
                prose_style: Some(args.value),
                ..Default::default()
            },
            "protagonist_name" => BlueprintUpdates {
                protagonist_name: Some(args.value),
                ..Default::default()
            },
            "protagonist_drive" => BlueprintUpdates {
                protagonist_drive: Some(args.value),
                ..Default::default()
            },
            "protagonist_flaw" => BlueprintUpdates {
                protagonist_flaw: Some(args.value),
                ..Default::default()
            },
            "central_conflict" => BlueprintUpdates {
                central_conflict: Some(args.value),
                ..Default::default()
            },
            "antagonist" => BlueprintUpdates {
                antagonist: Some(args.value),
                ..Default::default()
            },
            "inciting_incident" => BlueprintUpdates {
                inciting_incident: Some(args.value),
                ..Default::default()
            },
            "core_theme" => BlueprintUpdates {
                core_theme: Some(args.value),
                ..Default::default()
            },
            _ => {
                return json_to_string(serde_json::json!({
                    "success": false,
                    "error": format!("未知字段: {}", args.field)
                }));
            }
        };

        self.repo.update(blueprint_id, updates).await?;

        json_to_string(serde_json::json!({
            "success": true,
            "message": format!("字段 {} 已更新", args.field)
        }))
    }

    /// 执行 update_multiple_fields 工具
    async fn execute_update_multiple_fields(
        &self,
        arguments: &str,
        blueprint_id: i32,
    ) -> AppResult<String> {
        #[derive(serde::Deserialize)]
        struct Args {
            fields: serde_json::Value,
        }

        let args: Args = serde_json::from_str(arguments)
            .map_err(|e| AppError::bad_request(format!("参数解析失败: {}", e)))?;

        let fields = args
            .fields
            .as_object()
            .ok_or_else(|| AppError::bad_request("fields 必须是一个对象"))?;

        let mut updates = BlueprintUpdates::default();
        let mut updated_count = 0;

        for (key, value) in fields {
            let str_value = value.as_str().map(|s| s.to_string());
            let int_value = value.as_i64().map(|i| i as i32);
            let arr_value = value.as_array().map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect::<Vec<String>>()
            });

            match key.as_str() {
                "initial_spark" => {
                    updates.initial_spark = str_value;
                    updated_count += 1;
                }
                "genre" => {
                    updates.genre = str_value;
                    updated_count += 1;
                }
                "tone" => {
                    updates.tone = str_value;
                    updated_count += 1;
                }
                "prose_style" => {
                    updates.prose_style = str_value;
                    updated_count += 1;
                }
                "protagonist_name" => {
                    updates.protagonist_name = str_value;
                    updated_count += 1;
                }
                "protagonist_drive" => {
                    updates.protagonist_drive = str_value;
                    updated_count += 1;
                }
                "protagonist_flaw" => {
                    updates.protagonist_flaw = str_value;
                    updated_count += 1;
                }
                "central_conflict" => {
                    updates.central_conflict = str_value;
                    updated_count += 1;
                }
                "antagonist" => {
                    updates.antagonist = str_value;
                    updated_count += 1;
                }
                "inciting_incident" => {
                    updates.inciting_incident = str_value;
                    updated_count += 1;
                }
                "core_theme" => {
                    updates.core_theme = str_value;
                    updated_count += 1;
                }
                "working_titles" => {
                    updates.working_titles = arr_value;
                    updated_count += 1;
                }
                "expected_chapters" => {
                    updates.expected_chapters = int_value;
                    updated_count += 1;
                }
                _ => {}
            }
        }

        if updated_count > 0 {
            self.repo.update(blueprint_id, updates).await?;
        }

        json_to_string(serde_json::json!({
            "success": true,
            "message": format!("已更新 {} 个字段", updated_count)
        }))
    }

    /// 执行 get_blueprint_status 工具
    async fn execute_get_blueprint_status(&self, blueprint_id: i32) -> AppResult<String> {
        let blueprint = self.find_by_id(blueprint_id).await?;
        let checklist = self.build_checklist_from_blueprint(&blueprint);

        json_to_string(serde_json::json!({
            "success": true,
            "status": blueprint.status,
            "checklist": {
                "initial_spark": checklist.initial_spark,
                "genre": checklist.genre,
                "tone": checklist.tone,
                "prose_style": checklist.prose_style,
                "protagonist": checklist.protagonist,
                "central_conflict": checklist.central_conflict,
                "antagonist": checklist.antagonist,
                "inciting_incident": checklist.inciting_incident,
                "core_theme": checklist.core_theme,
                "working_titles": checklist.working_titles,
                "expected_chapters": checklist.expected_chapters,
                "is_complete": checklist.is_complete()
            }
        }))
    }

    /// 执行 suggest_next_question 工具
    async fn execute_suggest_next_question(
        &self,
        _arguments: &str,
        blueprint_id: i32,
    ) -> AppResult<String> {
        let blueprint = self.find_by_id(blueprint_id).await?;
        let checklist = self.build_checklist_from_blueprint(&blueprint);

        let suggestion = if !checklist.initial_spark {
            "核心火花"
        } else if !checklist.genre {
            "类型"
        } else if !checklist.tone {
            "基调"
        } else if !checklist.prose_style {
            "文风笔触"
        } else if !checklist.protagonist {
            "主角设定"
        } else if !checklist.central_conflict {
            "核心冲突"
        } else if !checklist.antagonist {
            "对立面"
        } else if !checklist.inciting_incident {
            "催化事件"
        } else if !checklist.core_theme {
            "核心主题"
        } else if !checklist.working_titles {
            "备选标题"
        } else if !checklist.expected_chapters {
            "预期篇幅"
        } else {
            "所有要素已完成"
        };

        json_to_string(serde_json::json!({
            "success": true,
            "suggestion": suggestion
        }))
    }

    /// 执行 set_working_titles 工具
    async fn execute_set_working_titles(
        &self,
        arguments: &str,
        blueprint_id: i32,
    ) -> AppResult<String> {
        #[derive(serde::Deserialize)]
        struct Args {
            titles: Vec<String>,
        }

        let args: Args = serde_json::from_str(arguments)
            .map_err(|e| AppError::bad_request(format!("参数解析失败: {}", e)))?;

        let updates = BlueprintUpdates {
            working_titles: Some(args.titles),
            ..Default::default()
        };

        self.repo.update(blueprint_id, updates).await?;

        json_to_string(serde_json::json!({
            "success": true,
            "message": "备选标题已设置"
        }))
    }

    /// 执行 set_expected_chapters 工具
    async fn execute_set_expected_chapters(
        &self,
        arguments: &str,
        blueprint_id: i32,
    ) -> AppResult<String> {
        #[derive(serde::Deserialize)]
        struct Args {
            chapters: i32,
        }

        let args: Args = serde_json::from_str(arguments)
            .map_err(|e| AppError::bad_request(format!("参数解析失败: {}", e)))?;

        let updates = BlueprintUpdates {
            expected_chapters: Some(args.chapters),
            ..Default::default()
        };

        self.repo.update(blueprint_id, updates).await?;

        json_to_string(serde_json::json!({
            "success": true,
            "message": format!("预期篇幅已设置为 {} 章", args.chapters)
        }))
    }

    /// 流式处理概念对话
    pub async fn process_concept_dialogue_stream(
        &self,
        history: Vec<ConceptMessage>,
        checklist: ConceptChecklist,
        user_input: String,
    ) -> AppResult<mpsc::Receiver<AppResult<String>>> {
        let system_prompt = include_str!("prompts/concept_dialogue.txt");
        let ai = self.ai.clone();

        let mut messages = vec![ChatMessage::system(system_prompt)];

        // 添加历史消息
        for msg in history {
            match msg.role.as_str() {
                "user" => messages.push(ChatMessage::user(msg.content)),
                "assistant" => messages.push(ChatMessage::assistant(msg.content)),
                _ => {}
            }
        }

        // 添加当前清单状态
        let checklist_info = format!(
            "\n\n【当前清单状态】\n\
            核心火花: {}\n\
            类型与基调: {}, {}\n\
            文风笔触: {}\n\
            主角: {}\n\
            核心冲突: {}\n\
            对立面: {}\n\
            催化事件: {}\n\
            核心主题: {}\n\
            备选标题: {}\n\
            预期篇幅: {}",
            if checklist.initial_spark {
                "✓"
            } else {
                "○"
            },
            if checklist.genre { "✓" } else { "○" },
            if checklist.tone { "✓" } else { "○" },
            if checklist.prose_style { "✓" } else { "○" },
            if checklist.protagonist { "✓" } else { "○" },
            if checklist.central_conflict {
                "✓"
            } else {
                "○"
            },
            if checklist.antagonist { "✓" } else { "○" },
            if checklist.inciting_incident {
                "✓"
            } else {
                "○"
            },
            if checklist.core_theme { "✓" } else { "○" },
            if checklist.working_titles {
                "✓"
            } else {
                "○"
            },
            if checklist.expected_chapters {
                "✓"
            } else {
                "○"
            },
        );

        messages.push(ChatMessage::user(format!(
            "{}{}",
            user_input, checklist_info
        )));

        let stream_rx = ai
            .chat_stream(messages, None, Some(0.7), Some(1000))
            .await?;

        let (tx, rx) = mpsc::channel(16);

        tokio::spawn(async move {
            let mut full_content = String::new();
            let mut rx = stream_rx;

            while let Some(result) = rx.recv().await {
                match result {
                    Ok(StreamEvent::Delta(text)) => {
                        full_content.push_str(&text);
                        if tx.send(Ok(text)).await.is_err() {
                            return;
                        }
                    }
                    Ok(StreamEvent::Done) => {
                        if full_content.is_empty() {
                            let _ = tx.send(Ok("请继续描述你的想法...".to_string())).await;
                        }
                        return;
                    }
                    Ok(StreamEvent::ToolCalls(tool_calls)) => {
                        if !tool_calls.is_empty() {
                            tracing::debug!(
                                tool_call_count = tool_calls.len(),
                                "ignored unexpected stream tool calls"
                            );
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(Err(e)).await;
                        return;
                    }
                }
            }
        });

        Ok(rx)
    }

    async fn parse_user_response(
        &self,
        response: &str,
        blueprint: &Blueprint,
    ) -> AppResult<(ConceptChecklist, Option<BlueprintUpdates>)> {
        let system_prompt = include_str!("prompts/info_extraction.txt");

        let current_state = format!(
            "当前已收集的信息：\n\
            核心火花：{}\n\
            类型：{}\n\
            基调：{}\n\
            文风：{}\n\
            主角名称：{}\n\
            主角驱动力：{}\n\
            主角缺陷：{}\n\
            核心冲突：{}\n\
            对立面：{}\n\
            催化事件：{}\n\
            核心主题：{}\n\
            备选标题：{:?}\n\
            预期篇幅：{}",
            blueprint.initial_spark.as_deref().unwrap_or("未设定"),
            blueprint.genre.as_deref().unwrap_or("未设定"),
            blueprint.tone.as_deref().unwrap_or("未设定"),
            blueprint.prose_style.as_deref().unwrap_or("未设定"),
            blueprint.protagonist_name.as_deref().unwrap_or("未设定"),
            blueprint.protagonist_drive.as_deref().unwrap_or("未设定"),
            blueprint.protagonist_flaw.as_deref().unwrap_or("未设定"),
            blueprint.central_conflict.as_deref().unwrap_or("未设定"),
            blueprint.antagonist.as_deref().unwrap_or("未设定"),
            blueprint.inciting_incident.as_deref().unwrap_or("未设定"),
            blueprint.core_theme.as_deref().unwrap_or("未设定"),
            blueprint.working_titles,
            blueprint.expected_chapters.unwrap_or(0),
        );

        let messages = vec![
            ChatMessage::system(system_prompt),
            ChatMessage::user(format!("用户回答：{}\n\n{}", response, current_state)),
        ];

        let result = self.ai.chat(messages, None, Some(0.3), Some(1000)).await?;

        let content = match result {
            crate::pkg::ai::ChatResult::Content(c) => c,
            _ => return Ok((self.build_checklist_from_blueprint(blueprint), None)),
        };

        let extracted: serde_json::Value = match parse_json_response(&content) {
            Ok(v) => v,
            Err(_) => return Ok((self.build_checklist_from_blueprint(blueprint), None)),
        };

        let mut updates = BlueprintUpdates {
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
            final_blueprint: None,
            status: None,
        };

        let mut has_updates = false;

        if let Some(v) = extracted.get("initial_spark").and_then(|v| v.as_str()) {
            updates.initial_spark = Some(v.to_string());
            has_updates = true;
        }
        if let Some(v) = extracted.get("genre").and_then(|v| v.as_str()) {
            updates.genre = Some(v.to_string());
            has_updates = true;
        }
        if let Some(v) = extracted.get("tone").and_then(|v| v.as_str()) {
            updates.tone = Some(v.to_string());
            has_updates = true;
        }
        if let Some(v) = extracted.get("prose_style").and_then(|v| v.as_str()) {
            updates.prose_style = Some(v.to_string());
            has_updates = true;
        }
        if let Some(v) = extracted.get("protagonist_name").and_then(|v| v.as_str()) {
            updates.protagonist_name = Some(v.to_string());
            has_updates = true;
        }
        if let Some(v) = extracted.get("protagonist_drive").and_then(|v| v.as_str()) {
            updates.protagonist_drive = Some(v.to_string());
            has_updates = true;
        }
        if let Some(v) = extracted.get("protagonist_flaw").and_then(|v| v.as_str()) {
            updates.protagonist_flaw = Some(v.to_string());
            has_updates = true;
        }
        if let Some(v) = extracted.get("central_conflict").and_then(|v| v.as_str()) {
            updates.central_conflict = Some(v.to_string());
            has_updates = true;
        }
        if let Some(v) = extracted.get("antagonist").and_then(|v| v.as_str()) {
            updates.antagonist = Some(v.to_string());
            has_updates = true;
        }
        if let Some(v) = extracted.get("inciting_incident").and_then(|v| v.as_str()) {
            updates.inciting_incident = Some(v.to_string());
            has_updates = true;
        }
        if let Some(v) = extracted.get("core_theme").and_then(|v| v.as_str()) {
            updates.core_theme = Some(v.to_string());
            has_updates = true;
        }
        if let Some(arr) = extracted.get("working_titles").and_then(|v| v.as_array()) {
            let titles: Vec<String> = arr
                .iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect();
            if !titles.is_empty() {
                updates.working_titles = Some(titles);
                has_updates = true;
            }
        }
        if let Some(v) = extracted.get("expected_chapters").and_then(|v| v.as_i64()) {
            updates.expected_chapters = Some(v as i32);
            has_updates = true;
        }

        // 构建更新后的清单
        let updated_checklist = ConceptChecklist {
            initial_spark: updates.initial_spark.is_some() || blueprint.initial_spark.is_some(),
            genre: updates.genre.is_some() || blueprint.genre.is_some(),
            tone: updates.tone.is_some() || blueprint.tone.is_some(),
            prose_style: updates.prose_style.is_some() || blueprint.prose_style.is_some(),
            protagonist: (updates.protagonist_name.is_some()
                || blueprint.protagonist_name.is_some())
                && (updates.protagonist_drive.is_some() || blueprint.protagonist_drive.is_some())
                && (updates.protagonist_flaw.is_some() || blueprint.protagonist_flaw.is_some()),
            central_conflict: updates.central_conflict.is_some()
                || blueprint.central_conflict.is_some(),
            antagonist: updates.antagonist.is_some() || blueprint.antagonist.is_some(),
            inciting_incident: updates.inciting_incident.is_some()
                || blueprint.inciting_incident.is_some(),
            core_theme: updates.core_theme.is_some() || blueprint.core_theme.is_some(),
            working_titles: updates.working_titles.is_some() || blueprint.working_titles.is_some(),
            expected_chapters: updates.expected_chapters.is_some()
                || blueprint.expected_chapters.is_some(),
        };

        Ok((
            updated_checklist,
            if has_updates { Some(updates) } else { None },
        ))
    }

    async fn generate_final_blueprint(
        &self,
        blueprint: &Blueprint,
        extra_instructions: Option<&str>,
    ) -> AppResult<String> {
        let system_prompt = include_str!("prompts/blueprint_generation.txt");
        let extra_instructions = extra_instructions
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("无");

        let user_content = format!(
            "请根据以下信息生成完整的小说概念蓝图：\n\
            \n核心火花：{}\n\
            \n类型：{}\n\
            \n基调：{}\n\
            \n文风：{}\n\
            \n主角：{}（驱动力：{}，缺陷：{}）\n\
            \n核心冲突：{}\n\
            \n对立面：{}\n\
            \n催化事件：{}\n\
            \n核心主题：{}\n\
            \n备选标题：{:?}\n\
            \n预期篇幅：{}章\n\
            \n额外指令：{}",
            blueprint.initial_spark.as_deref().unwrap_or("未设定"),
            blueprint.genre.as_deref().unwrap_or("未设定"),
            blueprint.tone.as_deref().unwrap_or("未设定"),
            blueprint.prose_style.as_deref().unwrap_or("未设定"),
            blueprint.protagonist_name.as_deref().unwrap_or("未设定"),
            blueprint.protagonist_drive.as_deref().unwrap_or("未设定"),
            blueprint.protagonist_flaw.as_deref().unwrap_or("未设定"),
            blueprint.central_conflict.as_deref().unwrap_or("未设定"),
            blueprint.antagonist.as_deref().unwrap_or("未设定"),
            blueprint.inciting_incident.as_deref().unwrap_or("未设定"),
            blueprint.core_theme.as_deref().unwrap_or("未设定"),
            blueprint.working_titles,
            blueprint.expected_chapters.unwrap_or(0),
            extra_instructions,
        );

        let messages = vec![
            ChatMessage::system(system_prompt),
            ChatMessage::user(user_content),
        ];

        let result = self.ai.chat(messages, None, Some(0.6), Some(3000)).await?;

        match result {
            crate::pkg::ai::ChatResult::Content(content) => Ok(content),
            _ => Ok("蓝图生成失败，请重试".to_string()),
        }
    }

    /// 流式生成最终蓝图
    pub async fn generate_final_blueprint_stream(
        &self,
        blueprint: &Blueprint,
    ) -> AppResult<mpsc::Receiver<AppResult<String>>> {
        let system_prompt = include_str!("prompts/blueprint_generation.txt");
        let ai = self.ai.clone();

        let user_content = format!(
            "请根据以下信息生成完整的小说概念蓝图：\n\
            \n核心火花：{}\n\
            \n类型：{}\n\
            \n基调：{}\n\
            \n文风：{}\n\
            \n主角：{}（驱动力：{}，缺陷：{}）\n\
            \n核心冲突：{}\n\
            \n对立面：{}\n\
            \n催化事件：{}\n\
            \n核心主题：{}\n\
            \n备选标题：{:?}\n\
            \n预期篇幅：{}章",
            blueprint.initial_spark.as_deref().unwrap_or("未设定"),
            blueprint.genre.as_deref().unwrap_or("未设定"),
            blueprint.tone.as_deref().unwrap_or("未设定"),
            blueprint.prose_style.as_deref().unwrap_or("未设定"),
            blueprint.protagonist_name.as_deref().unwrap_or("未设定"),
            blueprint.protagonist_drive.as_deref().unwrap_or("未设定"),
            blueprint.protagonist_flaw.as_deref().unwrap_or("未设定"),
            blueprint.central_conflict.as_deref().unwrap_or("未设定"),
            blueprint.antagonist.as_deref().unwrap_or("未设定"),
            blueprint.inciting_incident.as_deref().unwrap_or("未设定"),
            blueprint.core_theme.as_deref().unwrap_or("未设定"),
            blueprint.working_titles,
            blueprint.expected_chapters.unwrap_or(0),
        );

        let messages = vec![
            ChatMessage::system(system_prompt),
            ChatMessage::user(user_content),
        ];

        let stream_rx = ai
            .chat_stream(messages, None, Some(0.6), Some(3000))
            .await?;

        let (tx, rx) = mpsc::channel(16);

        tokio::spawn(async move {
            let mut full_content = String::new();
            let mut rx = stream_rx;

            while let Some(result) = rx.recv().await {
                match result {
                    Ok(StreamEvent::Delta(text)) => {
                        full_content.push_str(&text);
                        if tx.send(Ok(text)).await.is_err() {
                            return;
                        }
                    }
                    Ok(StreamEvent::Done) => {
                        if full_content.is_empty() {
                            let _ = tx.send(Ok("蓝图生成失败，请重试".to_string())).await;
                        }
                        return;
                    }
                    Ok(StreamEvent::ToolCalls(tool_calls)) => {
                        if !tool_calls.is_empty() {
                            tracing::debug!(
                                tool_call_count = tool_calls.len(),
                                "ignored unexpected stream tool calls"
                            );
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(Err(e)).await;
                        return;
                    }
                }
            }
        });

        Ok(rx)
    }

    /// 流式将蓝图应用到小说
    pub async fn apply_to_novel_stream(
        &self,
        user_id: Uuid,
        novel_id: i32,
        blueprint_id: i32,
        req: super::dto::ApplyToNovelRequest,
    ) -> AppResult<mpsc::Receiver<super::dto::ApplyProgressEvent>> {
        let blueprint = self
            .find_accessible_blueprint(user_id, novel_id, blueprint_id)
            .await?;

        // 检查蓝图是否已完成
        if blueprint.status != "completed" {
            return Err(AppError::bad_request(
                "蓝图尚未完成，请先完成概念对话并生成蓝图",
            ));
        }

        // 获取关联的小说
        let novel = self
            .repo
            .find_novel_by_id(blueprint.novel_id)
            .await?
            .ok_or_else(|| AppError::not_found("关联的小说不存在"))?;

        // 获取对话历史
        let messages = self.repo.list_messages(blueprint_id).await?;

        let (tx, rx) = mpsc::channel(16);
        let repo = self.repo.clone();
        let ai = self.ai.clone();
        let custom_name = req.custom_name;

        tokio::spawn(async move {
            // 发送开始事件
            let _ = tx
                .send(super::dto::ApplyProgressEvent::Started {
                    blueprint_id,
                    novel_id: novel.id,
                })
                .await;

            // 构建提示词
            let system_prompt = include_str!("prompts/apply_to_novel.txt");

            let dialogue_history = messages
                .iter()
                .map(|m| format!("【{}】{}", m.role, m.content))
                .collect::<Vec<_>>()
                .join("\n\n");

            let blueprint_info = format!(
                "## 蓝图结构化数据\n\
                - 核心火花：{}\n\
                - 类型：{}\n\
                - 基调：{}\n\
                - 文风：{}\n\
                - 主角：{}（驱动力：{}，缺陷：{}）\n\
                - 核心冲突：{}\n\
                - 对立面：{}\n\
                - 催化事件：{}\n\
                - 核心主题：{}\n\
                - 备选标题：{:?}\n\
                - 预期篇幅：{}章",
                blueprint.initial_spark.as_deref().unwrap_or("未设定"),
                blueprint.genre.as_deref().unwrap_or("未设定"),
                blueprint.tone.as_deref().unwrap_or("未设定"),
                blueprint.prose_style.as_deref().unwrap_or("未设定"),
                blueprint.protagonist_name.as_deref().unwrap_or("未设定"),
                blueprint.protagonist_drive.as_deref().unwrap_or("未设定"),
                blueprint.protagonist_flaw.as_deref().unwrap_or("未设定"),
                blueprint.central_conflict.as_deref().unwrap_or("未设定"),
                blueprint.antagonist.as_deref().unwrap_or("未设定"),
                blueprint.inciting_incident.as_deref().unwrap_or("未设定"),
                blueprint.core_theme.as_deref().unwrap_or("未设定"),
                blueprint.working_titles,
                blueprint.expected_chapters.unwrap_or(0),
            );

            let user_content = format!(
                "## 概念对话记录\n\n{}\n\n{}\n\n请根据以上信息提取小说基本信息，返回JSON格式。",
                dialogue_history, blueprint_info
            );

            let chat_messages = vec![
                ChatMessage::system(system_prompt),
                ChatMessage::user(user_content),
            ];

            // 发送处理中事件
            let _ = tx
                .send(super::dto::ApplyProgressEvent::Processing {
                    progress: 10,
                    message: "正在分析对话记录和蓝图信息...".to_string(),
                })
                .await;

            // 调用AI流式处理
            let stream_result = ai
                .chat_stream(chat_messages, None, Some(0.3), Some(2000))
                .await;

            let mut stream_rx = match stream_result {
                Ok(rx) => rx,
                Err(e) => {
                    let _ = tx
                        .send(super::dto::ApplyProgressEvent::Error {
                            message: format!("AI调用失败: {}", e),
                        })
                        .await;
                    return;
                }
            };

            let mut full_response = String::new();
            let mut progress = 20u8;

            while let Some(result) = stream_rx.recv().await {
                match result {
                    Ok(StreamEvent::Delta(text)) => {
                        full_response.push_str(&text);
                        // 更新进度
                        progress = std::cmp::min(progress + 1, 70);
                        let _ = tx
                            .send(super::dto::ApplyProgressEvent::Processing {
                                progress,
                                message: "AI正在提取小说信息...".to_string(),
                            })
                            .await;
                    }
                    Ok(StreamEvent::Done) => break,
                    Ok(StreamEvent::ToolCalls(tool_calls)) => {
                        if !tool_calls.is_empty() {
                            tracing::debug!(
                                tool_call_count = tool_calls.len(),
                                "ignored unexpected stream tool calls"
                            );
                        }
                    }
                    Err(e) => {
                        let _ = tx
                            .send(super::dto::ApplyProgressEvent::Error {
                                message: format!("AI处理失败: {}", e),
                            })
                            .await;
                        return;
                    }
                }
            }

            // 发送解析事件
            let _ = tx
                .send(super::dto::ApplyProgressEvent::Parsing { progress: 75 })
                .await;

            // 解析JSON响应
            let extracted_info: super::dto::ExtractedNovelInfo =
                match Self::parse_novel_info(&full_response) {
                    Ok(info) => info,
                    Err(e) => {
                        let _ = tx
                            .send(super::dto::ApplyProgressEvent::Error {
                                message: format!("解析AI响应失败: {}", e),
                            })
                            .await;
                        return;
                    }
                };

            // 发送保存事件
            let _ = tx
                .send(super::dto::ApplyProgressEvent::Saving { progress: 85 })
                .await;

            let final_name = select_novel_name(custom_name, extracted_info.name);

            // 更新小说
            let updated_novel = match repo
                .update_novel_from_blueprint(
                    novel.id,
                    Some(&final_name),
                    Some(&extracted_info.description),
                    Some(&extracted_info.genre),
                    Some(&extracted_info.topic),
                    Some(&extracted_info.worldview),
                    Some(&extracted_info.outline),
                    Some(extracted_info.total_chapters),
                )
                .await
            {
                Ok(n) => n,
                Err(e) => {
                    let _ = tx
                        .send(super::dto::ApplyProgressEvent::Error {
                            message: format!("保存失败: {}", e),
                        })
                        .await;
                    return;
                }
            };

            // 发送完成事件
            let _ = tx
                .send(super::dto::ApplyProgressEvent::Completed {
                    progress: 100,
                    result: super::dto::ApplyToNovelResult {
                        novel_id: updated_novel.id,
                        novel_name: updated_novel.name,
                        genre: extracted_info.genre,
                        total_chapters: extracted_info.total_chapters,
                        protagonist_name: extracted_info.protagonist_name,
                        updated_fields: vec![
                            "name".to_string(),
                            "description".to_string(),
                            "genre".to_string(),
                            "topic".to_string(),
                            "worldview".to_string(),
                            "outline".to_string(),
                            "total_chapters".to_string(),
                        ],
                    },
                })
                .await;
        });

        Ok(rx)
    }

    /// 解析AI返回的小说信息JSON
    fn parse_novel_info(response: &str) -> AppResult<super::dto::ExtractedNovelInfo> {
        parse_json_response(response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn novel_info_json() -> &'static str {
        r#"{
            "name": "测试小说",
            "description": "简介",
            "genre": "都市奇幻",
            "topic": "成长",
            "worldview": "现代都市存在隐秘超凡体系",
            "outline": "主角逐步揭开城市秘密",
            "total_chapters": 30,
            "protagonist_name": "林川",
            "protagonist_description": "谨慎但有行动力"
        }"#
    }

    #[test]
    fn parses_novel_info_from_fenced_json() {
        let response = format!("```json\n{}\n```", novel_info_json());

        let info = BlueprintService::parse_novel_info(&response).expect("json should parse");

        assert_eq!(info.name, "测试小说");
        assert_eq!(info.total_chapters, 30);
    }

    #[test]
    fn parses_novel_info_after_non_json_bracket_prefix() {
        let response = format!("[INFO] extracted fields: {}", novel_info_json());

        let info = BlueprintService::parse_novel_info(&response).expect("json should parse");

        assert_eq!(info.genre, "都市奇幻");
        assert_eq!(info.protagonist_name, "林川");
    }

    #[test]
    fn extracts_first_valid_json_candidate() {
        assert_eq!(
            extract_json_candidate("[INFO] {\"ok\": true} trailing"),
            Some("{\"ok\": true}")
        );
    }

    #[test]
    fn select_novel_name_trims_custom_name() {
        assert_eq!(
            select_novel_name(Some("  自定义书名  ".to_string()), "AI书名".to_string()),
            "自定义书名"
        );
    }

    #[test]
    fn select_novel_name_ignores_blank_custom_name() {
        assert_eq!(
            select_novel_name(Some("   ".to_string()), "  AI书名  ".to_string()),
            "AI书名"
        );
    }
}
