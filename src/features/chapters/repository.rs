use sqlx::PgPool;

use super::model::{Chapter, ChapterVersion};
use crate::common::error::AppResult;

#[derive(Debug, Clone)]
pub struct ChapterRepository {
    db: PgPool,
}

impl ChapterRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn create(
        &self,
        novel_id: i32,
        chapter_index: i32,
        outline_id: Option<i32>,
        title: Option<&str>,
        summary: Option<&str>,
        main_text: Option<&str>,
        status: &str,
    ) -> AppResult<Chapter> {
        let word_count = main_text.map(|t| t.chars().count() as i32).unwrap_or(0);
        sqlx::query_as::<_, Chapter>(
            r#"INSERT INTO chapters (novel_id, chapter_index, outline_id, title, summary, main_text, word_count, status)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8) RETURNING *"#,
        )
        .bind(novel_id).bind(chapter_index).bind(outline_id).bind(title)
        .bind(summary).bind(main_text).bind(word_count).bind(status)
        .fetch_one(&self.db).await.map_err(Into::into)
    }

    pub async fn find_by_id(&self, id: i32) -> AppResult<Option<Chapter>> {
        sqlx::query_as::<_, Chapter>("SELECT * FROM chapters WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.db)
            .await
            .map_err(Into::into)
    }

    pub async fn list_by_novel(&self, novel_id: i32) -> AppResult<Vec<Chapter>> {
        sqlx::query_as::<_, Chapter>(
            "SELECT * FROM chapters WHERE novel_id = $1 ORDER BY chapter_index",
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
    ) -> AppResult<Vec<Chapter>> {
        sqlx::query_as::<_, Chapter>(
            "SELECT * FROM chapters WHERE novel_id = $1 ORDER BY chapter_index LIMIT $2 OFFSET $3",
        )
        .bind(novel_id)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn count_by_novel(&self, novel_id: i32) -> AppResult<u32> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM chapters WHERE novel_id = $1")
            .bind(novel_id)
            .fetch_one(&self.db)
            .await?;
        Ok(count.0 as u32)
    }

    pub async fn update(
        &self,
        id: i32,
        chapter_index: Option<i32>,
        outline_id: Option<i32>,
        title: Option<&str>,
        summary: Option<&str>,
        main_text: Option<&str>,
        status: Option<&str>,
    ) -> AppResult<Chapter> {
        // 如果 main_text 变了，重新计算 word_count
        let word_count = main_text.map(|t| t.chars().count() as i32);
        sqlx::query_as::<_, Chapter>(
            r#"UPDATE chapters SET
                chapter_index = COALESCE($2, chapter_index),
                outline_id = COALESCE($3, outline_id),
                title = COALESCE($4, title),
                summary = COALESCE($5, summary),
                main_text = COALESCE($6, main_text),
                word_count = COALESCE($7, word_count),
                status = COALESCE($8, status)
               WHERE id = $1 RETURNING *"#,
        )
        .bind(id)
        .bind(chapter_index)
        .bind(outline_id)
        .bind(title)
        .bind(summary)
        .bind(main_text)
        .bind(word_count)
        .bind(status)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn delete(&self, id: i32) -> AppResult<()> {
        sqlx::query("DELETE FROM chapters WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    // ── Versions ──

    pub async fn create_version(
        &self,
        chapter_id: i32,
        version: i32,
        main_text: Option<&str>,
        summary: Option<&str>,
        change_note: Option<&str>,
        model_name: Option<&str>,
        prompt: Option<&str>,
    ) -> AppResult<ChapterVersion> {
        sqlx::query_as::<_, ChapterVersion>(
            r#"INSERT INTO chapter_versions (chapter_id, version, main_text, summary, change_note, model_name, prompt)
               VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING *"#,
        )
        .bind(chapter_id).bind(version).bind(main_text).bind(summary)
        .bind(change_note).bind(model_name).bind(prompt)
        .fetch_one(&self.db).await.map_err(Into::into)
    }

    pub async fn list_versions(&self, chapter_id: i32) -> AppResult<Vec<ChapterVersion>> {
        sqlx::query_as::<_, ChapterVersion>(
            "SELECT * FROM chapter_versions WHERE chapter_id = $1 ORDER BY version DESC",
        )
        .bind(chapter_id)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn get_version(
        &self,
        chapter_id: i32,
        version: i32,
    ) -> AppResult<Option<ChapterVersion>> {
        sqlx::query_as::<_, ChapterVersion>(
            "SELECT * FROM chapter_versions WHERE chapter_id = $1 AND version = $2",
        )
        .bind(chapter_id)
        .bind(version)
        .fetch_optional(&self.db)
        .await
        .map_err(Into::into)
    }
}
