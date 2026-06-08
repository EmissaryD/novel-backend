use uuid::Uuid;

use crate::common::{
    error::{AppError, AppResult},
    pagination::{PaginatedResponse, PaginationQuery},
};

use super::{
    dto::CreateGenerationLogRequest, model::GenerationLogDto, repository::GenerationLogRepository,
};
use crate::features::novels::NovelRepository;

#[derive(Clone)]
pub struct GenerationLogService {
    repo: GenerationLogRepository,
    novel_repo: NovelRepository,
}

impl GenerationLogService {
    pub fn new(repo: GenerationLogRepository, novel_repo: NovelRepository) -> Self {
        Self { repo, novel_repo }
    }

    pub async fn create(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: CreateGenerationLogRequest,
    ) -> AppResult<GenerationLogDto> {
        self.ensure_novel_owner(user_id, novel_id).await?;
        self.ensure_references_belong_to_novel(novel_id, req.chapter_id, req.outline_id)
            .await?;
        let log = self
            .repo
            .create(
                novel_id,
                req.chapter_id,
                req.outline_id,
                req.action.as_deref(),
                req.input_prompt.as_deref(),
                req.output_text.as_deref(),
                req.model_name.as_deref(),
                req.status.as_deref(),
                req.error_message.as_deref(),
            )
            .await?;
        Ok(log.into())
    }

    pub async fn get(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<GenerationLogDto> {
        self.ensure_novel_owner(user_id, novel_id).await?;
        let log = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("生成日志不存在"))?;
        if log.novel_id != novel_id {
            return Err(AppError::not_found("生成日志不存在"));
        }
        Ok(log.into())
    }

    pub async fn list_paginated(
        &self,
        user_id: Uuid,
        novel_id: i32,
        pagination: PaginationQuery,
    ) -> AppResult<PaginatedResponse<GenerationLogDto>> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let total = self.repo.count_by_novel(novel_id).await?;
        let list = self
            .repo
            .list_by_novel_paginated(novel_id, pagination.limit(), pagination.offset())
            .await?;
        let items: Vec<GenerationLogDto> = list.into_iter().map(Into::into).collect();
        Ok(PaginatedResponse::new(
            items,
            pagination.page,
            pagination.per_page,
            total,
        ))
    }

    async fn ensure_novel_owner(&self, user_id: Uuid, novel_id: i32) -> AppResult<()> {
        let novel = self
            .novel_repo
            .find_by_id(novel_id)
            .await?
            .ok_or_else(|| AppError::not_found("小说不存在"))?;
        if novel.user_id != user_id {
            return Err(AppError::forbidden("无权操作该小说"));
        }
        Ok(())
    }

    pub async fn verify_novel_owner(&self, user_id: Uuid, novel_id: i32) -> AppResult<()> {
        self.ensure_novel_owner(user_id, novel_id).await
    }

    async fn ensure_references_belong_to_novel(
        &self,
        novel_id: i32,
        chapter_id: Option<i32>,
        outline_id: Option<i32>,
    ) -> AppResult<()> {
        if let Some(chapter_id) = chapter_id {
            if !self
                .repo
                .chapter_belongs_to_novel(chapter_id, novel_id)
                .await?
            {
                return Err(AppError::bad_request("章节不存在于当前小说"));
            }
        }
        if let Some(outline_id) = outline_id {
            if !self
                .repo
                .outline_belongs_to_novel(outline_id, novel_id)
                .await?
            {
                return Err(AppError::bad_request("大纲不存在于当前小说"));
            }
        }
        Ok(())
    }
}
