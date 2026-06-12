use uuid::Uuid;
use validator::Validate;

use crate::common::{
    error::{AppError, AppResult},
    pagination::{PaginatedResponse, PaginationQuery},
};

use super::{
    dto::{CreateLocationRequest, UpdateLocationRequest},
    model::LocationDto,
    repository::LocationRepository,
};
use crate::features::novels::NovelRepository;

#[derive(Clone)]
pub struct LocationService {
    repo: LocationRepository,
    novel_repo: NovelRepository,
}

impl LocationService {
    pub fn new(repo: LocationRepository, novel_repo: NovelRepository) -> Self {
        Self { repo, novel_repo }
    }

    pub async fn create(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: CreateLocationRequest,
    ) -> AppResult<LocationDto> {
        req.validate().map_err(AppError::validation)?;
        self.ensure_novel_owner(user_id, novel_id).await?;
        self.ensure_location_belongs_to_novel(req.parent_location_id, novel_id, "上级地点")
            .await?;
        self.ensure_force_belongs_to_novel(req.faction_id, novel_id, "归属势力")
            .await?;
        let location = self
            .repo
            .create(
                novel_id,
                &req.name,
                req.parent_location_id,
                req.description.as_deref(),
                req.faction_id,
            )
            .await?;
        Ok(location.into())
    }

    pub async fn get(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<LocationDto> {
        self.ensure_novel_owner(user_id, novel_id).await?;
        let location = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("地点不存在"))?;
        if location.novel_id != novel_id {
            return Err(AppError::not_found("地点不存在"));
        }
        Ok(location.into())
    }

    pub async fn list_paginated(
        &self,
        user_id: Uuid,
        novel_id: i32,
        pagination: PaginationQuery,
    ) -> AppResult<PaginatedResponse<LocationDto>> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let total = self.repo.count_by_novel(novel_id).await?;
        let list = self
            .repo
            .list_by_novel_paginated(novel_id, pagination.limit(), pagination.offset())
            .await?;
        let items: Vec<LocationDto> = list.into_iter().map(Into::into).collect();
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
        req: UpdateLocationRequest,
    ) -> AppResult<LocationDto> {
        req.validate().map_err(AppError::validation)?;
        self.ensure_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("地点不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("地点不存在"));
        }
        if req.parent_location_id.value().copied() == Some(id) {
            return Err(AppError::bad_request("上级地点不能是自身"));
        }
        self.ensure_location_belongs_to_novel(
            req.parent_location_id.value().copied(),
            novel_id,
            "上级地点",
        )
        .await?;
        self.ensure_force_belongs_to_novel(req.faction_id.value().copied(), novel_id, "归属势力")
            .await?;
        let location = self
            .repo
            .update(
                id,
                req.name.as_deref(),
                req.parent_location_id.as_ref(),
                req.description.as_deref(),
                req.faction_id.as_ref(),
            )
            .await?;
        Ok(location.into())
    }

    pub async fn delete(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<()> {
        self.ensure_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("地点不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("地点不存在"));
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

    async fn ensure_location_belongs_to_novel(
        &self,
        location_id: Option<i32>,
        novel_id: i32,
        label: &str,
    ) -> AppResult<()> {
        if let Some(location_id) = location_id {
            if !self
                .repo
                .location_belongs_to_novel(location_id, novel_id)
                .await?
            {
                return Err(AppError::bad_request(format!("{label}不存在于当前小说")));
            }
        }
        Ok(())
    }

    async fn ensure_force_belongs_to_novel(
        &self,
        force_id: Option<i32>,
        novel_id: i32,
        label: &str,
    ) -> AppResult<()> {
        if let Some(force_id) = force_id {
            if !self.repo.force_belongs_to_novel(force_id, novel_id).await? {
                return Err(AppError::bad_request(format!("{label}不存在于当前小说")));
            }
        }
        Ok(())
    }
}
