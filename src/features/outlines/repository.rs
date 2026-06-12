use sqlx::PgPool;

use super::model::Outline;
use crate::common::{error::AppResult, patch::Patch};

#[derive(Debug, Clone)]
pub struct OutlineRepository {
    db: PgPool,
}

impl OutlineRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn create(
        &self,
        novel_id: i32,
        chapter_index: i32,
        title: Option<&str>,
        summary: Option<&str>,
        goal: Option<&str>,
        conflict: Option<&str>,
        turning_point: Option<&str>,
        result: Option<&str>,
        foreshadowing: Option<&str>,
    ) -> AppResult<Outline> {
        sqlx::query_as::<_, Outline>(
            r#"INSERT INTO outlines (novel_id, chapter_index, title, summary, goal, conflict, turning_point, result, foreshadowing)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING *"#,
        )
        .bind(novel_id).bind(chapter_index).bind(title).bind(summary).bind(goal)
        .bind(conflict).bind(turning_point).bind(result).bind(foreshadowing)
        .fetch_one(&self.db).await.map_err(Into::into)
    }

    pub async fn find_by_id(&self, id: i32) -> AppResult<Option<Outline>> {
        sqlx::query_as::<_, Outline>("SELECT * FROM outlines WHERE id = $1")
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
    ) -> AppResult<Vec<Outline>> {
        sqlx::query_as::<_, Outline>(
            "SELECT * FROM outlines WHERE novel_id = $1 ORDER BY chapter_index LIMIT $2 OFFSET $3",
        )
        .bind(novel_id)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn count_by_novel(&self, novel_id: i32) -> AppResult<u32> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM outlines WHERE novel_id = $1")
            .bind(novel_id)
            .fetch_one(&self.db)
            .await?;
        Ok(count.0 as u32)
    }

    pub async fn update(
        &self,
        id: i32,
        chapter_index: Option<i32>,
        title: Patch<&str>,
        summary: Patch<&str>,
        goal: Patch<&str>,
        conflict: Patch<&str>,
        turning_point: Patch<&str>,
        result: Patch<&str>,
        foreshadowing: Patch<&str>,
    ) -> AppResult<Outline> {
        sqlx::query_as::<_, Outline>(
            r#"UPDATE outlines SET
                chapter_index = COALESCE($2, chapter_index),
                title = CASE WHEN $3 THEN NULL WHEN $4 IS NULL THEN title ELSE $4 END,
                summary = CASE WHEN $5 THEN NULL WHEN $6 IS NULL THEN summary ELSE $6 END,
                goal = CASE WHEN $7 THEN NULL WHEN $8 IS NULL THEN goal ELSE $8 END,
                conflict = CASE WHEN $9 THEN NULL WHEN $10 IS NULL THEN conflict ELSE $10 END,
                turning_point = CASE WHEN $11 THEN NULL WHEN $12 IS NULL THEN turning_point ELSE $12 END,
                result = CASE WHEN $13 THEN NULL WHEN $14 IS NULL THEN result ELSE $14 END,
                foreshadowing = CASE WHEN $15 THEN NULL WHEN $16 IS NULL THEN foreshadowing ELSE $16 END
               WHERE id = $1 RETURNING *"#,
        )
        .bind(id)
        .bind(chapter_index)
        .bind(matches!(title, Patch::Null))
        .bind(title.value().copied())
        .bind(matches!(summary, Patch::Null))
        .bind(summary.value().copied())
        .bind(matches!(goal, Patch::Null))
        .bind(goal.value().copied())
        .bind(matches!(conflict, Patch::Null))
        .bind(conflict.value().copied())
        .bind(matches!(turning_point, Patch::Null))
        .bind(turning_point.value().copied())
        .bind(matches!(result, Patch::Null))
        .bind(result.value().copied())
        .bind(matches!(foreshadowing, Patch::Null))
        .bind(foreshadowing.value().copied())
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn delete(&self, id: i32) -> AppResult<()> {
        sqlx::query("DELETE FROM outlines WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
