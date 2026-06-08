use sqlx::PgPool;

use crate::common::{
    error::AppResult,
    ownership::{NovelScopedTable, row_belongs_to_novel},
};

use super::model::GenerationLog;

#[derive(Debug, Clone)]
pub struct GenerationLogRepository {
    db: PgPool,
}

impl GenerationLogRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn create(
        &self,
        novel_id: i32,
        chapter_id: Option<i32>,
        outline_id: Option<i32>,
        action: Option<&str>,
        input_prompt: Option<&str>,
        output_text: Option<&str>,
        model_name: Option<&str>,
        status: Option<&str>,
        error_message: Option<&str>,
    ) -> AppResult<GenerationLog> {
        sqlx::query_as::<_, GenerationLog>(
            r#"INSERT INTO generation_logs (
                novel_id, chapter_id, outline_id, action, input_prompt, output_text,
                model_name, status, error_message
               ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(chapter_id)
        .bind(outline_id)
        .bind(action)
        .bind(input_prompt)
        .bind(output_text)
        .bind(model_name)
        .bind(status)
        .bind(error_message)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn find_by_id(&self, id: i32) -> AppResult<Option<GenerationLog>> {
        sqlx::query_as::<_, GenerationLog>("SELECT * FROM generation_logs WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.db)
            .await
            .map_err(Into::into)
    }

    pub async fn list_by_novel_paginated(
        &self,
        novel_id: i32,
        limit: u32,
        offset: u32,
    ) -> AppResult<Vec<GenerationLog>> {
        sqlx::query_as::<_, GenerationLog>(
            "SELECT * FROM generation_logs WHERE novel_id = $1 ORDER BY created_at DESC LIMIT $2 OFFSET $3",
        )
        .bind(novel_id)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn count_by_novel(&self, novel_id: i32) -> AppResult<u32> {
        let count: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM generation_logs WHERE novel_id = $1")
                .bind(novel_id)
                .fetch_one(&self.db)
                .await?;
        Ok(count.0 as u32)
    }

    pub async fn chapter_belongs_to_novel(
        &self,
        chapter_id: i32,
        novel_id: i32,
    ) -> AppResult<bool> {
        row_belongs_to_novel(&self.db, NovelScopedTable::Chapters, chapter_id, novel_id).await
    }

    pub async fn outline_belongs_to_novel(
        &self,
        outline_id: i32,
        novel_id: i32,
    ) -> AppResult<bool> {
        row_belongs_to_novel(&self.db, NovelScopedTable::Outlines, outline_id, novel_id).await
    }
}
