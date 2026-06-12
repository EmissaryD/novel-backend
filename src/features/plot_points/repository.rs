use sqlx::PgPool;

use crate::common::{
    error::AppResult,
    ownership::{NovelScopedTable, row_belongs_to_novel},
    patch::Patch,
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
        chapter_id: Patch<&i32>,
        outline_id: Patch<&i32>,
        title: Option<&str>,
        r#type: Patch<&str>,
        content: Patch<&str>,
        status: Option<&str>,
        related_character_id: Patch<&i32>,
    ) -> AppResult<PlotPoint> {
        sqlx::query_as::<_, PlotPoint>(
            r#"UPDATE plot_points SET
                chapter_id = CASE WHEN $2 THEN NULL WHEN $3 IS NULL THEN chapter_id ELSE $3 END,
                outline_id = CASE WHEN $4 THEN NULL WHEN $5 IS NULL THEN outline_id ELSE $5 END,
                title = COALESCE($6, title),
                type = CASE WHEN $7 THEN NULL WHEN $8 IS NULL THEN type ELSE $8 END,
                content = CASE WHEN $9 THEN NULL WHEN $10 IS NULL THEN content ELSE $10 END,
                status = COALESCE($11, status),
                related_character_id = CASE WHEN $12 THEN NULL WHEN $13 IS NULL THEN related_character_id ELSE $13 END
               WHERE id = $1
               RETURNING *"#,
        )
        .bind(id)
        .bind(matches!(chapter_id, Patch::Null))
        .bind(chapter_id.value().copied().copied())
        .bind(matches!(outline_id, Patch::Null))
        .bind(outline_id.value().copied().copied())
        .bind(title)
        .bind(matches!(r#type, Patch::Null))
        .bind(r#type.value().copied())
        .bind(matches!(content, Patch::Null))
        .bind(content.value().copied())
        .bind(status)
        .bind(matches!(related_character_id, Patch::Null))
        .bind(related_character_id.value().copied().copied())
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
