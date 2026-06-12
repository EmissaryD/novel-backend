use uuid::Uuid;
use validator::Validate;

use crate::common::{
    error::{AppError, AppResult},
    pagination::{PaginatedResponse, PaginationQuery},
};

use super::{
    dto::{CreatePlotPointRequest, UpdatePlotPointRequest},
    model::PlotPointDto,
    repository::PlotPointRepository,
};
use crate::features::novels::NovelRepository;

#[derive(Clone)]
pub struct PlotPointService {
    repo: PlotPointRepository,
    novel_repo: NovelRepository,
}

impl PlotPointService {
    pub fn new(repo: PlotPointRepository, novel_repo: NovelRepository) -> Self {
        Self { repo, novel_repo }
    }

    pub async fn create(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: CreatePlotPointRequest,
    ) -> AppResult<PlotPointDto> {
        req.validate().map_err(AppError::validation)?;
        self.ensure_novel_owner(user_id, novel_id).await?;
        self.ensure_references_belong_to_novel(
            novel_id,
            req.chapter_id,
            req.outline_id,
            req.related_character_id,
        )
        .await?;
        let plot_point = self
            .repo
            .create(
                novel_id,
                req.chapter_id,
                req.outline_id,
                &req.title,
                req.r#type.as_deref(),
                req.content.as_deref(),
                req.status.as_deref(),
                req.related_character_id,
            )
            .await?;
        Ok(plot_point.into())
    }

    pub async fn get(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<PlotPointDto> {
        self.ensure_novel_owner(user_id, novel_id).await?;
        let plot_point = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("剧情点不存在"))?;
        if plot_point.novel_id != novel_id {
            return Err(AppError::not_found("剧情点不存在"));
        }
        Ok(plot_point.into())
    }

    pub async fn list_paginated(
        &self,
        user_id: Uuid,
        novel_id: i32,
        pagination: PaginationQuery,
    ) -> AppResult<PaginatedResponse<PlotPointDto>> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let total = self.repo.count_by_novel(novel_id).await?;
        let list = self
            .repo
            .list_by_novel_paginated(novel_id, pagination.limit(), pagination.offset())
            .await?;
        let items: Vec<PlotPointDto> = list.into_iter().map(Into::into).collect();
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
        req: UpdatePlotPointRequest,
    ) -> AppResult<PlotPointDto> {
        req.validate().map_err(AppError::validation)?;
        self.ensure_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("剧情点不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("剧情点不存在"));
        }
        self.ensure_references_belong_to_novel(
            novel_id,
            req.chapter_id.value().copied(),
            req.outline_id.value().copied(),
            req.related_character_id.value().copied(),
        )
        .await?;
        let plot_point = self
            .repo
            .update(
                id,
                req.chapter_id.as_ref(),
                req.outline_id.as_ref(),
                req.title.as_deref(),
                req.r#type.as_deref(),
                req.content.as_deref(),
                req.status.as_deref(),
                req.related_character_id.as_ref(),
            )
            .await?;
        Ok(plot_point.into())
    }

    pub async fn delete(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<()> {
        self.ensure_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("剧情点不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("剧情点不存在"));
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

    async fn ensure_references_belong_to_novel(
        &self,
        novel_id: i32,
        chapter_id: Option<i32>,
        outline_id: Option<i32>,
        related_character_id: Option<i32>,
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
        if let Some(character_id) = related_character_id {
            if !self
                .repo
                .character_belongs_to_novel(character_id, novel_id)
                .await?
            {
                return Err(AppError::bad_request("关联角色不存在于当前小说"));
            }
        }
        Ok(())
    }
}
