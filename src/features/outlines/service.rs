use uuid::Uuid;
use validator::Validate;

use super::dto::{CreateOutlineRequest, UpdateOutlineRequest};
use super::model::OutlineDto;
use super::repository::OutlineRepository;
use crate::common::{
    error::{AppError, AppResult},
    pagination::{PaginatedResponse, PaginationQuery},
};

#[derive(Clone)]
pub struct OutlineService {
    repo: OutlineRepository,
    novel_repo: crate::features::novels::NovelRepository,
}

impl OutlineService {
    pub fn new(
        repo: OutlineRepository,
        novel_repo: crate::features::novels::NovelRepository,
    ) -> Self {
        Self { repo, novel_repo }
    }

    pub async fn create(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: CreateOutlineRequest,
    ) -> AppResult<OutlineDto> {
        req.validate().map_err(AppError::validation)?;
        self.verify_novel_owner(user_id, novel_id).await?;
        let o = self
            .repo
            .create(
                novel_id,
                req.chapter_index,
                req.title.as_deref(),
                req.summary.as_deref(),
                req.goal.as_deref(),
                req.conflict.as_deref(),
                req.turning_point.as_deref(),
                req.result.as_deref(),
                req.foreshadowing.as_deref(),
            )
            .await?;
        Ok(o.into())
    }

    pub async fn get(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<OutlineDto> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let o = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("大纲不存在"))?;
        if o.novel_id != novel_id {
            return Err(AppError::not_found("大纲不存在"));
        }
        Ok(o.into())
    }

    pub async fn list(&self, user_id: Uuid, novel_id: i32) -> AppResult<Vec<OutlineDto>> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let list = self.repo.list_by_novel(novel_id).await?;
        Ok(list.into_iter().map(Into::into).collect())
    }

    pub async fn list_paginated(
        &self,
        user_id: Uuid,
        novel_id: i32,
        pagination: PaginationQuery,
    ) -> AppResult<PaginatedResponse<OutlineDto>> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let total = self.repo.count_by_novel(novel_id).await?;
        let list = self
            .repo
            .list_by_novel_paginated(novel_id, pagination.limit(), pagination.offset())
            .await?;
        let items: Vec<OutlineDto> = list.into_iter().map(Into::into).collect();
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
        req: UpdateOutlineRequest,
    ) -> AppResult<OutlineDto> {
        req.validate().map_err(AppError::validation)?;
        self.verify_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("大纲不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("大纲不存在"));
        }
        let o = self
            .repo
            .update(
                id,
                req.chapter_index,
                req.title.as_deref(),
                req.summary.as_deref(),
                req.goal.as_deref(),
                req.conflict.as_deref(),
                req.turning_point.as_deref(),
                req.result.as_deref(),
                req.foreshadowing.as_deref(),
            )
            .await?;
        Ok(o.into())
    }

    pub async fn delete(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<()> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("大纲不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("大纲不存在"));
        }
        self.repo.delete(id).await
    }

    async fn verify_novel_owner(&self, user_id: Uuid, novel_id: i32) -> AppResult<()> {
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
