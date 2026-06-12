use uuid::Uuid;
use validator::Validate;

use crate::common::{
    error::{AppError, AppResult},
    pagination::{PaginatedResponse, PaginationQuery},
};

use super::{
    dto::{
        CreateCharacterRequest, CreateRelationshipRequest, UpdateCharacterRequest,
        UpdateRelationshipRequest,
    },
    model::{CharacterDto, CharacterRelationshipDto},
    repository::CharacterRepository,
};

#[derive(Clone)]
pub struct CharacterService {
    repo: CharacterRepository,
    novel_repo: crate::features::novels::NovelRepository,
}

impl CharacterService {
    pub fn new(
        repo: CharacterRepository,
        novel_repo: crate::features::novels::NovelRepository,
    ) -> Self {
        Self { repo, novel_repo }
    }

    pub async fn create(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: CreateCharacterRequest,
    ) -> AppResult<CharacterDto> {
        req.validate().map_err(AppError::validation)?;
        self.verify_novel_owner(user_id, novel_id).await?;
        self.ensure_force_belongs_to_novel(req.force_id, novel_id)
            .await?;
        let c = self
            .repo
            .create(
                novel_id,
                &req.name,
                req.gender.as_deref(),
                req.age,
                req.identity.as_deref(),
                req.nickname.as_deref(),
                req.personality.as_deref(),
                req.appearance.as_deref(),
                req.background.as_deref(),
                req.goal.as_deref(),
                req.secret.as_deref(),
                req.ability.as_deref(),
                req.level.as_deref(),
                req.force_id,
                req.attitude_to_protagonist.as_deref(),
                req.position.as_deref(),
                req.is_protagonist.unwrap_or(false),
                req.is_important.unwrap_or(false),
            )
            .await?;
        Ok(c.into())
    }

    pub async fn get(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<CharacterDto> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let c = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("角色不存在"))?;
        if c.novel_id != novel_id {
            return Err(AppError::not_found("角色不存在"));
        }
        Ok(c.into())
    }

    pub async fn list_paginated(
        &self,
        user_id: Uuid,
        novel_id: i32,
        pagination: PaginationQuery,
    ) -> AppResult<PaginatedResponse<CharacterDto>> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let total = self.repo.count_by_novel(novel_id).await?;
        let list = self
            .repo
            .list_by_novel_paginated(novel_id, pagination.limit(), pagination.offset())
            .await?;
        let items: Vec<CharacterDto> = list.into_iter().map(Into::into).collect();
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
        req: UpdateCharacterRequest,
    ) -> AppResult<CharacterDto> {
        req.validate().map_err(AppError::validation)?;
        self.verify_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("角色不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("角色不存在"));
        }
        self.ensure_force_belongs_to_novel(req.force_id.value().copied(), novel_id)
            .await?;
        let c = self
            .repo
            .update(
                id,
                req.name.as_deref(),
                req.gender.as_deref(),
                req.age.as_ref(),
                req.identity.as_deref(),
                req.nickname.as_deref(),
                req.personality.as_deref(),
                req.appearance.as_deref(),
                req.background.as_deref(),
                req.goal.as_deref(),
                req.secret.as_deref(),
                req.ability.as_deref(),
                req.level.as_deref(),
                req.force_id.as_ref(),
                req.attitude_to_protagonist.as_deref(),
                req.position.as_deref(),
                req.is_protagonist,
                req.is_important,
            )
            .await?;
        Ok(c.into())
    }

    pub async fn delete(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<()> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("角色不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("角色不存在"));
        }
        self.repo.delete(id).await
    }

    // ── Relationships ──

    pub async fn create_relationship(
        &self,
        user_id: Uuid,
        novel_id: i32,
        character_id: i32,
        req: CreateRelationshipRequest,
    ) -> AppResult<CharacterRelationshipDto> {
        req.validate().map_err(AppError::validation)?;
        self.verify_novel_owner(user_id, novel_id).await?;
        self.ensure_character_belongs_to_novel(character_id, novel_id)
            .await?;
        self.ensure_character_belongs_to_novel(req.related_character_id, novel_id)
            .await?;
        let r = self
            .repo
            .create_relationship(
                novel_id,
                character_id,
                req.related_character_id,
                req.relation_type.as_deref(),
                req.description.as_deref(),
                req.intimacy.unwrap_or(0),
            )
            .await?;
        Ok(r.into())
    }

    pub async fn list_relationships(
        &self,
        user_id: Uuid,
        novel_id: i32,
        character_id: i32,
    ) -> AppResult<Vec<CharacterRelationshipDto>> {
        self.verify_novel_owner(user_id, novel_id).await?;
        self.ensure_character_belongs_to_novel(character_id, novel_id)
            .await?;
        let list = self.repo.list_relationships(novel_id, character_id).await?;
        Ok(list.into_iter().map(Into::into).collect())
    }

    pub async fn update_relationship(
        &self,
        user_id: Uuid,
        novel_id: i32,
        character_id: i32,
        rel_id: i32,
        req: UpdateRelationshipRequest,
    ) -> AppResult<CharacterRelationshipDto> {
        req.validate().map_err(AppError::validation)?;
        self.verify_novel_owner(user_id, novel_id).await?;
        self.ensure_character_belongs_to_novel(character_id, novel_id)
            .await?;
        self.ensure_relationship_in_scope(novel_id, character_id, rel_id)
            .await?;
        let r = self
            .repo
            .update_relationship(
                rel_id,
                req.relation_type.as_deref(),
                req.description.as_deref(),
                req.intimacy,
            )
            .await?;
        Ok(r.into())
    }

    pub async fn delete_relationship(
        &self,
        user_id: Uuid,
        novel_id: i32,
        character_id: i32,
        rel_id: i32,
    ) -> AppResult<()> {
        self.verify_novel_owner(user_id, novel_id).await?;
        self.ensure_character_belongs_to_novel(character_id, novel_id)
            .await?;
        self.ensure_relationship_in_scope(novel_id, character_id, rel_id)
            .await?;
        self.repo.delete_relationship(rel_id).await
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

    async fn ensure_force_belongs_to_novel(
        &self,
        force_id: Option<i32>,
        novel_id: i32,
    ) -> AppResult<()> {
        if let Some(force_id) = force_id {
            if !self.repo.force_belongs_to_novel(force_id, novel_id).await? {
                return Err(AppError::bad_request("势力不存在于当前小说"));
            }
        }
        Ok(())
    }

    async fn ensure_character_belongs_to_novel(
        &self,
        character_id: i32,
        novel_id: i32,
    ) -> AppResult<()> {
        let character = self
            .repo
            .find_by_id(character_id)
            .await?
            .ok_or_else(|| AppError::not_found("角色不存在"))?;
        if character.novel_id != novel_id {
            return Err(AppError::not_found("角色不存在"));
        }
        Ok(())
    }

    async fn ensure_relationship_in_scope(
        &self,
        novel_id: i32,
        character_id: i32,
        rel_id: i32,
    ) -> AppResult<()> {
        let relationship = self
            .repo
            .find_relationship_by_id(rel_id)
            .await?
            .ok_or_else(|| AppError::not_found("角色关系不存在"))?;
        if relationship.novel_id != novel_id
            || (relationship.character_id != character_id
                && relationship.related_character_id != character_id)
        {
            return Err(AppError::not_found("角色关系不存在"));
        }
        Ok(())
    }
}
