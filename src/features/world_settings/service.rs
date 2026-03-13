use uuid::Uuid;
use validator::Validate;

use crate::common::{
    error::{AppError, AppResult},
    pagination::{PaginatedResponse, PaginationQuery},
};

use super::{
    dto::{CreateWorldSettingRequest, UpdateWorldSettingRequest},
    model::WorldSettingDto,
    repository::WorldSettingRepository,
};
use crate::features::novels::NovelRepository;

#[derive(Clone)]
pub struct WorldSettingService {
    repo: WorldSettingRepository,
    novel_repo: NovelRepository,
}

impl WorldSettingService {
    pub fn new(repo: WorldSettingRepository, novel_repo: NovelRepository) -> Self {
        Self { repo, novel_repo }
    }

    pub async fn create(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: CreateWorldSettingRequest,
    ) -> AppResult<WorldSettingDto> {
        req.validate().map_err(AppError::validation)?;
        self.ensure_novel_owner(user_id, novel_id).await?;
        let setting = self
            .repo
            .create(
                novel_id,
                req.category.as_deref(),
                &req.name,
                req.content.as_deref(),
            )
            .await?;
        Ok(setting.into())
    }

    pub async fn get(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<WorldSettingDto> {
        self.ensure_novel_owner(user_id, novel_id).await?;
        let setting = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("世界观设定不存在"))?;
        if setting.novel_id != novel_id {
            return Err(AppError::not_found("世界观设定不存在"));
        }
        Ok(setting.into())
    }

    pub async fn list(&self, user_id: Uuid, novel_id: i32) -> AppResult<Vec<WorldSettingDto>> {
        self.ensure_novel_owner(user_id, novel_id).await?;
        let settings = self.repo.list_by_novel(novel_id).await?;
        Ok(settings.into_iter().map(Into::into).collect())
    }

    pub async fn list_paginated(
        &self,
        user_id: Uuid,
        novel_id: i32,
        pagination: PaginationQuery,
    ) -> AppResult<PaginatedResponse<WorldSettingDto>> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let total = self.repo.count_by_novel(novel_id).await?;
        let list = self
            .repo
            .list_by_novel_paginated(novel_id, pagination.limit(), pagination.offset())
            .await?;
        let items: Vec<WorldSettingDto> = list.into_iter().map(Into::into).collect();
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
        req: UpdateWorldSettingRequest,
    ) -> AppResult<WorldSettingDto> {
        req.validate().map_err(AppError::validation)?;
        self.ensure_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("世界观设定不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("世界观设定不存在"));
        }
        let setting = self
            .repo
            .update(
                id,
                req.category.as_deref(),
                req.name.as_deref(),
                req.content.as_deref(),
            )
            .await?;
        Ok(setting.into())
    }

    pub async fn delete(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<()> {
        self.ensure_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("世界观设定不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("世界观设定不存在"));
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

    pub async fn verify_novel_owner(&self, user_id: Uuid, novel_id: i32) -> AppResult<()> {
        self.ensure_novel_owner(user_id, novel_id).await
    }
}
