use sqlx::PgPool;

use crate::common::{
    error::AppResult,
    ownership::{NovelScopedTable, row_belongs_to_novel},
};

use super::model::PlotPoint;

#[derive(Debug, Clone)]
pub struct PlotPointRepository {
    db: PgPool,
}

impl PlotPointRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn create(
        &self,
        novel_id: i32,
        chapter_id: Option<i32>,
        outline_id: Option<i32>,
        title: &str,
        r#type: Option<&str>,
        content: Option<&str>,
        status: Option<&str>,
        related_character_id: Option<i32>,
    ) -> AppResult<PlotPoint> {
        sqlx::query_as::<_, PlotPoint>(
            r#"INSERT INTO plot_points (novel_id, chapter_id, outline_id, title, type, content, status, related_character_id)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(chapter_id)
        .bind(outline_id)
        .bind(title)
        .bind(r#type)
        .bind(content)
        .bind(status.unwrap_or("planned"))
        .bind(related_character_id)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn find_by_id(&self, id: i32) -> AppResult<Option<PlotPoint>> {
        sqlx::query_as::<_, PlotPoint>("SELECT * FROM plot_points WHERE id = $1")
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
    ) -> AppResult<Vec<PlotPoint>> {
        sqlx::query_as::<_, PlotPoint>(
            "SELECT * FROM plot_points WHERE novel_id = $1 ORDER BY created_at DESC LIMIT $2 OFFSET $3",
        )
        .bind(novel_id)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn count_by_novel(&self, novel_id: i32) -> AppResult<u32> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM plot_points WHERE novel_id = $1")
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

    pub async fn character_belongs_to_novel(
        &self,
        character_id: i32,
        novel_id: i32,
    ) -> AppResult<bool> {
        row_belongs_to_novel(
            &self.db,
            NovelScopedTable::Characters,
            character_id,
            novel_id,
        )
        .await
    }

    pub async fn update(
        &self,
        id: i32,
        chapter_id: Option<i32>,
        outline_id: Option<i32>,
        title: Option<&str>,
        r#type: Option<&str>,
        content: Option<&str>,
        status: Option<&str>,
        related_character_id: Option<i32>,
    ) -> AppResult<PlotPoint> {
        sqlx::query_as::<_, PlotPoint>(
            r#"UPDATE plot_points SET
                chapter_id = COALESCE($2, chapter_id),
                outline_id = COALESCE($3, outline_id),
                title = COALESCE($4, title),
                type = COALESCE($5, type),
                content = COALESCE($6, content),
                status = COALESCE($7, status),
                related_character_id = COALESCE($8, related_character_id)
               WHERE id = $1
               RETURNING *"#,
        )
        .bind(id)
        .bind(chapter_id)
        .bind(outline_id)
        .bind(title)
        .bind(r#type)
        .bind(content)
        .bind(status)
        .bind(related_character_id)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn delete(&self, id: i32) -> AppResult<()> {
        sqlx::query("DELETE FROM plot_points WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
