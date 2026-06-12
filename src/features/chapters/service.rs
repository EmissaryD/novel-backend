use uuid::Uuid;
use validator::Validate;

use super::dto::{CreateChapterRequest, UpdateChapterRequest};
use super::model::{ChapterDto, ChapterSummaryDto, ChapterVersionDto};
use super::repository::ChapterRepository;
use crate::common::error::{AppError, AppResult};
use crate::common::pagination::{PaginatedResponse, PaginationQuery};

#[derive(Clone)]
pub struct ChapterService {
    repo: ChapterRepository,
    novel_repo: crate::features::novels::NovelRepository,
}

impl ChapterService {
    pub fn new(
        repo: ChapterRepository,
        novel_repo: crate::features::novels::NovelRepository,
    ) -> Self {
        Self { repo, novel_repo }
    }

    pub async fn create(
        &self,
        user_id: Uuid,
        novel_id: i32,
        req: CreateChapterRequest,
    ) -> AppResult<ChapterDto> {
        req.validate().map_err(AppError::validation)?;
        self.verify_novel_owner(user_id, novel_id).await?;
        self.ensure_outline_belongs_to_novel(req.outline_id, novel_id)
            .await?;
        let status = req.status.as_deref().unwrap_or("draft");
        let c = self
            .repo
            .create(
                novel_id,
                req.chapter_index,
                req.outline_id,
                req.title.as_deref(),
                req.summary.as_deref(),
                req.main_text.as_deref(),
                status,
            )
            .await?;
        Ok(c.into())
    }

    pub async fn get(&self, user_id: Uuid, novel_id: i32, id: i32) -> AppResult<ChapterDto> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let c = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("章节不存在"))?;
        if c.novel_id != novel_id {
            return Err(AppError::not_found("章节不存在"));
        }
        Ok(c.into())
    }

    pub async fn update(
        &self,
        user_id: Uuid,
        novel_id: i32,
        id: i32,
        req: UpdateChapterRequest,
    ) -> AppResult<ChapterDto> {
        req.validate().map_err(AppError::validation)?;
        self.verify_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("章节不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("章节不存在"));
        }
        self.ensure_outline_belongs_to_novel(req.outline_id.value().copied(), novel_id)
            .await?;
        let c = self
            .repo
            .update(
                id,
                req.chapter_index,
                req.outline_id.as_ref(),
                req.title.as_deref(),
                req.summary.as_deref(),
                req.main_text.as_deref(),
                req.status.as_deref(),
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
            .ok_or_else(|| AppError::not_found("章节不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("章节不存在"));
        }
        self.repo.delete(id).await
    }

    pub async fn list_versions(
        &self,
        user_id: Uuid,
        novel_id: i32,
        chapter_id: i32,
    ) -> AppResult<Vec<ChapterVersionDto>> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let existing = self
            .repo
            .find_by_id(chapter_id)
            .await?
            .ok_or_else(|| AppError::not_found("章节不存在"))?;
        if existing.novel_id != novel_id {
            return Err(AppError::not_found("章节不存在"));
        }
        let list = self.repo.list_versions(chapter_id).await?;
        Ok(list.into_iter().map(Into::into).collect())
    }

    pub async fn get_version(
        &self,
        user_id: Uuid,
        novel_id: i32,
        chapter_id: i32,
        version: i32,
    ) -> AppResult<ChapterVersionDto> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let chapter = self
            .repo
            .find_by_id(chapter_id)
            .await?
            .ok_or_else(|| AppError::not_found("章节不存在"))?;
        if chapter.novel_id != novel_id {
            return Err(AppError::not_found("章节不存在"));
        }
        let v = self
            .repo
            .get_version(chapter_id, version)
            .await?
            .ok_or_else(|| AppError::not_found("版本不存在"))?;
        Ok(v.into())
    }

    pub async fn list_paginated(
        &self,
        user_id: Uuid,
        novel_id: i32,
        pagination: PaginationQuery,
    ) -> AppResult<PaginatedResponse<ChapterSummaryDto>> {
        self.verify_novel_owner(user_id, novel_id).await?;
        let total = self.repo.count_by_novel(novel_id).await?;
        let list = self
            .repo
            .list_by_novel_paginated(novel_id, pagination.limit(), pagination.offset())
            .await?;
        let items: Vec<ChapterSummaryDto> = list.into_iter().map(Into::into).collect();
        Ok(PaginatedResponse::new(
            items,
            pagination.page,
            pagination.per_page,
            total,
        ))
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

    async fn ensure_outline_belongs_to_novel(
        &self,
        outline_id: Option<i32>,
        novel_id: i32,
    ) -> AppResult<()> {
        if let Some(outline_id) = outline_id
            && !self
                .repo
                .outline_belongs_to_novel(outline_id, novel_id)
                .await?
        {
            return Err(AppError::bad_request("章节大纲不存在于当前小说"));
        }
        Ok(())
    }
}
