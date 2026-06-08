use crate::{
    common::error::{AppError, AppResult},
    pkg::ai::ToolDefinition,
};
use validator::Validate;

use super::{
    dto::{CreateToolRequest, UpdateToolRequest},
    model::AiToolDto,
    repository::ToolRepository,
};

#[derive(Clone)]
pub struct ToolService {
    repo: ToolRepository,
}

impl ToolService {
    pub fn new(repo: ToolRepository) -> Self {
        Self { repo }
    }

    /// 获取所有工具列表
    pub async fn list(&self) -> AppResult<Vec<AiToolDto>> {
        let tools = self.repo.list().await?;
        Ok(tools.into_iter().map(Into::into).collect())
    }

    /// 获取启用的工具列表
    pub async fn list_enabled(&self) -> AppResult<Vec<AiToolDto>> {
        let tools = self.repo.list_enabled().await?;
        Ok(tools.into_iter().map(Into::into).collect())
    }

    /// 获取单个工具
    pub async fn get(&self, tool_id: i32) -> AppResult<AiToolDto> {
        let tool = self
            .repo
            .find_by_id(tool_id)
            .await?
            .ok_or_else(|| AppError::not_found("工具不存在"))?;
        Ok(tool.into())
    }

    /// 创建自定义工具
    pub async fn create(&self, req: CreateToolRequest) -> AppResult<AiToolDto> {
        req.validate().map_err(AppError::validation)?;

        // 检查名称是否已存在
        if self.repo.find_by_name(&req.name).await?.is_some() {
            return Err(AppError::bad_request("工具名称已存在"));
        }

        // 验证 parameters 是否为有效的 JSON Schema
        if !req.parameters.is_object() {
            return Err(AppError::bad_request("parameters 必须是有效的 JSON 对象"));
        }

        let tool = self
            .repo
            .create(&req.name, &req.description, req.parameters)
            .await?;
        Ok(tool.into())
    }

    /// 更新工具
    pub async fn update(&self, tool_id: i32, req: UpdateToolRequest) -> AppResult<AiToolDto> {
        req.validate().map_err(AppError::validation)?;

        // 检查工具是否存在
        let existing = self
            .repo
            .find_by_id(tool_id)
            .await?
            .ok_or_else(|| AppError::not_found("工具不存在"))?;
        if existing.is_builtin {
            return Err(AppError::forbidden("内置工具不可修改"));
        }

        // 验证 parameters（如果提供）
        if let Some(ref params) = req.parameters {
            if !params.is_object() {
                return Err(AppError::bad_request("parameters 必须是有效的 JSON 对象"));
            }
        }

        let tool = self
            .repo
            .update(tool_id, req.description, req.parameters, req.is_enabled)
            .await?;
        Ok(tool.into())
    }

    /// 删除工具
    pub async fn delete(&self, tool_id: i32) -> AppResult<()> {
        let existing = self
            .repo
            .find_by_id(tool_id)
            .await?
            .ok_or_else(|| AppError::not_found("工具不存在"))?;
        if existing.is_builtin {
            return Err(AppError::forbidden("内置工具不可删除"));
        }
        self.repo.delete(tool_id).await
    }

    /// 将工具转换为 AI 服务可用的 ToolDefinition
    pub fn to_definition(tool: &AiToolDto) -> ToolDefinition {
        ToolDefinition::new(&tool.name, &tool.description, tool.parameters.clone())
    }

    /// 获取所有启用工具的 ToolDefinition（用于 AI 调用）
    pub async fn get_definitions(&self) -> AppResult<Vec<ToolDefinition>> {
        let tools = self.list_enabled().await?;
        Ok(tools.iter().map(Self::to_definition).collect())
    }
}
