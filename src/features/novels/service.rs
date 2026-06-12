use uuid::Uuid;
use validator::Validate;

use crate::common::{
    error::{AppError, AppResult},
    pagination::{PaginatedResponse, PaginationQuery},
};

use super::{
    dto::{CreateNovelRequest, UpdateNovelRequest, UpsertWritingConfigRequest},
    model::{NovelDetail, NovelSummary, WritingConfigDto},
    repository::NovelRepository,
};

#[derive(Clone)]
pub struct NovelService {
    repo: NovelRepository,
}

impl NovelService {
    pub fn new(repo: NovelRepository) -> Self {
        Self { repo }
    }

    pub async fn create(&self, user_id: Uuid, req: CreateNovelRequest) -> AppResult<NovelDetail> {
        req.validate().map_err(AppError::validation)?;
        let novel = self
            .repo
            .create(
                user_id,
                &req.name,
                req.description.as_deref(),
                req.genre.as_deref(),
                req.topic.as_deref(),
                req.worldview.as_deref(),
                req.outline.as_deref(),
                req.total_chapters.unwrap_or(0),
            )
            .await?;
        Ok(novel.into())
    }

    pub async fn get(&self, user_id: Uuid, novel_id: i32) -> AppResult<NovelDetail> {
        let novel = self.find_owned(user_id, novel_id).await?;
        Ok(novel.into())
    }

    pub async fn list_paginated(
        &self,
        user_id: Uuid,
        pagination: PaginationQuery,
    ) -> AppResult<PaginatedResponse<NovelSummary>> {
        let total = self.repo.count_by_user(user_id).await?;
        let novels = self
            .repo
            .list_by_user_paginated(user_id, pagination.limit(), pagination.offset())
            .await?;
        let summaries: Vec<NovelSummary> = novels.into_iter().map(Into::into).collect();
        Ok(PaginatedResponse::new(
            summaries,
            pagination.page,
            pagination.per_page,
            total,
        ))
    }

    pub async fn update(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: UpdateNovelRequest,
    ) -> AppResult<NovelDetail> {
        req.validate().map_err(AppError::validation)?;
        self.find_owned(user_id, novel_id).await?;
        self.ensure_character_belongs_to_novel(
            req.protagonist_id.value().copied(),
            novel_id,
            "主角角色",
        )
        .await?;
        let novel = self
            .repo
            .update(
                novel_id,
                req.name.as_deref(),
                req.description.as_deref(),
                req.genre.as_deref(),
                req.topic.as_deref(),
                req.worldview.as_deref(),
                req.outline.as_deref(),
                req.protagonist_id.as_ref(),
                req.status.as_deref(),
                req.total_chapters,
            )
            .await?;
        Ok(novel.into())
    }

    pub async fn delete(&self, user_id: Uuid, novel_id: i32) -> AppResult<()> {
        self.find_owned(user_id, novel_id).await?;
        self.repo.delete(novel_id).await
    }

    // ── WritingConfig ──

    pub async fn get_writing_config(
        &self,
        user_id: Uuid,
        novel_id: i32,
    ) -> AppResult<WritingConfigDto> {
        self.find_owned(user_id, novel_id).await?;
        let config = self
            .repo
            .get_writing_config(novel_id)
            .await?
            .ok_or_else(|| AppError::not_found("写作配置不存在"))?;
        Ok(config.into())
    }

    pub async fn upsert_writing_config(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: UpsertWritingConfigRequest,
    ) -> AppResult<WritingConfigDto> {
        req.validate().map_err(AppError::validation)?;
        self.find_owned(user_id, novel_id).await?;
        let config = self
            .repo
            .upsert_writing_config(
                novel_id,
                req.language.as_deref(),
                req.style.as_deref(),
                req.tense.as_deref(),
                req.perspective.as_deref(),
                req.target_words_per_chapter,
                req.model_name.as_deref(),
                req.temperature.as_ref(),
                req.extra_prompt.as_deref(),
            )
            .await?;
        Ok(config.into())
    }

    // ── helpers ──

    async fn find_owned(&self, user_id: Uuid, novel_id: i32) -> AppResult<super::model::Novel> {
        let novel = self
            .repo
            .find_by_id(novel_id)
            .await?
            .ok_or_else(|| AppError::not_found("小说不存在"))?;
        if novel.user_id != user_id {
            return Err(AppError::forbidden("无权操作该小说"));
        }
        Ok(novel)
    }

    async fn ensure_character_belongs_to_novel(
        &self,
        character_id: Option<i32>,
        novel_id: i32,
        label: &str,
    ) -> AppResult<()> {
        if let Some(character_id) = character_id {
            if !self
                .repo
                .character_belongs_to_novel(character_id, novel_id)
                .await?
            {
                return Err(AppError::bad_request(format!("{label}不存在于当前小说")));
            }
        }
        Ok(())
    }
}
