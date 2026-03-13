use uuid::Uuid;
use validator::Validate;

use crate::common::{
    error::{AppError, AppResult},
    pagination::{PaginatedResponse, PaginationQuery},
};

use super::{
    dto::{CreateItemRequest, UpdateItemRequest},
    model::ItemDto,
    repository::ItemRepository,
};
use crate::features::novels::NovelRepository;

#[derive(Clone)]
pub struct ItemService {
    repo: ItemRepository,
    novel_repo: NovelRepository,
}

impl ItemService {
    pub fn new(repo: ItemRepository, novel_repo: NovelRepository) -> Self {
        Self { repo, novel_repo }
    }

    pub async fn create(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: CreateItemRequest,
    ) -> AppResult<ItemDto> {
        req.validate().map_err(AppError::validation)?;
        self.ensure_novel_owner(user_id, novel_id).await?;
        let item = self
            .repo
            .create(
                novel_id,
                &req.name,
                req.category.as_deref(),
                req.rarity.as_deref(),
                req.description.as_deref(),
                req.origin.as_deref(),
                req.ability.as_deref(),
                req.usage_rule.as_deref(),
                req.side_effect.as_deref(),
                req.current_owner_character_id,
                req.current_owner_force_id,
                req.current_location_id,
                req.status.as_deref(),
                req.cooldown_remaining,
                req.max_cooldown,
                req.durability,
                req.max_durability,
                req.level.as_deref(),
                req.is_plot_item,
                req.first_appearance_chapter_id,
                req.notes.as_deref(),
            )
            .await?;
        Ok(item.into())
    }

    pub async fn get(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<ItemDto> {
        self.ensure_novel_owner(user_id, novel_id).await?;
        let item = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("道具不存在"))?;
        if item.novel_id != novel_id {
            return Err(AppError::not_found("道具不存在"));
        }
        Ok(item.into())
    }

    pub async fn list(&self, user_id: Uuid, novel_id: i32) -> AppResult<Vec<ItemDto>> {
        self.ensure_novel_owner(user_id, novel_id).await?;
        let items = self.repo.list_by_novel(novel_id).await?;
        Ok(items.into_iter().map(Into::into).collect())
    }

    pub async fn list_paginated(
        &self,
        user_id: Uuid,
        novel_id: i32,
        pagination: PaginationQuery,
    ) -> AppResult<PaginatedResponse<ItemDto>> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let total = self.repo.count_by_novel(novel_id).await?;
        let list = self
            .repo
            .list_by_novel_paginated(novel_id, pagination.limit(), pagination.offset())
            .await?;
        let items: Vec<ItemDto> = list.into_iter().map(Into::into).collect();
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
        req: UpdateItemRequest,
    ) -> AppResult<ItemDto> {
        req.validate().map_err(AppError::validation)?;
        self.ensure_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("道具不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("道具不存在"));
        }
        let item = self
            .repo
            .update(
                id,
                req.name.as_deref(),
                req.category.as_deref(),
                req.rarity.as_deref(),
                req.description.as_deref(),
                req.origin.as_deref(),
                req.ability.as_deref(),
                req.usage_rule.as_deref(),
                req.side_effect.as_deref(),
                req.current_owner_character_id,
                req.current_owner_force_id,
                req.current_location_id,
                req.status.as_deref(),
                req.cooldown_remaining,
                req.max_cooldown,
                req.durability,
                req.max_durability,
                req.level.as_deref(),
                req.is_plot_item,
                req.first_appearance_chapter_id,
                req.notes.as_deref(),
            )
            .await?;
        Ok(item.into())
    }

    pub async fn delete(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<()> {
        self.ensure_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("道具不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("道具不存在"));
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

    async fn verify_novel_owner(&self, user_id: Uuid, novel_id: i32) -> AppResult<()> {
        self.ensure_novel_owner(user_id, novel_id).await
    }
}
