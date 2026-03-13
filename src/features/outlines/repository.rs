use sqlx::PgPool;

use super::model::Outline;
use crate::common::error::AppResult;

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

    pub async fn list_by_novel(&self, novel_id: i32) -> AppResult<Vec<Outline>> {
        sqlx::query_as::<_, Outline>(
            "SELECT * FROM outlines WHERE novel_id = $1 ORDER BY chapter_index",
        )
        .bind(novel_id)
        .fetch_all(&self.db)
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
        title: Option<&str>,
        summary: Option<&str>,
        goal: Option<&str>,
        conflict: Option<&str>,
        turning_point: Option<&str>,
        result: Option<&str>,
        foreshadowing: Option<&str>,
    ) -> AppResult<Outline> {
        sqlx::query_as::<_, Outline>(
            r#"UPDATE outlines SET
                chapter_index = COALESCE($2, chapter_index), title = COALESCE($3, title),
                summary = COALESCE($4, summary), goal = COALESCE($5, goal),
                conflict = COALESCE($6, conflict), turning_point = COALESCE($7, turning_point),
                result = COALESCE($8, result), foreshadowing = COALESCE($9, foreshadowing)
               WHERE id = $1 RETURNING *"#,
        )
        .bind(id)
        .bind(chapter_index)
        .bind(title)
        .bind(summary)
        .bind(goal)
        .bind(conflict)
        .bind(turning_point)
        .bind(result)
        .bind(foreshadowing)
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
