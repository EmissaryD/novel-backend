use uuid::Uuid;
use validator::Validate;

use crate::common::{
    error::{AppError, AppResult},
    pagination::{PaginatedResponse, PaginationQuery},
};

use super::{
    dto::{CreateForeshadowingRequest, UpdateForeshadowingRequest},
    model::ForeshadowingDto,
    repository::ForeshadowingRepository,
};
use crate::features::novels::NovelRepository;

#[derive(Clone)]
pub struct ForeshadowingService {
    repo: ForeshadowingRepository,
    novel_repo: NovelRepository,
}

impl ForeshadowingService {
    pub fn new(repo: ForeshadowingRepository, novel_repo: NovelRepository) -> Self {
        Self { repo, novel_repo }
    }

    pub async fn create(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: CreateForeshadowingRequest,
    ) -> AppResult<ForeshadowingDto> {
        req.validate().map_err(AppError::validation)?;
        self.ensure_novel_owner(user_id, novel_id).await?;
        let foreshadowing = self
            .repo
            .create(
                novel_id,
                &req.title,
                &req.content,
                req.category.as_deref(),
                req.importance.as_deref(),
                req.source_outline_id,
                req.source_chapter_id,
                req.source_text_excerpt.as_deref(),
                req.expected_payoff.as_deref(),
                req.payoff_outline_id,
                req.payoff_chapter_id,
                req.actual_payoff_text.as_deref(),
                req.status.as_deref(),
                req.related_character_id,
                req.related_item_id,
                req.notes.as_deref(),
            )
            .await?;
        Ok(foreshadowing.into())
    }

    pub async fn get(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<ForeshadowingDto> {
        self.ensure_novel_owner(user_id, novel_id).await?;
        let foreshadowing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("伏笔不存在"))?;
        if foreshadowing.novel_id != novel_id {
            return Err(AppError::not_found("伏笔不存在"));
        }
        Ok(foreshadowing.into())
    }

    pub async fn list(&self, user_id: Uuid, novel_id: i32) -> AppResult<Vec<ForeshadowingDto>> {
        self.ensure_novel_owner(user_id, novel_id).await?;
        let foreshadowings = self.repo.list_by_novel(novel_id).await?;
        Ok(foreshadowings.into_iter().map(Into::into).collect())
    }

    pub async fn list_paginated(
        &self,
        user_id: Uuid,
        novel_id: i32,
        pagination: PaginationQuery,
    ) -> AppResult<PaginatedResponse<ForeshadowingDto>> {
        self.ensure_novel_owner(user_id, novel_id).await?;
        let total = self.repo.count_by_novel(novel_id).await?;
        let list = self
            .repo
            .list_by_novel_paginated(novel_id, pagination.limit(), pagination.offset())
            .await?;
        let items: Vec<ForeshadowingDto> = list.into_iter().map(Into::into).collect();
        Ok(PaginatedResponse::new(
            items,
            pagination.page,
            pagination.per_page,
            total,
        ))
    }

    pub async fn update(
        &self,
        user_id: Uuid,
        novel_id: i32,
        id: i32,
        req: UpdateForeshadowingRequest,
    ) -> AppResult<ForeshadowingDto> {
        req.validate().map_err(AppError::validation)?;
        self.ensure_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("伏笔不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("伏笔不存在"));
        }
        let foreshadowing = self
            .repo
            .update(
                id,
                req.title.as_deref(),
                req.content.as_deref(),
                req.category.as_deref(),
                req.importance.as_deref(),
                req.source_outline_id,
                req.source_chapter_id,
                req.source_text_excerpt.as_deref(),
                req.expected_payoff.as_deref(),
                req.payoff_outline_id,
                req.payoff_chapter_id,
                req.actual_payoff_text.as_deref(),
                req.status.as_deref(),
                req.related_character_id,
                req.related_item_id,
                req.notes.as_deref(),
            )
            .await?;
        Ok(foreshadowing.into())
    }

    pub async fn delete(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<()> {
        self.ensure_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("伏笔不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("伏笔不存在"));
        }
        self.repo.delete(id).await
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
}
