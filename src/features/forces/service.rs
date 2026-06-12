use uuid::Uuid;
use validator::Validate;

use super::dto::{CreateForceRequest, UpdateForceRequest};
use super::model::ForceDto;
use super::repository::ForceRepository;
use crate::common::{
    error::{AppError, AppResult},
    pagination::{PaginatedResponse, PaginationQuery},
};

#[derive(Clone)]
pub struct ForceService {
    repo: ForceRepository,
    novel_repo: crate::features::novels::NovelRepository,
}

impl ForceService {
    pub fn new(
        repo: ForceRepository,
        novel_repo: crate::features::novels::NovelRepository,
    ) -> Self {
        Self { repo, novel_repo }
    }

    pub async fn create(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: CreateForceRequest,
    ) -> AppResult<ForceDto> {
        req.validate().map_err(AppError::validation)?;
        self.verify_novel_owner(user_id, novel_id).await?;
        self.ensure_character_belongs_to_novel(req.leader_character_id, novel_id)
            .await?;
        let f = self
            .repo
            .create(
                novel_id,
                &req.name,
                req.description.as_deref(),
                req.ideology.as_deref(),
                req.attitude.as_deref(),
                req.position.as_deref(),
                req.leader_character_id,
            )
            .await?;
        Ok(f.into())
    }

    pub async fn get(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<ForceDto> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let f = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("势力不存在"))?;
        if f.novel_id != novel_id {
            return Err(AppError::not_found("势力不存在"));
        }
        Ok(f.into())
    }

    pub async fn list_paginated(
        &self,
        user_id: Uuid,
        novel_id: i32,
        pagination: PaginationQuery,
    ) -> AppResult<PaginatedResponse<ForceDto>> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let total = self.repo.count_by_novel(novel_id).await?;
        let list = self
            .repo
            .list_by_novel_paginated(novel_id, pagination.limit(), pagination.offset())
            .await?;
        let items: Vec<ForceDto> = list.into_iter().map(Into::into).collect();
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
        req: UpdateForceRequest,
    ) -> AppResult<ForceDto> {
        req.validate().map_err(AppError::validation)?;
        self.verify_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("势力不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("势力不存在"));
        }
        self.ensure_character_belongs_to_novel(req.leader_character_id.value().copied(), novel_id)
            .await?;
        let f = self
            .repo
            .update(
                id,
                req.name.as_deref(),
                req.description.as_deref(),
                req.ideology.as_deref(),
                req.attitude.as_deref(),
                req.position.as_deref(),
                req.leader_character_id.as_ref(),
            )
            .await?;
        Ok(f.into())
    }

    pub async fn delete(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<()> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("势力不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("势力不存在"));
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

    async fn ensure_character_belongs_to_novel(
        &self,
        character_id: Option<i32>,
        novel_id: i32,
    ) -> AppResult<()> {
        if let Some(character_id) = character_id {
            if !self
                .repo
                .character_belongs_to_novel(character_id, novel_id)
                .await?
            {
                return Err(AppError::bad_request("首领角色不存在于当前小说"));
            }
        }
        Ok(())
    }
}
